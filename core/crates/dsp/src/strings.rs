//! Hears whether the strings of one key are at different pitches.
//!
//! Strings a few cents apart are too close to show as separate peaks at once, and what gives them away, the beating, looks
//! at a low partial much like a string's uneven dying away. But strings `d` cents apart are `d` cents apart at every partial,
//! so many times more hertz at a high one than at the lowest. So each partial is taken down to a slow signal, its decay taken
//! off, and the two pitches that explain it best are looked for. The strings are apart when the partials that could tell say so.

use std::f64::consts::{LN_2, PI};

use crate::math::samples;
use crate::spectrum::hann;
use crate::tone::phasors_at;

/// Seconds between looks, the longest stretch and the shortest that tells anything.
const EVERY: f64 = 0.01;
const LONGEST: f64 = 1.6;
const SHORTEST: f64 = 0.35;
/// Farthest from the partial's middle that a string is looked for, in Hz and cents.
const FARTHEST: f64 = 40.0;
const FARTHEST_CENTS: f64 = 35.0;
/// Times two pitches must turn against each other to be told from one that dies away unevenly.
const TURNS: f64 = 1.6;
/// How strong the second must be against the first.
const SECOND: f64 = 0.2;
/// Smallest difference looked for, in cents.
pub(crate) const LEAST: f64 = 1.5;
/// Steps of the search either way when a pitch is looked at again.
const NEAR: i64 = 6;
/// A partial is followed until it has fallen this far (dB) or into the noise.
const FALLS: f64 = 40.0;

/// What a key's partials say about its strings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Strings {
    /// How far apart the two strongest pitches are, in cents; 0 when one pitch explains the sound.
    pub apart: f64,
    /// Share of the partials that could tell which hear two pitches, 0 to 1.
    pub share: f64,
    /// Partials that could tell.
    pub partials: usize,
}

type Complex = (f64, f64);
fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn turn(angle: f64) -> Complex {
    let (sin, cos) = angle.sin_cos();
    (cos, sin)
}
fn size(a: Complex) -> f64 {
    a.0.hypot(a.1)
}

/// Looks at the partials (number, frequency, power of the sound between them) in `sound`, which starts after the hammer.
pub(crate) fn listen(
    sound: &[f32],
    sample_rate: f64,
    frame: usize,
    partials: &[(usize, f64, f64)],
) -> Strings {
    let hop = samples(EVERY, sample_rate) as usize;
    let window = hann(frame);
    let frequencies: Vec<f64> = partials.iter().map(|p| p.1).collect();
    let mut slow = vec![Vec::new(); partials.len()];
    let mut segment = Vec::new();
    let mut out = vec![(0.0, 0.0); partials.len()];
    let looks = (sound.len().saturating_sub(frame) / hop + 1).min((LONGEST / EVERY) as usize);
    if sound.len() < frame || (looks as f64) * EVERY < SHORTEST {
        return Strings::default();
    }
    for (n, part) in sound.windows(frame).step_by(hop).take(looks).enumerate() {
        segment.clear();
        segment.extend(part.iter().zip(&window).map(|(&v, w)| f64::from(v) * w));
        phasors_at(&segment, sample_rate, &frequencies, &mut out);
        for ((z, f), slow) in out.iter().zip(&frequencies).zip(&mut slow) {
            // each look counts its phase from its own start: take off what the partial itself turned
            let angle = -2.0 * PI * f * (n * hop) as f64 / sample_rate;
            slow.push(times(*z, turn(angle)));
        }
    }

    let few = partials.len() < 3;
    let (mut can, mut hear, mut able) = (0.0, Vec::new(), 0);
    for ((k, f, floor), z) in partials.iter().zip(&slow) {
        let powers: Vec<f64> = z.iter().map(|z| z.0 * z.0 + z.1 * z.1).collect();
        let bar = (powers.iter().copied().fold(0.0, f64::max) * 10f64.powf(-FALLS / 10.0)).max(10.0 * floor);
        // until it stays down: a beat's null comes back
        let len = powers.iter().rposition(|p| *p > bar).map_or(0, |i| i + 1);
        let seconds = len as f64 * EVERY;
        if seconds < SHORTEST {
            continue;
        }
        let to_cents = 1200.0 / LN_2 / f;
        let reach = FARTHEST.min(f * ((FARTHEST_CENTS / 1200.0).exp2() - 1.0)).max(3.0 / seconds);
        let (hertz, second) = two_pitches(&z[..len], reach);
        let cents = hertz * to_cents;
        let weight = (*k as f64).sqrt().min(3.0);
        let two = cents >= LEAST && hertz * seconds >= TURNS && second >= SECOND;
        if two {
            hear.push((cents, weight));
        }
        // a partial can speak against two pitches only where it would show any that far apart
        let whole = f * ((FARTHEST_CENTS / 1200.0).exp2() - 1.0) <= FARTHEST;
        if two || (whole && LEAST / to_cents * seconds >= TURNS) {
            can += weight;
            able += 1;
        }
    }
    if hear.is_empty() || (hear.len() < 2 && !few) {
        return Strings { partials: able, ..Strings::default() };
    }
    hear.sort_by(|a, b| a.0.total_cmp(&b.0));
    let heard: f64 = hear.iter().map(|h| h.1).sum();
    let mut sum = 0.0;
    let middle = hear.iter().find(|h| {
        sum += h.1;
        sum >= heard / 2.0
    });
    Strings {
        apart: middle.map_or(0.0, |h| h.0),
        share: heard / can,
        partials: able,
    }
}

/// The two pitches that explain a slow signal best, its overall decay aside: how far apart in Hz, and how strong the second is.
fn two_pitches(z: &[Complex], reach: f64) -> (f64, f64) {
    let n = z.len();
    // the decay, from a straight line through the level
    let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for (i, v) in z.iter().enumerate() {
        let (x, y) = (i as f64, (size(*v) + 1e-30).ln());
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let count = n as f64;
    let slope = (count * sxy - sx * sy) / (count * sxx - sx * sx);
    let level = (sy - slope * sx) / count;
    let weights: Vec<f64> = (0..n).map(|i| (PI * (i as f64 + 1.0) / (count + 1.0)).sin()).collect();
    let y: Vec<Complex> = z
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let k = (-level - slope * i as f64).exp();
            (v.0 * k, v.1 * k)
        })
        .collect();
    let step = 0.2 / (count * EVERY);
    let places = (reach / step).ceil() as i64;
    // the strongest pitch in a signal, looking at every so many places
    let look = |y: &[Complex], from: i64, to: i64, every: usize| -> (f64, Complex) {
        let mut best = (0.0, (0.0, 0.0), -1.0);
        for place in (from..=to).step_by(every) {
            let f = place as f64 * step;
            let one = turn(-2.0 * PI * f * EVERY);
            let (mut at, mut sum) = ((1.0, 0.0), (0.0, 0.0));
            for (v, w) in y.iter().zip(&weights) {
                let part = times(*v, at);
                sum = (sum.0 + w * part.0, sum.1 + w * part.1);
                at = times(at, one);
            }
            let power = sum.0 * sum.0 + sum.1 * sum.1;
            if power > best.2 {
                best = (f, sum, power);
            }
        }
        let total: f64 = weights.iter().sum();
        (best.0, (best.1.0 / total, best.1.1 / total))
    };
    let near = |y: &[Complex], f: f64| {
        let middle = (f / step).round() as i64;
        look(y, middle - NEAR, middle + NEAR, 1)
    };
    let anywhere = |y: &[Complex]| near(y, look(y, -places, places, 3).0);
    let without = |y: &[Complex], (f, a): (f64, Complex)| -> Vec<Complex> {
        y.iter()
            .enumerate()
            .map(|(i, v)| {
                let p = times(a, turn(2.0 * PI * f * EVERY * i as f64));
                (v.0 - p.0, v.1 - p.1)
            })
            .collect()
    };
    // the first takes in part of the second and the other way round: a few turns by each sort them out
    let mut first = anywhere(&y);
    let mut second = anywhere(&without(&y, first));
    for _ in 0..6 {
        first = near(&without(&y, second), first.0);
        second = near(&without(&y, first), second.0);
    }
    let (a, b) = (size(first.1), size(second.1));
    ((first.0 - second.0).abs(), a.min(b) / (a.max(b) + 1e-30))
}
