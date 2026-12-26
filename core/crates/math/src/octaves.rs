//! "Least roughness" (after Giordano): how wide each octave sounds smoothest is a matter of hearing, worked out elsewhere and not
//! proven. This steadies those widths and builds the curve from them.

use crate::curve::{offset_of, valid};
use crate::raise::in_range;
use crate::KEYS;

fn min(a: i64, b: i64) -> i64 {
    if a < b { a } else { b }
}
fn max(a: i64, b: i64) -> i64 {
    if a < b { b } else { a }
}
/// The middle one of three. Lean: `middle3_spec`.
fn middle3(a: i64, b: i64, c: i64) -> i64 {
    max(min(a, b), min(max(a, b), c))
}
/// The middle one of five. Lean: `middle5_spec`.
fn middle5(a: i64, b: i64, c: i64, d: i64, e: i64) -> i64 {
    middle3(max(min(a, b), min(c, d)), min(max(a, b), max(c, d)), e)
}

/// The middle width of the octave above key n and its neighbours, two each side (fewer at the ends). n is 0 to 75.
fn median(w: &[i64; 76], n: usize) -> i64 {
    if n == 0 || n == 75 {
        w[n]
    } else if n == 1 || n == 74 {
        middle3(w[n - 1], w[n], w[n + 1])
    } else {
        middle5(w[n - 2], w[n - 1], w[n], w[n + 1], w[n + 2])
    }
}

/// Those averaged with their neighbours, the nearest counting most.
fn steady(w: &[i64; 76], n: usize) -> i64 {
    if n == 0 || n == 75 {
        median(w, n)
    } else if n == 1 || n == 74 {
        (2 * median(w, n - 1) + 3 * median(w, n) + 2 * median(w, n + 1)) / 7
    } else {
        (median(w, n - 2) + 2 * median(w, n - 1) + 3 * median(w, n) + 2 * median(w, n + 1) + median(w, n + 2)) / 9
    }
}

/// First partials: A4 on pitch, A3 to A4 evenly spaced, then octaves up and down.
fn chain_up(w: &[i64; 76], s: &mut [i64; KEYS]) {
    let mut n = 49;
    while n < KEYS {
        s[n] = s[n - 12] + steady(w, n - 12);
        n += 1;
    }
}
fn chain_down(w: &[i64; 76], s: &mut [i64; KEYS]) {
    let mut n = 36;
    while n > 0 {
        n -= 1;
        s[n] = s[n + 12] - steady(w, n);
    }
}
fn middle(s: &mut [i64; KEYS], low: i64) {
    let mut n = 36;
    while n < 48 {
        s[n] = low * (48 - n as i64) / 12;
        n += 1;
    }
}
fn fundamentals(b: &[u64; KEYS], s: &[i64; KEYS]) -> [i64; KEYS] {
    let mut x = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        x[n] = s[n] - offset_of(b[n], 1);
        n += 1;
    }
    x
}
fn sensible(w: &[i64; 76]) -> bool {
    let mut n = 0;
    while n < 76 {
        if w[n] > 429_496_729_600 || w[n] < -429_496_729_600 {
            return false;
        }
        n += 1;
    }
    true
}

/// The curve whose octaves are as wide as `w` says, first partial to first partial (cents past 1200, at most 100), once steadied.
/// Lean: `from_octaves_spec`.
pub fn from_octaves(b: &[u64; KEYS], w: &[i64; 76]) -> Option<[i64; KEYS]> {
    if !valid(b) || !sensible(w) {
        return None;
    }
    let mut s = [0i64; KEYS];
    let low = -steady(w, 36);
    middle(&mut s, low);
    chain_up(w, &mut s);
    chain_down(w, &mut s);
    let x = fundamentals(b, &s);
    if in_range(&x) { Some(x) } else { None }
}
