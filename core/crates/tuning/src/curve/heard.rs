//! The partials as they were heard, boiled down to what curves use.

use std::collections::BTreeMap;

use crate::math::{cents, median};
use crate::string::Reading;

/// Pitch and loudness of a piano's partials over all its strikes.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HeardPartials {
    /// Middle level of each partial in dB below the loudest of its strike, by key number and partial. Struck keys only.
    levels: BTreeMap<usize, BTreeMap<u32, f64>>,
    /// The A's: middle cents of each partial above its harmonic, counted from the first partial.
    ladders: BTreeMap<(usize, u32), f64>,
}

/// The A's from A0 to A6.
const LADDER_KEYS: [i32; 7] = [1, 13, 25, 37, 49, 61, 73];

impl HeardPartials {
    /// Gathers them from the strikes.
    pub fn new(readings: &[Reading]) -> HeardPartials {
        let mut levels: BTreeMap<usize, BTreeMap<u32, Vec<f64>>> = BTreeMap::new();
        let mut ladders: BTreeMap<(usize, u32), Vec<f64>> = BTreeMap::new();
        for reading in readings {
            let n = reading.key.number() as usize;
            if reading.partials.len() >= 2 {
                let top = reading
                    .partials
                    .iter()
                    .map(|p| p.level)
                    .fold(f64::MIN, f64::max);
                let key = levels.entry(n).or_default();
                for p in &reading.partials {
                    key.entry(p.number).or_default().push(p.level - top);
                }
            }
            let first = reading.partials.iter().find(|p| p.number == 1);
            if let Some(first) = first
                && LADDER_KEYS.contains(&reading.key.number())
                && reading.inharmonicity > 0.0
            {
                for p in &reading.partials {
                    let above = cents(p.frequency, f64::from(p.number) * first.frequency);
                    ladders.entry((n, p.number)).or_default().push(above);
                }
            }
        }
        HeardPartials {
            levels: levels
                .into_iter()
                .map(|(n, key)| (n, key.into_iter().map(|(k, v)| (k, median(v))).collect()))
                .collect(),
            ladders: ladders.into_iter().map(|(at, v)| (at, median(v))).collect(),
        }
    }

    /// Level of partial `k` of key `n` in dB, averaged over neighbouring keys, or a plain roll-off where nothing was heard.
    pub(super) fn level(&self, n: usize, k: u32) -> f64 {
        let (number, partial) = (n as f64, f64::from(k));
        let mut weights = 0.15;
        let mut sum = 0.15 * -(partial - 1.0) * (1.0 + 0.1 * number);
        for (m, key) in self.levels.range(n.saturating_sub(4)..=n + 4) {
            let d = *m as f64 - number;
            let w = (-0.5 * d * d / 4.0).exp();
            weights += w;
            sum += w * key.get(&k).copied().unwrap_or(-60.0);
        }
        (sum / weights).max(-60.0)
    }

    /// Cents partial `k` of an A sits above k times its first, as heard. `expected` is what the fitted string says: it stands
    /// in where nothing was heard, or where what was heard is too far off it to be true.
    pub(super) fn ladder(&self, n: usize, k: u32, expected: f64) -> f64 {
        match self.ladders.get(&(n, k)) {
            Some(heard) if (heard - expected).abs() < 3.0 + 0.15 * expected => *heard,
            _ => expected,
        }
    }
}
