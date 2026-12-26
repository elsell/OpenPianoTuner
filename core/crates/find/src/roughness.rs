//! Least roughness (Giordano 2015): the width at which each octave sounds smoothest.

use crate::heard::Levels;
use crate::{Strings, pitch, steps};
use opentuner_math::KEYS;

/// Roughness of two tones, the upper one moved by some cents (Plomp and Levelt's curve as Sethares wrote it).
fn roughness(lower: &[(f64, f64)], upper: &[(f64, f64)], cents: f64) -> f64 {
    let ratio = (cents / 1200.0).exp2();
    let mut sum = 0.0;
    for (f, a) in lower {
        for (g, b) in upper {
            let g = g * ratio;
            let z = 0.24 / (0.021 * f.min(g) + 19.0) * (g - f).abs();
            if z <= 3.0 {
                sum += a * b * ((-3.5 * z).exp() - (-5.75 * z).exp());
            }
        }
    }
    sum
}

/// Width of the octave above each of keys 1 to 76, between first partials, past 1200 cents. Not steadied yet.
pub(crate) fn widths(b: &[u64; KEYS], a4: f64, levels: &Levels) -> [i64; 76] {
    const STEP: f64 = 0.25;
    let strings = Strings::new(b);
    // frequency and loudness of each partial, the first one on equal temperament
    let tone = |n: usize, partials: u32| -> Vec<(f64, f64)> {
        let partial = |k| (pitch(a4, n, strings.rise(n, k)) * f64::from(k), k);
        let audible = (1..=partials)
            .map(partial)
            .take_while(|(f, _)| *f <= 12_000.0);
        audible
            .map(|(f, k)| (f, 10f64.powf(levels.at(n, k) / 20.0)))
            .collect()
    };
    std::array::from_fn(|i| {
        let n = i + 1;
        let partials = match n {
            ..=25 => 16,
            26..=37 => 10,
            38..=49 => 8,
            _ => 6,
        };
        let (lower, upper) = (tone(n, partials), tone(n + 12, partials / 2));
        let rough = |x| roughness(&lower, &upper, x);
        let limit = (strings.rise(n, 8) * 1.2 + 6.0).min(60.0);
        let tries = ((limit + 4.0) / STEP).floor() as usize;
        let (best, least) = (0..=tries)
            .map(|i| i as f64 * STEP - 4.0)
            .map(|x| (x, rough(x)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("at least one try");
        // the bottom of a parabola through the best and its neighbours
        let (p, q) = (rough(best - STEP), rough(best + STEP));
        let bend = p - 2.0 * least + q;
        let nudge = if bend > 0.0 {
            0.5 * STEP * (p - q) / bend
        } else {
            0.0
        };
        steps(best + nudge.clamp(-STEP, STEP))
    })
}
