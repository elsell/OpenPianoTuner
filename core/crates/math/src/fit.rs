//! The curves that are a best fit: "Interval-weighted", "Pure twelfths", "Two intervals" and "Reblitz's octaves". Each has a list of
//! intervals it wants beatless, with weights, and all but the first also want neighbouring keys to change smoothly. An ordinary solver outside this library
//! proposes the curve; `best_fit` accepts it only if it really is the best one. Lean: `best_fit_spec`, `best_fit_best`.

use crate::book::{section, BOOK_INTERVALS, BOOK_WEIGHTS};
use crate::curve::{interval_width, offset_of};
use crate::tables::{INTERVALS, WIDTHS};
use crate::{A4, KEYS};

/// Which curve.
pub const WEIGHTED: usize = 0;
pub const TWELFTHS: usize = 1;
pub const TWO: usize = 2;
pub const BOOK: usize = 3;

/// The largest slope `best_fit` accepts: weights are in three-millionths, so this is under two ten-millionths of a cent.
const FLAT: i128 = 2_147_483_648;

/// x, but at least 0 and at most hi.
fn hold(x: i64, hi: i64) -> i64 {
    if x < 0 { 0 } else if x > hi { hi } else { x }
}

/// Interval r of the curve's list: semitones, partial of the lower key, partial of the upper.
pub fn interval(kind: usize, r: usize) -> [u64; 3] {
    if kind == BOOK { BOOK_INTERVALS[r] } else { INTERVALS[r] }
}

/// How much interval r above key n counts, in three-millionths; 0 where the curve does not use it.
pub fn weight(kind: usize, n: usize, r: usize) -> i64 {
    if n + interval(kind, r)[0] as usize >= KEYS {
        0
    } else if kind == WEIGHTED {
        WIDTHS[n][r]
    } else if kind == BOOK {
        BOOK_WEIGHTS[section(n)][r]
    } else if kind == TWELFTHS {
        // twelfths from C3 up; 6:3 octaves take over towards A1
        let u = hold(n as i64 - 12, 15);
        if r == 5 { 150_000 + 190_000 * u } else if r == 2 { 200_000 * (15 - u) } else { 0 }
    } else if r == 2 && n < 24 {
        // 6:3 octaves at the bottom, double octaves at the top
        187_500 * hold(27 - n as i64, 16)
    } else if r == 6 && n >= 36 {
        187_500 * hold(n as i64 - 32, 16)
    } else {
        0
    }
}

/// Whether interval r should be as wide as in equal temperament, and not beatless.
fn tempered(kind: usize, r: usize) -> bool {
    r >= 7 && kind != BOOK
}

/// How far interval r above key n is from what the curve wants: beatless, or as wide as equal temperament's.
fn miss(kind: usize, b: &[u64; KEYS], x: &[i64; KEYS], n: usize, r: usize) -> i64 {
    let v = interval(kind, r);
    let m = n + v[0] as usize;
    if tempered(kind, r) {
        x[m] + offset_of(b[m], v[2]) - x[n] - offset_of(b[n], v[1])
    } else {
        interval_width(x, b, n, m, v[1], v[2])
    }
}

/// The same times its weight; 0 where the interval is not used.
fn pull(kind: usize, b: &[u64; KEYS], x: &[i64; KEYS], n: usize, r: usize) -> i128 {
    let w = weight(kind, n, r);
    if w == 0 { 0 } else { (w as i128) * (miss(kind, b, x, n, r) as i128) }
}

/// What interval r does to key n: the one that ends on it pulls it one way, the one that starts on it the other.
fn both(kind: usize, b: &[u64; KEYS], x: &[i64; KEYS], n: usize, r: usize) -> i128 {
    let j = interval(kind, r)[0] as usize;
    let below = if n >= j { pull(kind, b, x, n - j, r) } else { 0 };
    below - pull(kind, b, x, n, r)
}

/// The pull of every interval that ends on key n.
fn pulls(kind: usize, b: &[u64; KEYS], x: &[i64; KEYS], n: usize) -> i128 {
    let mut s: i128 = 0;
    let mut r = 0;
    while r < 9 {
        s += both(kind, b, x, n, r);
        r += 1;
    }
    s
}

/// How much smoothness counts at keys i to i + 3. It is let go across the break, where the strings really do jump.
fn smoothness(kind: usize, i: usize, mb: usize) -> i64 {
    if kind == WEIGHTED {
        0
    } else if i + 1 <= mb && i + 4 >= mb {
        if kind == TWELFTHS || kind == BOOK { 300 } else { 30_000 }
    } else if kind == TWO {
        15_000_000
    } else if i + 1 < mb {
        300_000
    } else {
        1_500_000
    }
}

fn first(b: &[u64; KEYS], x: &[i64; KEYS], n: usize) -> i64 {
    x[n] + offset_of(b[n], 1)
}

/// The third difference of the first partials of keys i to i + 3 (0 when they lie on a smooth line), times its weight.
fn bend(kind: usize, b: &[u64; KEYS], x: &[i64; KEYS], mb: usize, i: usize) -> i128 {
    if kind == WEIGHTED || i + 3 >= KEYS {
        0
    } else {
        let d = first(b, x, i + 3) - 3 * first(b, x, i + 2) + 3 * first(b, x, i + 1) - first(b, x, i);
        (smoothness(kind, i, mb) as i128) * (d as i128)
    }
}

/// Which way, and how strongly, the whole list of wishes pulls key n. 0 everywhere but at A4 means that no change helps.
pub fn slope(kind: usize, b: &[u64; KEYS], mb: usize, x: &[i64; KEYS], n: usize) -> i128 {
    let mut s = pulls(kind, b, x, n) - bend(kind, b, x, mb, n);
    if n >= 1 {
        s += 3 * bend(kind, b, x, mb, n - 1);
    }
    if n >= 2 {
        s -= 3 * bend(kind, b, x, mb, n - 2);
    }
    if n >= 3 {
        s += bend(kind, b, x, mb, n - 3);
    }
    s
}

/// True when x puts A4 on pitch and nothing pulls on any other key.
pub fn best_fit(kind: usize, b: &[u64; KEYS], mb: usize, x: &[i64; KEYS]) -> bool {
    if kind > BOOK || mb > KEYS || !crate::curve::valid(b) || !crate::raise::in_range(x) {
        return false;
    }
    if first(b, x, A4) != 0 {
        return false;
    }
    let mut n = 0;
    while n < KEYS {
        if n != A4 {
            let s = slope(kind, b, mb, x, n);
            if s > FLAT || s < -FLAT {
                return false;
            }
        }
        n += 1;
    }
    true
}
