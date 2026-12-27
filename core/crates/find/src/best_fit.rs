//! Solver for "Interval-weighted", "Pure twelfths" and "Two intervals".

use openpianotuner_math::tables::INTERVALS;
use openpianotuner_math::{A4, KEYS, curve::offset_of, fit};

/// How much smoothness counts at keys i to i + 3 (from 0): the same numbers as the proven crate's.
fn smoothness(kind: usize, i: usize, lowest_plain: usize) -> f64 {
    let spans_break = i < lowest_plain && i + 4 >= lowest_plain;
    match kind {
        fit::WEIGHTED => 0.0,
        fit::TWELFTHS if spans_break => 300.0,
        _ if spans_break => 30_000.0,
        fit::TWO => 15_000_000.0,
        _ if i + 1 < lowest_plain => 300_000.0,
        _ => 1_500_000.0,
    }
}

/// The curve that nothing pulls on, by Newton's method on the proven crate's own `slope`. The problem is a parabola, so the first
/// step solves it and the others only take up rounding.
pub(crate) fn propose(kind: usize, b: &[u64; KEYS], lowest_plain: usize) -> [i64; KEYS] {
    let mut a = vec![[0.0; KEYS]; KEYS];
    for n in 0..KEYS {
        for (r, interval) in INTERVALS.iter().enumerate() {
            let m = n + interval[0] as usize;
            if m < KEYS {
                let w = fit::weight(kind, n, r) as f64;
                a[n][n] += w;
                a[m][m] += w;
                a[n][m] -= w;
                a[m][n] -= w;
            }
        }
        if n + 3 < KEYS {
            let w = smoothness(kind, n, lowest_plain);
            let bend = [-1.0, 3.0, -3.0, 1.0];
            for (i, p) in bend.iter().enumerate() {
                for (j, q) in bend.iter().enumerate() {
                    a[n + i][n + j] += w * p * q;
                }
            }
        }
    }
    // A4 does not move
    for row in &mut a {
        row[A4] = 0.0;
    }
    a[A4] = [0.0; KEYS];
    a[A4][A4] = 1.0;

    let mut x = b.map(|b| -offset_of(b, 1));
    for _ in 0..4 {
        let pull = |n| match n {
            A4 => 0.0,
            _ => -(fit::slope(kind, b, lowest_plain, &x, n) as f64),
        };
        let moves = solve(a.clone(), std::array::from_fn(pull));
        for (x, by) in x.iter_mut().zip(moves) {
            *x += by.round() as i64;
        }
    }
    x
}

/// Solves a symmetric positive definite system by Gaussian elimination.
fn solve(mut a: Vec<[f64; KEYS]>, mut y: [f64; KEYS]) -> [f64; KEYS] {
    for k in 0..KEYS {
        let pivot = a[k];
        for r in k + 1..KEYS {
            let f = a[r][k] / pivot[k];
            if f != 0.0 {
                for c in k..KEYS {
                    a[r][c] -= f * pivot[c];
                }
                y[r] -= f * y[k];
            }
        }
    }
    for k in (0..KEYS).rev() {
        y[k] = (k + 1..KEYS).fold(y[k], |s, c| s - a[k][c] * y[c]) / a[k][k];
    }
    y
}
