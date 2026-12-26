//! What every curve is worked out from, and the sums they share.

use crate::curve::{Curve, CurveMethod};
use crate::keyboard::{KeyboardModel, USUAL_BREAK};
use crate::math::{PerKey, solve3};
use crate::temperament::Temperament;

/// Cents of each string's first partial from equal temperament. Numbered by key, 1 to 88 (entry 0 is unused), so that the
/// formulas read as they were published.
pub(super) type Cents = [f64; 89];

/// The strings a curve is for.
pub(super) struct Strings<'a> {
    pub a4: f64,
    pub model: &'a KeyboardModel,
    pub stiffness: PerKey<f64>,
}

/// An interval a least-squares curve should have: partial `a` of key `n` and partial `b` of key `m` should meet.
#[derive(Clone, Copy)]
pub(super) struct Wish {
    pub n: usize,
    pub m: usize,
    pub a: f64,
    pub b: f64,
    pub weight: f64,
}

impl<'a> Strings<'a> {
    pub fn new(a4: f64, model: &'a KeyboardModel) -> Strings<'a> {
        Strings {
            a4,
            model,
            stiffness: model.all(),
        }
    }

    /// B of key `n`.
    pub fn b(&self, n: usize) -> f64 {
        self.stiffness[n - 1]
    }

    /// Cents partial `k` of key `n` sits above k times the first partial.
    pub fn rise(&self, n: usize, k: f64) -> f64 {
        let b = self.b(n);
        600.0 * ((1.0 + k * k * b) / (1.0 + b)).log2()
    }

    /// Lowest plain key.
    pub fn break_at(&self) -> usize {
        self.model
            .lowest_plain
            .map_or(USUAL_BREAK, |key| key.number()) as usize
    }

    /// The curve through these first partials.
    pub fn curve(&self, method: CurveMethod, s: &Cents) -> Curve {
        let first_partial: PerKey<f64> = std::array::from_fn(|i| s[i + 1]);
        let cents =
            std::array::from_fn(|i| first_partial[i] - 600.0 * (1.0 + self.stiffness[i]).log2());
        self.finish(method, cents, first_partial)
    }

    pub fn finish(
        &self,
        method: CurveMethod,
        cents: PerKey<f64>,
        first_partial: PerKey<f64>,
    ) -> Curve {
        Curve {
            method,
            temperament: Temperament::Equal,
            a4: self.a4,
            cents,
            first_partial,
            inharmonicity: self.stiffness,
            evened: 0.0,
        }
    }

    /// Least squares over many intervals at once, plus a penalty on the third difference that keeps the curve smooth.
    /// `smoothing(i)` is its weight over keys i to i + 3. A4 stays at 0.
    pub fn solve(&self, wishes: &[Wish], smoothing: impl Fn(usize) -> f64) -> Cents {
        const N: usize = 88;
        let mut a = vec![[0.0; N]; N];
        let mut y = [0.0; N];
        let mut add = |keys: &[usize], factors: &[f64], value: f64, weight: f64| {
            for (i, f) in keys.iter().zip(factors) {
                y[*i] += weight * f * value;
                for (j, g) in keys.iter().zip(factors) {
                    a[*i][*j] += weight * f * g;
                }
            }
        };
        for w in wishes.iter().filter(|w| w.m <= N && w.weight > 0.0) {
            let apart = 100.0 * (w.m - w.n) as f64;
            let gap =
                self.rise(w.n, w.a) - self.rise(w.m, w.b) - apart + 1200.0 * (w.a / w.b).log2();
            add(&[w.m - 1, w.n - 1], &[1.0, -1.0], gap, w.weight);
        }
        for i in 0..N - 3 {
            add(
                &[i, i + 1, i + 2, i + 3],
                &[-1.0, 3.0, -3.0, 1.0],
                0.0,
                smoothing(i + 1),
            );
        }
        add(&[48], &[1.0], 0.0, 1e6);
        let x = eliminate(a, y);
        let mut s = [0.0; 89];
        for n in 1..=N {
            s[n] = x[n - 1] - x[48];
        }
        s
    }

    /// Real strings differ from their neighbours, and a curve that follows each one leaves thirds that speed up in jerks.
    /// Tuners even out the middle by ear at partials 4 and 5, so from about C3 to E5 the 4th partials are put on a smooth
    /// line (a local parabola, about four keys each side), fading out over the next keys.
    pub fn even_middle(&self, s: &Cents) -> Cents {
        let mut fourth = [0.0; 89];
        for n in 1..=88 {
            fourth[n] = s[n] + self.rise(n, 4.0);
        }
        let mut change = [0.0; 89];
        for n in 23..=63usize {
            let mut m = [[0.0; 4]; 3];
            for (k, v) in fourth.iter().enumerate().skip(n - 13).take(27) {
                let x = (k as f64 - n as f64) / 5.0;
                let w = (-0.5 * x * x).exp();
                let p = [1.0, x, x * x];
                for (row, pi) in m.iter_mut().zip(p) {
                    for (cell, q) in row.iter_mut().zip([p[0], p[1], p[2], *v]) {
                        *cell += w * pi * q;
                    }
                }
            }
            change[n] = solve3(m)[0] - fourth[n];
        }
        let mut out = *s;
        for n in 23..=63usize {
            let fade = ((n as f64 - 22.0) / 6.0)
                .min((64.0 - n as f64) / 7.0)
                .clamp(0.0, 1.0);
            out[n] = s[n] + (change[n] - change[49]) * fade;
        }
        out
    }
}

/// Solves a symmetric positive definite system by Gaussian elimination.
pub(super) fn eliminate<const N: usize>(mut a: Vec<[f64; N]>, mut y: [f64; N]) -> [f64; N] {
    for k in 0..N {
        let pivot = a[k];
        for r in k + 1..N {
            let f = a[r][k] / pivot[k];
            if f != 0.0 {
                for c in k..N {
                    a[r][c] -= f * pivot[c];
                }
                y[r] -= f * y[k];
            }
        }
    }
    let mut x = [0.0; N];
    for k in (0..N).rev() {
        x[k] = (k + 1..N).fold(y[k], |s, c| s - a[k][c] * x[c]) / a[k][k];
    }
    x
}
