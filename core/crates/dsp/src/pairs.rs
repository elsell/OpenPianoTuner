//! Two keys struck together: whether both sounded, going by the partials that only one of them has.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::math::{db, ratio, samples};
use crate::onset::Segment;
use crate::tone::{Peak, find_peak, power_at, powers_at};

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

/// One strike, made ready to look for a second key in it.
///
/// Many pairs are looked for in one strike, and nearly always only one key sounded. So a pair is given up as soon as one of its keys
/// can't have been struck, and a partial that several pairs have is measured once.
pub struct PairSearch {
    sample_rate: f64,
    after: Vec<f64>,
    before: Vec<f64>,
    bin: f64,
    highest: f64,
    /// Peaks and partials by the frequency they were looked for at.
    peaks: RefCell<HashMap<u64, Peak>>,
    partials: RefCell<HashMap<u64, Partial>>,
}

/// One partial in a strike.
#[derive(Clone, Copy)]
struct Partial {
    frequency: f64,
    level: f64,
    /// It stands out, and wasn't there before the strike.
    rose: bool,
}

impl PairSearch {
    /// None when the strike is too short to tell.
    pub fn new(segment: &Segment, sample_rate: f64) -> Option<PairSearch> {
        let x = segment.audio.as_slice();
        let onset = segment.info.pre_roll as i64;
        let len = samples(LENGTH, sample_rate).min(x.len() as i64 - onset - samples(FROM, sample_rate));
        if len < samples(0.25, sample_rate) {
            return None;
        }
        // up to 20 ms before the onset, which may have been noticed late
        let quiet = onset - samples(0.02, sample_rate);
        Some(PairSearch {
            sample_rate,
            after: hann(x, onset + samples(FROM, sample_rate), len),
            before: hann(x, 0, quiet.max(0)),
            bin: sample_rate / len as f64,
            highest: HIGHEST.min(0.45 * sample_rate),
            peaks: RefCell::default(),
            partials: RefCell::default(),
        })
    }

    /// How well two keys explain the strike, if both were struck. `lower` and `upper` give the frequency in Hz of a partial of each key.
    pub fn both(&self, lower: impl Fn(u32) -> f64, upper: impl Fn(u32) -> f64) -> Option<Pair> {
        let own = [self.own(&lower, &upper), self.own(&upper, &lower)];
        if !own.iter().all(|o| self.may_be_struck(o)) {
            return None;
        }
        let found = own.map(|o| o.into_iter().map(|f| self.partial(f)).collect::<Vec<_>>());
        // a partial that both have counts once
        let covered = |f: f64| (1..=LOOKED_AT).any(|k| (lower(k) - f).abs() < 3.0 * self.bin);
        let all = (1..=LOOKED_AT).map(&lower).chain((1..=LOOKED_AT).map(&upper).filter(|f| !covered(*f))).filter(|f| *f < self.highest);
        let powers: Vec<f64> = all.map(|f| self.peak(f).power).collect();
        let top = powers.iter().map(|p| db(*p)).fold(f64::NEG_INFINITY, f64::max);
        let [lower, upper] = found.map(|list| {
            let is_heard = |p: &&Partial| p.rose && p.level - top > DEEPEST;
            let heard = list.iter().filter(is_heard);
            let from_first = list.iter().find(|p| p.frequency > PLAIN).is_some_and(|p| is_heard(&p));
            Sounded { own: list.len(), heard: heard.clone().count(), from_first, level: heard.map(|p| p.level - top).fold(f64::NEG_INFINITY, f64::max) }
        });
        Some(Pair { lower, upper, explains: powers.iter().map(|p| p.sqrt()).sum() }).filter(Pair::is_struck)
    }

    /// The partials that one key has and the other hasn't.
    fn own(&self, own: impl Fn(u32) -> f64, other: impl Fn(u32) -> f64) -> Vec<f64> {
        let is_free = |f: &f64| (1..=COVERED_BY).all(|k| (other(k) - f).abs() > (3.0 * self.bin).max(f * (ratio(2.0 * REACH) - 1.0)));
        (1..=LOOKED_AT).map(own).filter(|f| *f < self.highest).filter(is_free).collect()
    }
    /// What `Sounded::is_struck` needs at least, however loud the partials are. The first one that doesn't rise settles it most times.
    fn may_be_struck(&self, own: &[f64]) -> bool {
        if !own.iter().find(|f| **f > PLAIN).is_some_and(|f| self.partial(*f).rose) {
            return false;
        }
        let needed = (3 * own.len().min(4)).div_ceil(4).max(2);
        let mut heard = 0;
        own.iter().enumerate().any(|(i, f)| {
            // not when those left can't make up for it any more
            if heard + own.len() - i >= needed {
                heard += usize::from(self.partial(*f).rose);
            }
            heard >= needed
        })
    }

    fn peak(&self, f: f64) -> Peak {
        *self.peaks.borrow_mut().entry(f.to_bits()).or_insert_with(|| find_peak(&self.after, self.sample_rate, f, REACH))
    }
    fn partial(&self, f: f64) -> Partial {
        *self.partials.borrow_mut().entry(f.to_bits()).or_insert_with(|| {
            let peak = self.peak(f);
            let level = db(peak.power);
            let beside = powers_at(&self.after, self.sample_rate, [-7.0, -5.5, -4.0, 4.0, 5.5, 7.0].map(|b| peak.frequency + b * self.bin));
            let floor = middle(beside.map(db));
            // the shorter the sound before, the less power a steady tone has in it
            let was = if self.before.len() < 1000 {
                f64::NEG_INFINITY
            } else {
                db(power_at(&self.before, self.sample_rate, peak.frequency)) + 20.0 * (self.after.len() as f64 / self.before.len() as f64).log10()
            };
            Partial { frequency: f, level, rose: level - floor > STANDS_OUT && level - was > ROSE }
        })
    }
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
