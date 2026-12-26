//! Curves built outward from a temperament octave, after two patents.

use crate::curve::heard::HeardPartials;
use crate::curve::strings::{Cents, Strings};
use crate::curve::{Curve, CurveMethod};

/// An interval by its partials and semitones.
type Interval = (f64, f64, usize);
const O21: Interval = (2.0, 1.0, 12);
const O42: Interval = (4.0, 2.0, 12);
const O63: Interval = (6.0, 3.0, 12);
const T31: Interval = (3.0, 1.0, 19);
const T62: Interval = (6.0, 2.0, 19);
const T93: Interval = (9.0, 3.0, 19);
const D41: Interval = (4.0, 1.0, 24);
const D82: Interval = (8.0, 2.0, 24);

/// R. Koval's mix, posted 31 July 2024: from each key on, the share of each interval in percent.
const MIX: [(f64, [(Interval, f64); 3]); 9] = [
    (1.0, [(O63, 34.0), (T93, 34.0), (D82, 32.0)]),
    (13.0, [(O63, 45.0), (T62, 45.0), (D82, 10.0)]),
    (19.0, [(O63, 35.0), (T62, 25.0), (D82, 40.0)]),
    (28.0, [(O63, 30.0), (T62, 30.0), (O42, 40.0)]),
    (37.0, [(O63, 30.0), (O42, 40.0), (O21, 30.0)]),
    (49.0, [(O63, 30.0), (O42, 40.0), (O21, 30.0)]),
    (61.0, [(D41, 30.0), (O42, 30.0), (T31, 40.0)]),
    (70.0, [(D41, 40.0), (T31, 60.0), (O21, 0.0)]),
    (88.0, [(D41, 40.0), (T31, 60.0), (O21, 0.0)]),
];

/// The mix at key `n`, sliding from one line of the table to the next.
fn mix_at(n: usize) -> Vec<(Interval, f64)> {
    let n = n as f64;
    let i = (1..MIX.len() - 1)
        .take_while(|i| MIX[*i].0 <= n)
        .last()
        .unwrap_or(0);
    let ((n0, from), (n1, to)) = (MIX[i], MIX[i + 1]);
    let u = ((n - n0) / (n1 - n0)).clamp(0.0, 1.0);
    let mut mix: Vec<(Interval, f64)> = Vec::new();
    let sliding = from
        .map(|(k, w)| (k, (1.0 - u) * w))
        .into_iter()
        .chain(to.map(|(k, w)| (k, u * w)));
    for (kind, weight) in sliding {
        match mix.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, w)) => *w += weight,
            None => mix.push((kind, weight)),
        }
    }
    mix.retain(|(_, w)| *w > 0.0);
    mix.iter_mut().for_each(|(_, w)| *w /= 100.0);
    mix
}

/// Carpenter's patent: a temperament octave whose 4th partials widen evenly, each key outward as a weighted mix of intervals
/// to keys already set, then smoothing of the interval widths.
pub(super) fn register_mix(strings: &Strings) -> Curve {
    /// How narrow of 4:2 the 2:1 octave A3 to A4 is kept, in cents.
    const NARROW: f64 = 0.67;
    let c = |n: usize, k: f64| strings.rise(n, k);
    let mut s: [Option<f64>; 89] = [None; 89];
    let ratio = c(49, 4.0) / c(37, 4.0);
    let growth = if ratio > 1.0001 {
        ratio.ln() / 12.0
    } else {
        0.0
    };
    let (low, high) = (c(49, 2.0) - NARROW, c(49, 4.0));
    let widths: [f64; 12] = std::array::from_fn(|i| (growth * i as f64).exp());
    let total: f64 = widths.iter().sum();
    let mut fourth = low;
    for i in 0..=12 {
        s[37 + i] = Some(fourth - c(37 + i, 4.0));
        fourth += widths.get(i).map_or(0.0, |w| w / total * (high - low));
    }

    let mix: Vec<Vec<(Interval, f64)>> = (0..=88).map(|n| mix_at(n.max(1))).collect();
    let set = |s: &[Option<f64>; 89], n: usize, upward: bool| {
        let (mut weights, mut sum) = (0.0, 0.0);
        for ((x, y, j), w) in &mix[n] {
            let other = if upward {
                n.checked_sub(*j)
            } else {
                Some(n + j)
            };
            let Some((other, known)) =
                other.and_then(|o| s.get(o).copied().flatten().map(|v| (o, v)))
            else {
                continue;
            };
            let apart = 1200.0 * (x / y).log2() - 100.0 * *j as f64;
            let v = if upward {
                known + c(other, *x) + apart - c(n, *y)
            } else {
                known + c(other, *y) - apart - c(n, *x)
            };
            weights += w;
            sum += w * v;
        }
        (weights > 0.0).then(|| sum / weights)
    };
    for i in 1..=39 {
        if i < 37 {
            s[37 - i] = set(&s, 37 - i, false);
        }
        let n = 49 + i;
        s[n] = set(&s, n, true).or_else(|| s[n - 12].map(|v| v + c(n - 12, 2.0)));
    }
    let mut s: Cents = s.map(|v| v.unwrap_or(0.0));

    // how far each interval width strays from its neighbours', corrected a little less each round
    let width = |s: &Cents, (x, y, j): Interval, lower: usize| {
        let upper = lower + j;
        s[upper] + c(upper, y) + 100.0 * j as f64 - s[lower] - c(lower, x) - 1200.0 * (x / y).log2()
    };
    for round in 1..=6 {
        let mut change = [0.0; 89];
        for n in (1..=88).filter(|n| *n != 49) {
            let (mut sum, mut weights) = (0.0, 0.0);
            for (kind, w) in &mix[n] {
                for upward in [true, false] {
                    let first = if upward {
                        n.checked_sub(kind.2 + 2)
                    } else {
                        n.checked_sub(2)
                    };
                    let Some(first) = first.filter(|f| *f >= 1 && f + 4 + kind.2 <= 88) else {
                        continue;
                    };
                    let v: [f64; 5] = std::array::from_fn(|d| width(&s, *kind, first + d));
                    let stray = 0.15 * v[0] + 0.35 * v[1] + 0.35 * v[3] + 0.15 * v[4] - v[2];
                    sum += w * if upward { stray } else { -stray };
                    weights += w;
                }
            }
            if weights > 0.0 {
                change[n] = sum / f64::max(1.0, weights);
            }
        }
        for n in 1..=88 {
            s[n] += change[n] / f64::from(round);
        }
    }
    let a4 = s[49];
    s.iter_mut().for_each(|v| *v -= a4);
    strings.curve(CurveMethod::RegisterMix, &strings.even_middle(&s))
}

/// Exponential path from 0 to 1 over twelve keys whose steps grow by `ratio` over the octave.
fn path(ratio: f64, i: usize) -> f64 {
    let t = i as f64 / 12.0;
    if (ratio - 1.0).abs() < 1e-3 {
        t
    } else {
        (ratio.powf(t) - 1.0) / (ratio - 1.0)
    }
}

/// Reyburn, US 5,719,343: six sampled A's, each a ladder of partials taken as they were heard, and set paths between them.
pub(super) fn six_as(strings: &Strings, heard: &HeardPartials) -> Curve {
    const TENOR: f64 = 0.66;
    const BASS: f64 = 1.0;
    const DOUBLE_OCTAVE_MAX: f64 = 4.0;
    const TOP_OCTAVE: f64 = 3.0;
    let c = |n: usize, k: u32| strings.rise(n, f64::from(k));
    let lad = |n: usize, k: u32| heard.ladder(n, k, c(n, k));
    // cents of a partial from equal temperament, once its key is set
    let p = |s: &Cents, n: usize, k: u32| s[n] + lad(n, k);

    let mut s: Cents = [0.0; 89];
    s[37] = p(&s, 49, 2) - TENOR - lad(37, 4);
    s[25] = p(&s, 37, 3) - BASS - lad(25, 6);
    let over = (-p(&s, 25, 4) - DOUBLE_OCTAVE_MAX).max(0.0);
    s[25] += over;
    s[37] += over / 3.0;
    let tenor = p(&s, 49, 2) - p(&s, 37, 4);
    let bass = p(&s, 37, 3) - p(&s, 25, 6);
    let double = p(&s, 49, 1) - p(&s, 25, 4);
    // A2 to A4 on partial 4
    let upper_octave = p(&s, 49, 4) - p(&s, 37, 4);
    let lower_octave = p(&s, 37, 4) - p(&s, 25, 4);
    let growth = if lower_octave > 0.05 && upper_octave > 0.05 {
        upper_octave / lower_octave
    } else {
        1.0
    };
    let (a3, a2) = (p(&s, 37, 4), p(&s, 25, 4));
    for i in 1..12 {
        s[37 + i] = a3 + upper_octave * path(growth, i) - c(37 + i, 4);
        s[25 + i] = a2 + lower_octave * path(growth, i) - c(25 + i, 4);
    }
    // A5: mean of the 4:2 octave, the 2:1 octave widened by the tenor's width and the double octave widened by 0.3. The patent
    // prints all three as values of partial 2, but the last two are where partial 1 belongs; taken as printed, A5 comes out too
    // low on a stiff piano.
    s[61] = (p(&s, 49, 4) - lad(61, 2) + (p(&s, 49, 2) + tenor) + (p(&s, 37, 4) + 0.3)) / 3.0;
    s[73] = (p(&s, 61, 2) + tenor + p(&s, 49, 4)) / 2.0;
    let a4 = p(&s, 49, 2);
    let octave = p(&s, 61, 2) - a4;
    for i in 1..12 {
        s[49 + i] = a4 + octave * path(2.0, i) - c(49 + i, 2);
        s[61 + i] = s[61] + (s[73] - s[61]) * path(2.0, i);
    }
    let a7 = p(&s, 61, 4);
    for i in 1..=15 {
        s[73 + i] = s[73] + (a7 - s[73]) * path(TOP_OCTAVE, i);
    }
    // A1 on partial 6, from 6:3 and 8:4 octaves and the double octave; then a straight line up to A2
    let a1 = (p(&s, 25, 3) - 3.0 * bass
        + (p(&s, 25, 4) - (lad(13, 8) - lad(13, 6)))
        + (s[37] + lad(13, 6) - lad(13, 4))
        - double)
        / 3.0;
    s[13] = a1 - lad(13, 6);
    let bass_octave = p(&s, 25, 6) - a1;
    for i in 1..12 {
        s[13 + i] = a1 + bass_octave * i as f64 / 12.0 - c(13 + i, 6);
    }
    // A0 on partial 8, from the 8:4 octave, the 8:2 double octave and the 8:1 triple octave
    let a0 = (p(&s, 13, 4) - bass + p(&s, 25, 2) - double + s[37] - double) / 3.0;
    s[1] = a0 - lad(1, 8);
    let low = p(&s, 13, 8);
    let growth = (bass_octave / lower_octave).powi(2).clamp(0.05, 20.0);
    for i in 1..12 {
        s[13 - i] = low + (a0 - low) * path(growth, i) - c(13 - i, 8);
    }
    strings.curve(CurveMethod::SixAs, &s)
}
