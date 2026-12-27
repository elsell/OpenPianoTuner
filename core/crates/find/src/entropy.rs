//! Lowest entropy (Hinrichsen 2012): how each key's partials spread over a grid of cents. The proven crate piles them up and moves
//! the keys until the pile is as tight as single moves can make it.

use crate::heard::Levels;
use crate::{Strings, pitch};
use openpianotuner_math::KEYS;
use openpianotuner_math::pile::{self, Bin};
use std::collections::BTreeMap;

/// A-weighting in dB.
fn a_weighting(f: f64) -> f64 {
    let q = f * f;
    let r = 148693636.0 * q * q
        / ((q + 424.36) * ((q + 11599.29) * (q + 544496.41)).sqrt() * (q + 148693636.0));
    2.0 + 20.0 * r.log10()
}

/// The pitch of cent 0, in hertz.
const LOWEST: f64 = 20.601722;
/// Where cent 0 lies on the proven crate's grid, so that keys can move down from there too.
const OFFSET: i64 = 700;
/// The grid holds partials below this cent, about 15,000 hertz.
const END: i64 = 11_400;
/// The proven crate's steps in one unit of energy.
const UNIT: f64 = 1_099_511_627_776.0;

/// One key's energy on the grid, cent by cent, with its first partial on equal temperament.
fn tone(strings: &Strings, levels: &Levels, a4: f64, n: usize) -> Vec<Bin> {
    let partials: Vec<(u32, f64, f64)> = (1..=30)
        .map(|k| (k, pitch(a4, n, 0.0) * f64::from(k)))
        .take_while(|(_, f)| *f <= 9500.0)
        .map(|(k, f)| (k, f, 10f64.powf(levels.at(n, k) / 10.0)))
        .collect();
    let total: f64 = partials.iter().map(|p| p.2).sum();
    let mut bins = BTreeMap::new();
    for (k, f, power) in partials {
        let energy = 10f64.powf(a_weighting(f) / 10.0) * power / total;
        if energy < 1e-7 {
            continue;
        }
        let at = 1200.0 * (f / LOWEST).log2() + strings.rise(n, k);
        let sigma = 1731.0 * (55.0 / f + f / 2000.0) / f;
        let half = (3.0 * sigma).ceil() as i64;
        let first = at.floor() as i64 - half;
        let shape: Vec<f64> = (first..first + 2 * half + 2)
            .map(|i| (-0.5 * ((i as f64 - at) / sigma).powi(2)).exp())
            .collect();
        let sum: f64 = shape.iter().sum();
        for (i, v) in (first..).zip(shape) {
            *bins.entry(i).or_insert(0.0) += energy * v / sum;
        }
    }
    let bin = |(cent, energy): (i64, f64)| Bin {
        at: (cent + OFFSET) as usize,
        energy: (energy * UNIT).round() as u64,
    };
    bins.into_iter()
        .take_while(|(cent, _)| *cent < END)
        .map(bin)
        .filter(|bin| bin.energy > 0)
        .collect()
}

/// The curve the search ends at, before the middle is evened out, in the proven crate's steps.
pub(crate) fn lowest(b: &[u64; KEYS], a4: f64, levels: &Levels) -> Option<[i64; KEYS]> {
    let strings = Strings::new(b);
    let mut bins = Vec::new();
    let mut ends = [0; KEYS + 1];
    for (n, end) in (1..).zip(&mut ends[1..]) {
        bins.extend(tone(&strings, levels, a4, n));
        *end = bins.len();
    }
    pile::tightest(b, &bins, &ends)
}
