//! Tells a struck string from a voice, a whistle or any other sound that is held.
//!
//! A hammer gives a string all its sound at once. From then on every partial fades, the high ones fast, and the pitch
//! stands still but for a cent or a few of beating. A hum swells over a twentieth of a second or more, keeps its loudness for
//! as long as there is breath, and wavers by ten cents and more however steadily it is held. A fifth of a second after a
//! sound began that tells most of them apart, long before the check on the whole strike has enough to go by, and the longer
//! the sound is heard the surer it gets.

use std::f64::consts::{LN_2, PI};

use crate::math::samples;
use crate::spectrum::{Workspace, hann};
use crate::tone::phasors_at;

/// Seconds after the onset within which the sound may begin: a key touched lightly first can be heard before the hammer.
pub(crate) const BEGINS_WITHIN: f64 = 0.3;
/// Seconds from there before anything can be said, and the longest stretch looked at.
pub(crate) const SOONEST: f64 = 0.2;
const LONGEST: f64 = 0.9;
/// Seconds of sound before the onset that are needed.
pub(crate) const BEFORE: f64 = 0.17;
/// Most partials looked at, how far (dB) below the strongest, and how much they must have risen (dB).
const MOST: usize = 8;
const WEAKEST: f64 = 40.0;
const RISEN: f64 = 6.0;
/// Least share of the sound that is new.
const NEW: f64 = 0.15;
/// Seconds of one look at the partials, and from one to the next.
const LOOK: f64 = 0.024;
const EVERY: f64 = 0.005;
/// Looks between the two that a pitch is read from.
const APART: usize = 8;
/// Looks either way that make one long one for the pitch.
const TOGETHER: usize = 5;
/// Partials closer than this (Hz) belong to a note lower than voices go, and are too close to follow one by one.
const CLOSE: f64 = 50.0;
/// Seconds in which the hammer has given such a note its sound. Several voices at once can be as close, but take longer.
const AT_ONCE: f64 = 0.04;

/// What sets a strike apart, and the weights that tell it best: fitted on 400 strikes and 270 hums, all of
/// them computed: strings that are struck, fade in two stages, beat and are turned, and voices that hum, sing and whistle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Struck {
    /// Seconds after the rise that were heard.
    pub heard: f64,
    /// Seconds the sound took to rise.
    pub rise: f64,
    /// How much louder it got afterwards than it was at first, in dB.
    pub swell: f64,
    /// How much the partial that fades fastest and the middle one have changed since the rise, in dB.
    pub fastest: f64,
    pub middle: f64,
    /// How far the pitch moves, in cents, and how far apart from going one way.
    pub moves: f64,
    pub wavers: f64,
}
impl Struck {
    /// Scores above the first start the number, above the second move the number of a key that is followed, and a strike
    /// that the check accepts still has to reach the third.
    pub const SURE: f64 = 1.0;
    pub const LIKELY: f64 = 0.0;
    pub const POSSIBLE: f64 = -1.0;

    /// Above 0 a strike is likelier, below it a held sound; in log odds.
    pub fn score(&self) -> f64 {
        // a string fades fast at first and slower later on
        let faded = (self.heard / SOONEST).powf(-0.6) / 5.0;
        let seen = [
            self.rise.min(0.15) / 0.02,
            self.swell.clamp(-8.0, 6.0) / 2.0,
            (self.fastest * faded).clamp(-5.0, 1.2),
            (self.middle * faded).clamp(-5.0, 1.2),
            // in so short a time a pin hardly moves it
            (0.5 + self.moves.min(60.0)).ln() * SOONEST / self.heard,
            (0.5 + self.wavers.min(60.0)).ln(),
        ];
        WEIGHTS.iter().zip(seen).fold(ALWAYS, |sum, (w, v)| sum + w * v)
    }
}

/// Why there is nothing to say yet, or at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unseen {
    /// Too little of the sound was heard.
    TooSoon,
    /// No new sound began there.
    NothingNew,
}

const WEIGHTS: [f64; 6] = [-1.39, -1.57, -2.42, -0.63, -4.53, -1.0];
const ALWAYS: f64 = 1.94;

fn strength(z: (f64, f64)) -> f64 {
    z.0 * z.0 + z.1 * z.1
}
fn decibels(power: f64) -> f64 {
    10.0 * (power + 1e-14).log10()
}

/// Looks at the sound that began about `onset` in `x`, up to its end.
pub(crate) fn look(
    work: &mut Workspace,
    x: &[f32],
    sample_rate: f64,
    onset: usize,
) -> Result<Struck, Unseen> {
    let long = |seconds: f64| samples(seconds, sample_rate) as usize;
    let begins = begin(x, sample_rate, onset).ok_or(Unseen::TooSoon)?;
    let heard = ((x.len() - begins) as f64 / sample_rate).min(LONGEST);
    if heard < SOONEST || begins < long(BEFORE) {
        return Err(Unseen::TooSoon);
    }

    // the partials that are new
    let size = (long(0.34)).next_power_of_two();
    let bin = sample_rate / size as f64;
    let mut power_of = |from: usize, to: usize| {
        let mut p = work.spectrum(x, from as i64, to - from, size);
        let scale = (4.0 / (to - from) as f64).powi(2);
        p.iter_mut().for_each(|p| *p *= scale);
        p
    };
    let after = power_of(begins + long(0.03), begins + long(0.2));
    let before = power_of(begins - long(0.16), begins - long(0.04));
    let mut left: Vec<f64> = after
        .iter()
        .enumerate()
        .map(|(i, p)| if (50.0..6000.0).contains(&(i as f64 * bin)) { *p } else { 0.0 })
        .collect();
    let mut partials = Vec::new();
    let (mut loudest, mut new, mut all) = (0.0, 0.0, 0.0);
    for turn in 0..MOST {
        let (top, power) = left.iter().copied().enumerate().fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        if turn == 0 {
            loudest = power;
        }
        if !(power > loudest * 10f64.powf(-WEAKEST / 10.0)) {
            break;
        }
        let near = (6.0 / bin) as usize + 1;
        let was = before[top.saturating_sub(near)..(top + near + 1).min(before.len())].iter().copied().fold(0.0, f64::max);
        all += power;
        if decibels(power) - decibels(was) > RISEN {
            new += power;
            // between the bins
            let (a, b, c) = (after[top - 1].max(1e-30).ln(), power.ln(), after[top + 1].max(1e-30).ln());
            partials.push((top as f64 + 0.5 * (a - c) / (a - 2.0 * b + c).min(-1e-9)) * bin);
        }
        let around = ((25.0 / bin) as usize).max(top * 3 / 100);
        left[top.saturating_sub(around)..(top + around).min(after.len())].fill(0.0);
    }
    // the rest of a sound that was there before has no new partials to speak of
    if partials.is_empty() || new < NEW * all {
        return Err(Unseen::NothingNew);
    }

    let mut sorted = partials.clone();
    sorted.sort_by(f64::total_cmp);
    let mut spaces: Vec<f64> = sorted.windows(2).map(|p| p[1] - p[0]).collect();
    let low = crate::math::upper_median(&mut spaces).is_some_and(|space| space < CLOSE) && sorted.len() > 4;

    // how loud each is from one look to the next, and how far it turned
    let (frame, hop) = (long(LOOK), long(EVERY));
    let window = hann(frame);
    let whole: f64 = window.iter().sum();
    let first = begins - long(0.12);
    let count = (begins + long(heard) - first - frame) / hop + 1;
    let seconds = |i: usize| (first + i * hop + frame / 2) as f64 / sample_rate - begins as f64 / sample_rate;
    let mut looks = vec![[(0.0, 0.0); MOST]; count];
    let mut segment = Vec::with_capacity(frame);
    for (i, look) in looks.iter_mut().enumerate() {
        segment.clear();
        segment.extend(x[first + i * hop..].iter().zip(&window).map(|(&v, w)| f64::from(v) * w / whole));
        phasors_at(&segment, sample_rate, &partials, &mut look[..partials.len()]);
    }
    let power = |i: usize, k: usize| strength(looks[i][k]);
    let total: Vec<f64> = (0..count).map(|i| (0..partials.len()).map(|k| power(i, k)).sum::<f64>().sqrt()).collect();
    let during = |from: f64, to: f64| (0..count).filter(move |i| (from..to).contains(&seconds(*i)));

    let mut quiet: Vec<f64> = during(-1.0, -0.045).map(|i| total[i]).collect();
    let quiet = crate::math::upper_median(&mut quiet).ok_or(Unseen::NothingNew)?;
    let top = during(-0.05, 0.17).map(|i| total[i]).fold(0.0, f64::max);
    if top < 1.2 * quiet {
        return Err(Unseen::NothingNew);
    }
    let reaches = |share: f64| during(-0.05, 0.17).find(|i| total[*i] - quiet >= share * (top - quiet)).map(&seconds);
    let rise = reaches(0.8).zip(reaches(0.15)).map_or(0.0, |(late, early)| late - early);
    let highest = |from: f64, to: f64| during(from, to).map(|i| total[i]).fold(1e-9, f64::max);
    let swell = 2.0 * (decibels(highest(0.055, heard - 0.012)) - decibels(highest(-0.01, 0.055)));
    // the pitch from moment to moment, as most of the sound has it. Several looks together make a long one, which keeps the
    // partials of the lowest keys apart.
    let lag = (APART * hop) as f64 / sample_rate;
    let long_looks: Vec<[(f64, f64); MOST]> = (0..count)
        .map(|i| {
            std::array::from_fn(|k| {
                let f = partials.get(k).copied().unwrap_or(0.0);
                let near = i.saturating_sub(TOGETHER)..(i + TOGETHER + 1).min(count);
                let share = 1.0 / near.len() as f64;
                near.fold((0.0, 0.0), |sum: (f64, f64), j| {
                    let (sin, cos) = (-2.0 * PI * f * ((j * hop) as f64 - (i * hop) as f64) / sample_rate).sin_cos();
                    let (re, im) = looks[j][k];
                    (sum.0 + share * (re * cos - im * sin), sum.1 + share * (re * sin + im * cos))
                })
            })
        })
        .collect();
    let level = |k: usize, from: f64, to: f64| {
        let (n, sum) = during(from, to).fold((0.0, 0.0), |(n, s), i| (n + 1.0, s + power(i, k)));
        decibels(sum / f64::max(n, 1.0))
    };
    let mut changed: Vec<f64> =
        (0..partials.len()).map(|k| level(k, heard - 0.07, heard - 0.012) - level(k, 0.012, 0.055)).collect();
    changed.sort_by(f64::total_cmp);
    let half = changed.len() / 2;
    let middle = if changed.len() % 2 == 1 { changed[half] } else { (changed[half - 1] + changed[half]) / 2.0 };

    let edge = (TOGETHER * hop) as f64 / sample_rate;
    let moments: Vec<usize> = during(0.06 + edge, heard - 0.01 - edge).filter(|i| *i >= APART).collect();
    let mut turned = vec![vec![(0.0, 0.0); partials.len()]; moments.len()];
    for (k, f) in partials.iter().enumerate() {
        let (mut sum, mut weight) = (0.0, 1e-20);
        for (row, &i) in turned.iter_mut().zip(&moments) {
            let ((r0, i0), (r1, i1)) = (long_looks[i - APART][k], long_looks[i][k]);
            let angle = (i1 * r0 - r1 * i0).atan2(r1 * r0 + i1 * i0) - 2.0 * PI * f * lag;
            let angle = angle - 2.0 * PI * (angle / (2.0 * PI)).round();
            let cents = 1200.0 / LN_2 * (1.0 + angle / (2.0 * PI * lag * f)).max(0.5).ln();
            row[k] = (cents, power(i, k).min(power(i - APART, k)) * f);
            sum += row[k].0 * row[k].1;
            weight += row[k].1;
        }
        turned.iter_mut().for_each(|row| row[k].0 -= sum / weight);
    }
    let pitches: Vec<f64> = turned
        .iter_mut()
        .map(|row| {
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            let half = row.iter().map(|r| r.1).sum::<f64>() / 2.0;
            let mut so_far = 0.0;
            row.iter().find(|r| {
                so_far += r.1;
                so_far >= half
            })
            .map_or(0.0, |r| r.0)
        })
        .collect();
    // a pin takes the pitch one way: what counts is how far it strays from the nearest course that only rises or only falls.
    // What has nearly gone says little.
    let weights: Vec<f64> = moments.iter().map(|i| total[*i]).collect();
    let weight = weights.iter().sum::<f64>() + 1e-20;
    let average = |of: &dyn Fn(f64) -> f64| pitches.iter().zip(&weights).map(|(p, w)| of(*p) * w).sum::<f64>() / weight;
    let mean = average(&|p| p);
    let moves = average(&|p| (p - mean).powi(2)).sqrt();
    let falling: Vec<f64> = pitches.iter().map(|p| -p).collect();
    let wavers = f64::min(strays(&pitches, &weights), strays(&falling, &weights));
    let (moves, wavers) = if low && middle < 0.0 && rise < AT_ONCE { (0.0, 0.0) } else { (moves, wavers) };
    Ok(Struck { heard, rise, swell, fastest: changed[0], middle, moves, wavers })
}

/// Root mean square distance of `values` from the nearest course that never falls.
fn strays(values: &[f64], weights: &[f64]) -> f64 {
    // neighbours that fall are taken together until none do: mean, weight and sum of squares of each stretch
    let mut course: Vec<(f64, f64, f64)> = Vec::new();
    for (&v, &w) in values.iter().zip(weights) {
        let mut last = (v, w, 0.0);
        while let Some(&(mean, weight, squares)) = course.last().filter(|c| c.0 >= last.0) {
            let all = weight + last.1;
            let apart = (mean - last.0).powi(2) * weight * last.1 / (all + 1e-30);
            last = ((mean * weight + last.0 * last.1) / (all + 1e-30), all, squares + last.2 + apart);
            course.pop();
        }
        course.push(last);
    }
    let (weight, squares) = course.iter().fold((1e-20, 0.0), |(w, s), c| (w + c.1, s + c.2));
    (squares / weight).sqrt()
}

/// Where the sound rises most, near the onset.
fn begin(x: &[f32], sample_rate: f64, onset: usize) -> Option<usize> {
    let long = |seconds: f64| samples(seconds, sample_rate) as usize;
    let step = long(0.006);
    let from = onset.checked_sub(long(0.12))?;
    let sound = &x[from..x.len().min(onset + long(BEGINS_WITHIN + 0.06))];
    // the steps between samples: the rumble of a room stays out
    let energy: Vec<f64> = sound
        .chunks_exact(step)
        .map(|part| part.windows(2).map(|p| f64::from(p[1] - p[0]).powi(2)).sum())
        .collect();
    let loud: Vec<f64> = energy.windows(2).map(|e| (e[0] + e[1]).sqrt()).collect();
    (long(0.06) / step..loud.len().checked_sub(6)?)
        .max_by(|a, b| (loud[a + 6] - loud[*a]).total_cmp(&(loud[b + 6] - loud[*b])))
        .map(|i| from + (i + 4) * step)
}
