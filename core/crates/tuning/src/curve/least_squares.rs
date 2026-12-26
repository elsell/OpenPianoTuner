//! Curves that come nearest to a list of wishes, all weighed at once.

use crate::curve::strings::{Strings, Wish, eliminate};
use crate::curve::{Curve, CurveMethod};

/// Which partials should meet across the octave above key `n`: partial 2q of the lower with partial q of the upper. About 4.4
/// at A0, 2.75 at C4, towards 1 at the top (Rigaud et al. 2013).
fn octave_type(n: usize) -> f64 {
    3.5 / 2.0 * (1.0 - erf((n as f64 + 20.0 - 60.0) / 25.0)) + 1.0
}

fn erf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs());
    let series = ((((1.061405429 * t - 1.453152027) * t + 1.421413741) * t - 0.284496736) * t
        + 0.254829592)
        * t;
    let value = 1.0 - series * (-x * x).exp();
    if x > 0.0 {
        value
    } else if x < 0.0 {
        -value
    } else {
        0.0
    }
}

/// Octaves of every type by register, twelfths, double octaves, and fifths and fourths at their equal-tempered width. The
/// misfits are in cents, not beats, so treble octaves aren't swamped by how fast they beat.
pub(super) fn interval_weighted(strings: &Strings) -> Curve {
    const TWELFTH: f64 = 0.5;
    const DOUBLE_OCTAVE: f64 = 0.5;
    const FIFTH_AND_FOURTH: f64 = 0.25;
    const OCTAVE_SPREAD: f64 = 0.7;
    /// Every key but A4, whose first partial is held at the reference.
    const N: usize = 87;

    let slot = |n: usize| match n {
        49 => None,
        ..49 => Some(n - 1),
        _ => Some(n - 2),
    };
    let fork = -600.0 * (1.0 + strings.b(49)).log2();
    let mut a = vec![[0.0; N]; N];
    let mut y = [0.0; N];
    let mut add = |n: usize,
                   semitones: usize,
                   a_partial: f64,
                   b_partial: f64,
                   weight: f64,
                   tempered: bool| {
        let m = n + semitones;
        if m > 88 || weight <= 0.0 {
            return;
        }
        // partials high in the treble are faint and short: half weight at 4 kHz
        let meets_at = b_partial * strings.a4 * ((m as f64 - 49.0) / 12.0).exp2();
        let weight = weight / (1.0 + (meets_at / 4000.0).powi(4));
        let pure = 1200.0 * (a_partial / b_partial).log2() - 100.0 * semitones as f64;
        let stiff = (1.0 + strings.b(n) * a_partial * a_partial)
            / (1.0 + strings.b(m) * b_partial * b_partial);
        let gap = pure + 600.0 * stiff.log2() - if tempered { pure } else { 0.0 };
        let gap = gap + if n == 49 { fork } else { 0.0 } - if m == 49 { fork } else { 0.0 };
        let (i, j) = (slot(n), slot(m));
        if let Some(i) = i {
            a[i][i] += weight;
            y[i] -= weight * gap;
        }
        if let Some(j) = j {
            a[j][j] += weight;
            y[j] += weight * gap;
        }
        if let (Some(i), Some(j)) = (i, j) {
            a[i][j] -= weight;
            a[j][i] -= weight;
        }
    };
    for n in 1..=88 {
        let centre = octave_type(n);
        let types = [1.0, 2.0, 3.0, 4.0, 5.0];
        let share = types.map(|q: f64| (-0.5 * ((q - centre) / OCTAVE_SPREAD).powi(2)).exp());
        let total: f64 = share.iter().sum();
        for (q, share) in types.into_iter().zip(share) {
            add(n, 12, 2.0 * q, q, share / total, false);
        }
        add(n, 19, 3.0, 1.0, TWELFTH, false);
        add(n, 24, 4.0, 1.0, DOUBLE_OCTAVE, false);
        add(n, 7, 3.0, 2.0, FIFTH_AND_FOURTH, true);
        add(n, 5, 4.0, 3.0, FIFTH_AND_FOURTH, true);
    }
    let x = eliminate(a, y);
    let cents: [f64; 88] = std::array::from_fn(|i| slot(i + 1).map_or(fork, |slot| x[slot]));
    let first_partial =
        std::array::from_fn(|i| cents[i] + 600.0 * (1.0 + strings.stiffness[i]).log2());
    strings.finish(CurveMethod::IntervalWeighted, cents, first_partial)
}

/// Smoothing over keys i to i + 3 touches the break. A jump in stiffness there is taken up by the wound strings, not passed
/// up the piano.
fn spans_break(i: usize, plain: usize) -> bool {
    i <= plain && i + 3 >= plain
}

/// Partial 3 of a key meets partial 1 of the key a twelfth up; 6:3 octaves take over in the low bass.
pub(super) fn pure_twelfths(strings: &Strings) -> Curve {
    let mut wishes = Vec::new();
    for n in 1..=88 {
        let u = ((n as f64 - 13.0) / 15.0).clamp(0.0, 1.0); // 0 at A1, 1 from C3 up
        wishes.push(Wish {
            n,
            m: n + 19,
            a: 3.0,
            b: 1.0,
            weight: 0.05 + 0.95 * u,
        });
        wishes.push(Wish {
            n,
            m: n + 12,
            a: 6.0,
            b: 3.0,
            weight: 1.0 - u,
        });
    }
    let plain = strings.break_at();
    let s = strings.solve(&wishes, |i| match i {
        _ if spans_break(i, plain) => 1e-4,
        _ if i < plain => 0.1,
        _ => 0.5,
    });
    strings.curve(CurveMethod::PureTwelfths, &strings.even_middle(&s))
}

/// 6:3 octaves at the bottom, 4:1 double octaves at the top, and the smoothest shape between. The TuneLab manuals describe
/// those ends; their formula for the middle isn't published, so the shape between is OpenTuner's.
pub(super) fn two_intervals(strings: &Strings) -> Curve {
    let mut wishes = Vec::new();
    for n in 1..=24 {
        let weight = ((28.0 - n as f64) / 16.0).clamp(0.1, 1.0);
        wishes.push(Wish {
            n,
            m: n + 12,
            a: 6.0,
            b: 3.0,
            weight,
        });
    }
    for m in 61..=88 {
        let weight = ((m as f64 - 57.0) / 16.0).clamp(0.1, 1.0);
        wishes.push(Wish {
            n: m - 24,
            m,
            a: 4.0,
            b: 1.0,
            weight,
        });
    }
    let plain = strings.break_at();
    let s = strings.solve(&wishes, |i| if spans_break(i, plain) { 0.01 } else { 5.0 });
    strings.curve(CurveMethod::TwoIntervals, &strings.even_middle(&s))
}
