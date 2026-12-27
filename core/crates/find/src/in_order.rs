//! Thirds and sixths between F3 and A4 that speed up in order.

use crate::{Strings, pitch, steps};
use openpianotuner_math::{A4, CENT, KEYS, tables::WINDOWS};
use std::f64::consts::LN_2;

/// Beats a second by which each interval should outrun the one before.
const MARGIN: f64 = 0.12;
/// A key that would have to move further than this many cents means the strings are too uneven for it.
const TOO_FAR: f64 = 3.0;

/// The least that keys F3 to G♯4 have to move to put every window in order: least squares with inequalities, one at a time.
/// All 0 when that takes too much. `x` holds the targets, all in the proven crate's steps.
pub(crate) fn moves(b: &[u64; KEYS], x: &[i64; KEYS], a4: f64) -> [i64; KEYS] {
    let strings = Strings::new(b);
    let start: [f64; KEYS] = std::array::from_fn(|i| pitch(a4, i + 1, x[i] as f64 / CENT as f64));
    // each window as the keys in it and how much of their pitch counts: how far the faster interval outruns the slower one is the sum.
    // Minor thirds are narrow, so theirs count the other way
    let windows = WINDOWS.map(|w| {
        let way = |lower: u64, upper: u64| if upper - lower == 3 { -1.0 } else { 1.0 };
        let (slower, faster) = (way(w[0], w[1]), way(w[4], w[5]));
        let ends = [
            (w[5], w[7], faster),
            (w[4], w[6], -faster),
            (w[1], w[3], -slower),
            (w[0], w[2], slower),
        ];
        let mut keys: Vec<(usize, f64)> = Vec::with_capacity(4);
        for (key, k, way) in ends {
            let (n, k) = (key as usize, k as f64);
            let counts = way * k * (1.0 + strings.0[n] * k * k).sqrt();
            match keys.iter_mut().find(|other| other.0 == n) {
                Some(other) => other.1 += counts,
                None => keys.push((n, counts)),
            }
        }
        keys
    });
    let (mut now, mut moved) = (start, [0.0f64; KEYS]);
    let mut pull = [0.0; WINDOWS.len()];
    for _ in 0..4000 {
        let mut worst = 0.0f64;
        for (keys, pull) in windows.iter().zip(&mut pull) {
            let need = MARGIN - keys.iter().map(|(n, counts)| now[*n] * counts).sum::<f64>();
            worst = worst.max(need);
            // how the sum changes per cent a key moves
            let slope = |n: usize, counts: f64| {
                if n == A4 {
                    0.0
                } else {
                    now[n] * counts * LN_2 / 1200.0
                }
            };
            let slopes: Vec<(usize, f64)> = keys
                .iter()
                .map(|(n, counts)| (*n, slope(*n, *counts)))
                .collect();
            let step = (need / slopes.iter().map(|s| s.1 * s.1).sum::<f64>()).max(-*pull);
            if step != 0.0 {
                *pull += step;
                for (n, slope) in slopes {
                    moved[n] += step * slope;
                    now[n] = start[n] * (moved[n] / 1200.0).exp2();
                }
            }
        }
        if worst < 0.01 || moved.iter().any(|v| v.is_nan() || v.abs() > 50.0) {
            break;
        }
    }
    if moved.iter().all(|v| v.abs() <= TOO_FAR) {
        moved.map(steps)
    } else {
        [0; KEYS]
    }
}
