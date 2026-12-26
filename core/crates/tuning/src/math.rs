//! Small numeric helpers, and the change of units at the door of the proven crate.

use std::f64::consts::{LN_2, SQRT_2, TAU};

use opentuner_dsp::KEY_COUNT;

/// One value per key, lowest first. Index with [`Key::index`](opentuner_dsp::Key::index).
pub type PerKey<T> = [T; KEY_COUNT];

/// Distance from `b` up to `a` in cents.
pub(crate) fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

/// Frequency ratio of an interval in cents.
pub(crate) fn ratio(cents: f64) -> f64 {
    (cents / 1200.0).exp2()
}

/// Equal-tempered pitch of the key at `index`.
pub(crate) fn equal(a4: f64, index: usize) -> f64 {
    a4 * ((index as f64 - 48.0) / 12.0).exp2()
}

/// Frequency of partial `k` of a string.
pub(crate) fn partial(fundamental: f64, inharmonicity: f64, k: f64) -> f64 {
    k * fundamental * (1.0 + inharmonicity * k * k).sqrt()
}

/// B from two partials (number, frequency) of one string: exact on clean partials.
pub(crate) fn two_partials(a: (f64, f64), b: (f64, f64)) -> f64 {
    let r = ((a.0 * b.1) / (b.0 * a.1)).powi(2);
    (1.0 - r) / (r * a.0 * a.0 - b.0 * b.0)
}

/// Change in ln B that moves partial 2 by a cent.
pub(crate) fn per_cent(b: f64) -> f64 {
    1.0 / (600.0 / LN_2 * (4.0 * b / (1.0 + 4.0 * b) - b / (1.0 + b)))
}

/// Nearest integer, halves rounded up.
pub(crate) fn round(v: f64) -> f64 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// Power to decibels.
pub(crate) fn db(power: f64) -> f64 {
    10.0 * power.log10()
}

/// Middle value, the mean of the two middle ones of an even count; NaN when empty.
pub(crate) fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    match values.len() {
        0 => f64::NAN,
        n if n % 2 == 1 => values[mid],
        _ => (values[mid - 1] + values[mid]) / 2.0,
    }
}

/// Middle value, the upper one of an even count.
pub(crate) fn upper_median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied()
}

/// Offset in bins of a peak's top from the logs of three neighbouring powers.
pub(crate) fn peak_offset(left: f64, top: f64, right: f64) -> f64 {
    let (a, b, c) = (left.ln(), top.ln(), right.ln());
    let den = a - 2.0 * b + c;
    if den < 0.0 {
        (0.5 * (a - c) / den).clamp(-0.5, 0.5)
    } else {
        0.0
    }
}

/// `len` samples of `audio` from `from`, under a Hann window.
pub(crate) fn windowed(audio: &[f32], from: usize, len: usize) -> Vec<f64> {
    let step = TAU / (len as f64 - 1.0);
    (0..len)
        .map(|i| {
            let x = audio.get(from + i).copied().unwrap_or(0.0);
            f64::from(x) * (0.5 - 0.5 * (step * i as f64).cos())
        })
        .collect()
}

/// Power of the first half of the bins of a transform of `size` samples, a power of two.
pub(crate) fn power_spectrum(signal: &[f64], size: usize) -> Vec<f64> {
    let mut re = vec![0.0; size];
    let mut im = vec![0.0; size];
    for (slot, v) in re.iter_mut().zip(signal) {
        *slot = *v;
    }
    transform(&mut re, &mut im);
    re.iter()
        .zip(&im)
        .take(size / 2)
        .map(|(a, b)| a * a + b * b)
        .collect()
}

/// Radix-2 transform in place.
fn transform(re: &mut [f64], im: &mut [f64]) {
    let size = re.len();
    let bits = size.trailing_zeros();
    for i in 0..size {
        let j = (i as u32).reverse_bits() as usize >> (32 - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let twiddles: Vec<(f64, f64)> = (0..size / 2)
        .map(|k| (-TAU * k as f64 / size as f64).sin_cos())
        .collect();
    let mut wing = 1;
    while wing < size {
        let stride = size / (2 * wing);
        for start in (0..size).step_by(2 * wing) {
            for j in 0..wing {
                let (sin, cos) = twiddles[j * stride];
                let (k, l) = (start + j, start + j + wing);
                let tr = re[l] * cos - im[l] * sin;
                let ti = re[l] * sin + im[l] * cos;
                re[l] = re[k] - tr;
                im[l] = im[k] - ti;
                re[k] += tr;
                im[k] += ti;
            }
        }
        wing *= 2;
    }
}

/// Power of `x` at one frequency (Goertzel).
fn power_at(x: &[f64], sample_rate: f64, frequency: f64) -> f64 {
    let c = 2.0 * (TAU * frequency / sample_rate).cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for v in x {
        (s1, s2) = (v + c * s1 - s2, s1);
    }
    f64::max(s1 * s1 + s2 * s2 - c * s1 * s2, 0.0)
}

/// A steady beat heard in the loudness of one partial.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beating {
    /// Peak-to-peak swing in dB.
    pub depth: f64,
    /// Beats a second.
    pub rate: f64,
    /// Share of the wobble that is this beat.
    pub share: f64,
    /// Seconds listened to.
    pub seconds: f64,
}

/// Beating of the partial at `frequency` between two samples; `None` under 0.4 s. The audio engine has the same reader for
/// unisons, but keeps it to itself.
pub(crate) fn beating(
    audio: &[f32],
    sample_rate: f64,
    frequency: f64,
    from: usize,
    to: usize,
) -> Option<Beating> {
    let (frame, hop) = (
        round(0.05 * sample_rate) as usize,
        round(0.01 * sample_rate) as usize,
    );
    let mut level: Vec<f64> = (from..)
        .step_by(hop)
        .take_while(|at| at + frame <= to)
        .map(|at| db(power_at(&windowed(audio, at, frame), sample_rate, frequency) + 1e-20))
        .collect();
    if level.len() < 40 {
        return None;
    }
    let n = level.len() as f64;
    // the overall decay, a parabola, comes off first
    let mut m = [[0.0; 4]; 3];
    for (i, &v) in level.iter().enumerate() {
        let t = i as f64 / n;
        let powers = [1.0, t, t * t];
        for (row, p) in m.iter_mut().zip(powers) {
            for (cell, q) in row.iter_mut().zip([powers[0], powers[1], powers[2], v]) {
                *cell += p * q;
            }
        }
    }
    let [a, b, c] = solve3(m);
    for (i, v) in level.iter_mut().enumerate() {
        let t = i as f64 / n;
        *v -= a + b * t + c * t * t;
    }
    let variance = level.iter().map(|v| v * v).sum::<f64>() / n;
    let seconds = n / 100.0;
    let (mut best, mut rate) = (0.0, 0.0);
    let mut f = (1.3 / seconds).max(0.5);
    while f <= 20.0 {
        let p = power_at(&level, 100.0, f);
        if p > best {
            (best, rate) = (p, f);
        }
        f += 0.02;
    }
    let power = 2.0 * best / (n * n);
    Some(Beating {
        depth: 2.0 * SQRT_2 * variance.sqrt(),
        rate,
        share: if variance > 0.0 {
            (power / (2.0 * variance)).min(1.0)
        } else {
            0.0
        },
        seconds,
    })
}

/// Solves three equations given as rows of coefficients and right-hand side.
pub(crate) fn solve3(mut m: [[f64; 4]; 3]) -> [f64; 3] {
    for i in 0..3 {
        let pivot = m[i];
        for (r, row) in m.iter_mut().enumerate() {
            if r != i {
                let f = row[i] / pivot[i];
                for c in i..4 {
                    row[c] -= f * pivot[c];
                }
            }
        }
    }
    [m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]]
}

/// Ordinary decimals to and from the whole-number steps of the proven crate.
pub(crate) mod steps {
    use opentuner_math::{B_ONE, CENT};

    use super::PerKey;

    const HERTZ: f64 = 4_294_967_296.0;

    pub fn from_cents(v: i64) -> f64 {
        v as f64 / CENT as f64
    }

    pub fn all_from_cents(v: &PerKey<i64>) -> PerKey<f64> {
        v.map(from_cents)
    }

    /// NaN becomes 0, and anything past ten octaves is held there.
    pub fn cents(v: f64) -> i64 {
        (v.clamp(-12_000.0, 12_000.0) * CENT as f64).round() as i64
    }

    /// Held to B = 1, far beyond any string.
    pub fn stiffness(b: f64) -> u64 {
        (b.clamp(0.0, 1.0) * B_ONE as f64).round() as u64
    }

    pub fn hertz(f: f64) -> u64 {
        (f.clamp(0.0, 65_535.0) * HERTZ).round() as u64
    }

    pub fn from_hertz(f: u64) -> f64 {
        f as f64 / HERTZ
    }
}
