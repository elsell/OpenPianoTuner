//! Two keys struck together: whether both sounded, going by the partials that only one of them has.

use crate::math::{db, ratio, samples};
use crate::onset::Segment;
use crate::tone::{find_peak, power_at};

/// Partials of each key looked at, and those of the other key that may cover them.
const LOOKED_AT: u32 = 10;
const COVERED_BY: u32 = 40;
/// Highest frequency looked at, in Hz: above it a phone hears little of a string.
const HIGHEST: f64 = 5000.0;
/// Seconds from the onset to the look, and its length.
const FROM: f64 = 0.06;
const LENGTH: f64 = 0.4;
/// Cents a partial may lie from its place.
const REACH: f64 = 15.0;
/// A partial counts when it stands this far (dB) over what lies beside it and over what was there before the strike.
const STANDS_OUT: f64 = 12.0;
const ROSE: f64 = 10.0;
/// The first partial that only this key has is weak in a string's sound only below this, in Hz.
const PLAIN: f64 = 180.0;
/// Partials further than this under the strongest one count for nothing.
const DEEPEST: f64 = -45.0;

/// How much of a key's own partials sounded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sounded {
    /// Partials that only this key has and that could be looked at.
    pub own: usize,
    /// Those of them that rose with the strike.
    pub heard: usize,
    /// The first of them did, leaving out those too low for a phone to hear.
    pub from_first: bool,
    /// The strongest of them in dB against the strongest partial of either key.
    pub level: f64,
}
impl Sounded {
    /// Enough of it for a key that was struck.
    pub fn is_struck(&self) -> bool {
        self.heard >= 2 && 4 * self.heard >= 3 * self.own.min(4) && self.from_first && self.level > -32.0
    }
}

/// How well two keys explain one strike.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pair {
    /// Each key by itself.
    pub lower: Sounded,
    /// The same for the upper one.
    pub upper: Sounded,
    /// Loudness of all their partials together. Of several pairs heard in one strike, the one that struck leaves the least over.
    pub explains: f64,
}
impl Pair {
    /// Both keys were struck.
    pub fn is_struck(&self) -> bool {
        self.lower.is_struck() && self.upper.is_struck()
    }
    /// How much speaks for this pair, to compare it with others of the same strike.
    pub fn weight(&self) -> f64 {
        let share = |s: &Sounded| s.heard as f64 / s.own.max(1) as f64;
        self.explains * share(&self.lower) * share(&self.upper)
    }
}

/// Looks for two keys in one strike. `lower` and `upper` give the frequency in Hz of a partial of each key.
pub fn both_sounded(
    segment: &Segment,
    sample_rate: f64,
    lower: impl Fn(u32) -> f64,
    upper: impl Fn(u32) -> f64,
) -> Pair {
    let x = segment.audio.as_slice();
    let onset = segment.info.pre_roll as i64;
    let len = samples(LENGTH, sample_rate).min(x.len() as i64 - onset - samples(FROM, sample_rate));
    if len < samples(0.25, sample_rate) {
        return Default::default();
    }
    let after = hann(x, onset + samples(FROM, sample_rate), len);
    // up to 20 ms before the onset, which may have been noticed late
    let quiet = onset - samples(0.02, sample_rate);
    let before = hann(x, 0, quiet.max(0));
    let bin = sample_rate / len as f64;
    let highest = HIGHEST.min(0.45 * sample_rate);
    let one = |own: &dyn Fn(u32) -> f64, other: &dyn Fn(u32) -> f64| -> Vec<(f64, f64, bool)> {
        (1..=LOOKED_AT)
            .map(own)
            .filter(|f| *f < highest)
            .filter(|f| (1..=COVERED_BY).all(|k| (other(k) - f).abs() > (3.0 * bin).max(f * (ratio(2.0 * REACH) - 1.0))))
            .map(|f| {
                let peak = find_peak(&after, sample_rate, f, REACH);
                let level = db(peak.power);
                let beside = [-7.0, -5.5, -4.0, 4.0, 5.5, 7.0].map(|b| db(power_at(&after, sample_rate, peak.frequency + b * bin)));
                let floor = middle(beside);
                // the shorter the sound before, the less power a steady tone has in it
                let was = if before.len() < 1000 { f64::NEG_INFINITY } else { db(power_at(&before, sample_rate, peak.frequency)) + 20.0 * (after.len() as f64 / before.len() as f64).log10() };
                (f, level, level - floor > STANDS_OUT && level - was > ROSE)
            })
            .collect()
    };
    let found = [one(&lower, &upper), one(&upper, &lower)];
    // a partial that both have counts once
    let covered = |f: f64| (1..=LOOKED_AT).any(|k| (lower(k) - f).abs() < 3.0 * bin);
    let all = (1..=LOOKED_AT).map(&lower).chain((1..=LOOKED_AT).map(&upper).filter(|f| !covered(*f))).filter(|f| *f < highest);
    let powers: Vec<f64> = all.map(|f| find_peak(&after, sample_rate, f, REACH).power).collect();
    let top = powers.iter().map(|p| db(*p)).fold(f64::NEG_INFINITY, f64::max);
    let [lower, upper] = found.map(|list| {
        let is_heard = |p: &&(f64, f64, bool)| p.2 && p.1 - top > DEEPEST;
        let heard = list.iter().filter(is_heard);
        let from_first = list.iter().find(|p| p.0 > PLAIN).is_some_and(|p| is_heard(&p));
        Sounded { own: list.len(), heard: heard.clone().count(), from_first, level: heard.map(|p| p.1 - top).fold(f64::NEG_INFINITY, f64::max) }
    });
    Pair { lower, upper, explains: powers.iter().map(|p| p.sqrt()).sum() }
}

fn hann(x: &[f32], from: i64, len: i64) -> Vec<f64> {
    let (from, len) = (from.max(0) as usize, len.max(0) as usize);
    let part = &x[from.min(x.len())..(from + len).min(x.len())];
    let step = 2.0 * std::f64::consts::PI / part.len().max(1) as f64;
    part.iter().enumerate().map(|(i, v)| f64::from(*v) * (0.5 - 0.5 * (step * (i as f64 + 0.5)).cos())).collect()
}
fn middle(mut v: [f64; 6]) -> f64 {
    v.sort_by(f64::total_cmp);
    (v[2] + v[3]) / 2.0
}
