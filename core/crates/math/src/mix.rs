//! "Register mix" (after Carpenter's Verituner patent, with Koval's weights): a temperament octave whose 4th partials widen by a
//! steady factor, then each key outward from a weighted mix of intervals to keys already set, then six rounds of calming the widths.

use crate::curve::{interval_width, offset_of, valid};
use crate::logs::{cents_between, shift_cents};
use crate::raise::{in_range, MAX_OFF};
use crate::tables::{MIX, MIXED};
use crate::{CENT, KEYS};

/// Shares of a span cut into twelve steps, each step the same factor times the one before; the twelfth is `c` cents (as a ratio)
/// times what the first would be. sums[i] / sums[12] of the span lies below step i. Lean: `steps_spec`.
pub fn steps(c: i64) -> Option<[i64; 16]> {
    if c > 51_000_000_000_000 || c < -51_000_000_000_000 {
        return None;
    }
    let mut t = [0i64; 16];
    let mut s: i64 = 0;
    let mut i = 0;
    while i < 12 {
        t[i] = s;
        match shift_cents(70_368_744_177_664, c * i as i64 / 12) {
            None => return None,
            Some(g) => {
                if g > 288_230_376_151_711_744 {
                    return None;
                }
                s += g as i64;
            }
        }
        i += 1;
    }
    t[12] = s;
    Some(t)
}

/// The point t / total of the way along a span.
pub fn along(from: i64, span: i64, t: i64, total: i64) -> i64 {
    from + ((span as i128) * (t as i128) / (total as i128)) as i64
}

/// Puts partial k of keys `key` + 1 to `key` + count - 1 along a span, by the shares in `t`.
pub fn span_up(b: &[u64; KEYS], x: &mut [i64; KEYS], key: usize, count: usize, k: u64, from: i64, span: i64, t: &[i64; 16], total: i64) {
    let mut i = 1;
    while i < count {
        x[key + i] = along(from, span, t[i], total) - offset_of(b[key + i], k);
        i += 1;
    }
}

/// Where key n goes for interval k of the mix to be beatless against the key that is already set.
fn wish(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, k: usize, up: bool) -> i64 {
    let v = MIXED[k];
    let j = v[0] as usize;
    if up {
        x[n - j] + offset_of(b[n - j], v[1]) + cents_between(v[1], v[2]) - j as i64 * 100 * CENT - offset_of(b[n], v[2])
    } else {
        x[n + j] + offset_of(b[n + j], v[2]) + j as i64 * 100 * CENT - cents_between(v[1], v[2]) - offset_of(b[n], v[1])
    }
}

/// Whether the other key of an interval of j semitones at key n is among those set: lo and up, or up to hi.
fn there(n: usize, j: usize, up: bool, lo: usize, hi: usize) -> bool {
    if up { n >= lo + j } else { n + j <= hi }
}

/// The weight of interval k at key n, or 0 if its other key is not among those set (lo and up, or up to hi).
fn weight(n: usize, k: usize, up: bool, lo: usize, hi: usize) -> i64 {
    let j = MIXED[k][0] as usize;
    if there(n, j, up, lo, hi) { MIX[n][k] } else { 0 }
}

fn weighted(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, k: usize, up: bool, q: i64) -> i128 {
    if q == 0 { 0 } else { (q as i128) * (wish(b, x, n, k, up) as i128) }
}

/// Key n from the weighted mix of its intervals to the keys lo to hi. None if there is no such interval.
fn place(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, up: bool, lo: usize, hi: usize) -> Option<i64> {
    let mut s: i128 = 0;
    let mut w: i64 = 0;
    let mut k = 0;
    while k < 8 {
        let q = weight(n, k, up, lo, hi);
        s += weighted(b, x, n, k, up, q);
        w += q;
        k += 1;
    }
    if w == 0 {
        return None;
    }
    let v = (s / w as i128) as i64;
    if v > MAX_OFF || v < -MAX_OFF { None } else { Some(v) }
}

fn next_down(b: &[u64; KEYS], x: &mut [i64; KEYS], i: usize) -> bool {
    if i > 36 {
        return true;
    }
    match place(b, x, 36 - i, false, 0, 47 + i) {
        None => false,
        Some(v) => {
            x[36 - i] = v;
            true
        }
    }
}

fn next_up(b: &[u64; KEYS], x: &mut [i64; KEYS], i: usize) -> bool {
    let lo = if i <= 36 { 36 - i } else { 0 };
    match place(b, x, 48 + i, true, lo, 0) {
        None => false,
        Some(v) => {
            x[48 + i] = v;
            true
        }
    }
}

/// Every key outward from A3 to A4, one down and one up in turn.
fn outward(b: &[u64; KEYS], x: &mut [i64; KEYS]) -> bool {
    let mut i = 1;
    while i < 40 {
        if !next_down(b, x, i) || !next_up(b, x, i) {
            return false;
        }
        i += 1;
    }
    true
}

/// 20 times how far the width of interval k above key n is from its neighbours' (0.15, 0.35, 0.35, 0.15). n is 2 or more.
fn jag(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, k: usize) -> i64 {
    let v = MIXED[k];
    let j = v[0] as usize;
    3 * interval_width(x, b, n - 2, n - 2 + j, v[1], v[2]) + 7 * interval_width(x, b, n - 1, n - 1 + j, v[1], v[2])
        + 7 * interval_width(x, b, n + 1, n + 1 + j, v[1], v[2]) + 3 * interval_width(x, b, n + 2, n + 2 + j, v[1], v[2])
        - 20 * interval_width(x, b, n, n + j, v[1], v[2])
}

/// Whether an interval of j semitones ending (up) or starting on key n has two neighbours each side.
fn inside(n: usize, j: usize, up: bool) -> bool {
    if up { n >= j + 2 && n + 2 < KEYS } else { n >= 2 && n + j + 2 < KEYS }
}

/// The weight of interval k ending (up) or starting (not up) on key n, or 0 if it has no two neighbours each side.
fn calm_weight(n: usize, k: usize, up: bool) -> i64 {
    let j = MIXED[k][0] as usize;
    if inside(n, j, up) { MIX[n][k] } else { 0 }
}

fn strain(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, k: usize, up: bool, q: i64) -> i128 {
    if q == 0 {
        0
    } else {
        let lo = if up { n - MIXED[k][0] as usize } else { n };
        (q as i128) * (jag(b, x, lo, k) as i128)
    }
}

/// How far to move key n so that its intervals sit better between their neighbours, for round `it`.
fn calming(b: &[u64; KEYS], x: &[i64; KEYS], n: usize, it: i64) -> i64 {
    let mut s: i128 = 0;
    let mut w: i64 = 0;
    let mut k = 0;
    while k < 8 {
        let q = calm_weight(n, k, true);
        let r = calm_weight(n, k, false);
        s = s + strain(b, x, n, k, true, q) - strain(b, x, n, k, false, r);
        w = w + q + r;
        k += 1;
    }
    let t = if w > 3600 { w } else { 3600 };
    (s / (20 * t * it) as i128) as i64
}

/// One round: every key but A4 moves, all worked out from the same curve.
fn calm(b: &[u64; KEYS], x: &[i64; KEYS], it: i64) -> [i64; KEYS] {
    let mut o = *x;
    let mut n = 0;
    while n < KEYS {
        if n != 48 {
            o[n] = x[n] + calming(b, x, n, it);
        }
        n += 1;
    }
    o
}

fn rounds(b: &[u64; KEYS], x: &[i64; KEYS]) -> Option<[i64; KEYS]> {
    let mut o = *x;
    let mut it: i64 = 1;
    while it <= 6 {
        o = calm(b, &o, it);
        if !in_range(&o) {
            return None;
        }
        it += 1;
    }
    Some(o)
}

/// The keys as the mix alone puts them, before the calming. Lean: `mixed_spec`.
pub fn mixed(b: &[u64; KEYS]) -> Option<[i64; KEYS]> {
    if !valid(b) {
        return None;
    }
    let mut x = [0i64; KEYS];
    x[48] = -offset_of(b[48], 1);
    // the 4th partials of A3 to A4: from a 4:2 octave 0.67 cents wide, in twelve steps that grow as stiffness does
    let from = x[48] + offset_of(b[48], 2) - 2_877_628_088;
    let span = x[48] + offset_of(b[48], 4) - from;
    let p = offset_of(b[48], 4) - offset_of(b[48], 1);
    let q = offset_of(b[36], 4) - offset_of(b[36], 1);
    let c = if q > 0 && p > q { cents_between(p as u64, q as u64) } else { 0 };
    match steps(c) {
        None => None,
        Some(t) => {
            if t[12] <= 0 {
                return None;
            }
            x[36] = from - offset_of(b[36], 4);
            span_up(b, &mut x, 36, 12, 4, from, span, &t, t[12]);
            if !in_range(&x) || !outward(b, &mut x) {
                return None;
            }
            Some(x)
        }
    }
}

/// The curve, before `even`. Lean: `register_mix_spec`.
pub fn register_mix(b: &[u64; KEYS]) -> Option<[i64; KEYS]> {
    match mixed(b) {
        None => None,
        Some(x) => rounds(b, &x),
    }
}
