//! How a partial's loudness wobbles: the beating of a unison or of two notes played together.

use crate::math::samples;
use crate::spectrum::Workspace;
use crate::tone::{powers_at, strongest_on_grid};

/// Beating of one partial.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beating {
    /// Approximate peak-to-peak swing in dB.
    pub depth: f64,
    /// Beats per second of the strongest steady beat.
    pub rate: f64,
    /// Share of the wobble that is that one steady beat, 0 to 1.
    pub share: f64,
    /// Seconds looked at.
    pub seconds: f64,
}

/// Beating of the partials at `frequencies` between samples `from` and `to` of `x`; `None` when there is under 0.4 s.
/// The three slots share one pass over the sound; fill unused ones with any frequency.
pub(crate) fn beating(
    work: &mut Workspace,
    x: &[f32],
    sample_rate: f64,
    frequencies: [f64; 3],
    from: i64,
    to: i64,
) -> Option<[Beating; 3]> {
    let (frame, hop) = (samples(0.05, sample_rate), samples(0.01, sample_rate));
    let mut levels = [const { Vec::new() }; 3];
    let mut segment = Vec::new();
    let mut at = from;
    while at + frame <= to {
        work.windowed_into(x, at, frame as usize, &mut segment);
        for (level, p) in levels
            .iter_mut()
            .zip(powers_at(&segment, sample_rate, frequencies))
        {
            level.push(10.0 * (p + 1e-20).log10());
        }
        at += hop;
    }
    (levels[0].len() >= 40).then(|| levels.map(|mut level| wobble(&mut level)))
}

/// Wobble of a level curve sampled every 10 ms, after taking off its overall decay.
fn wobble(level: &mut [f64]) -> Beating {
    let n = level.len() as f64;
    remove_quadratic(level);
    let variance = level.iter().map(|v| v * v).sum::<f64>() / n;
    let seconds = n / 100.0;
    let slowest = (1.3 / seconds).max(0.5);
    let (rate, power) = strongest_on_grid(level, 100.0, slowest, 20.0, 0.02)
        .filter(|b| b.1 > 0.0)
        .unwrap_or_default();
    let power = 2.0 * power / (n * n);
    Beating {
        depth: 2.0 * std::f64::consts::SQRT_2 * variance.sqrt(),
        rate,
        share: if variance > 0.0 {
            (power / (2.0 * variance)).min(1.0)
        } else {
            0.0
        },
        seconds,
    }
}

/// Subtracts the least-squares parabola.
fn remove_quadratic(y: &mut [f64]) {
    let n = y.len() as f64;
    let mut m = [[0.0; 4]; 3];
    for (i, &v) in y.iter().enumerate() {
        let t = i as f64 / n;
        let powers = [1.0, t, t * t];
        for (row, p) in m.iter_mut().zip(powers) {
            for (cell, q) in row.iter_mut().zip([powers[0], powers[1], powers[2], v]) {
                *cell += p * q;
            }
        }
    }
    for c in 0..3 {
        let pivot = m[c];
        for row in m.iter_mut().skip(c + 1) {
            let k = row[c] / pivot[c];
            for j in c..4 {
                row[j] -= k * pivot[j];
            }
        }
    }
    let mut fit = [0.0; 3];
    for r in (0..3).rev() {
        let known: f64 = (r + 1..3).map(|j| m[r][j] * fit[j]).sum();
        fit[r] = (m[r][3] - known) / m[r][r];
    }
    for (i, v) in y.iter_mut().enumerate() {
        let t = i as f64 / n;
        *v -= fit[0] + fit[1] * t + fit[2] * t * t;
    }
}
