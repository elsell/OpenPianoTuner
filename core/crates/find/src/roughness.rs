//! Least roughness (Giordano 2015): how loud each partial sounds. The proven crate finds the width at which each octave sounds
//! smoothest.

use crate::heard::Levels;
use openpianotuner_math::rough::{self, Loudness};
use openpianotuner_math::{CENT, KEYS};

/// The loudness of a key's loudest partial in the proven crate.
const FULL: f64 = 2_147_483_648.0;

/// Width of the octave above each of keys 1 to 76, between first partials, past 1200 cents. Not steadied yet.
pub(crate) fn widths(b: &[u64; KEYS], a4: f64, levels: &Levels) -> Option<[i64; 76]> {
    let partial = |n, k| (10f64.powf(levels.at(n, k) / 20.0) * FULL).round() as u64;
    let loudness: Loudness =
        std::array::from_fn(|i| std::array::from_fn(|j| partial(i + 1, j as u32 + 1)));
    rough::widths(b, (a4 * CENT as f64).round() as u64, &loudness)
}
