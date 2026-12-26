//! Two finishing steps most curves share: evening out the middle, and putting the thirds and sixths in order.

use crate::curve::{offset_of, partial_freq, valid};
use crate::raise::in_range;
use crate::tables::{EVEN, WINDOWS};
use crate::KEYS;

fn fourth(b: &[u64; KEYS], x: &[i64; KEYS], n: usize) -> i64 {
    x[n] + offset_of(b[n], 4)
}

/// How far the 4th partial of key n is from a smooth line (a parabola) through its neighbours. n is 13 to 74.
fn off_line(b: &[u64; KEYS], x: &[i64; KEYS], n: usize) -> i64 {
    let mut s: i128 = 0;
    let mut i = 0;
    while i < 27 {
        s += (EVEN[i] as i128) * (fourth(b, x, n + i - 13) as i128);
        i += 1;
    }
    (s / 1_099_511_627_776) as i64 - fourth(b, x, n)
}

/// How much of it is taken away, in 42nds: all of it in the middle, fading out over the last keys. n is 22 to 62.
fn fade(n: usize) -> i64 {
    let a = 7 * (n as i64 - 21);
    let c = 6 * (63 - n as i64);
    let m = if a < c { a } else { c };
    if m < 42 { m } else { 42 }
}

fn even_out(b: &[u64; KEYS], x: &[i64; KEYS], o: &mut [i64; KEYS], mid: i64) {
    let mut n = 22;
    while n < 63 {
        o[n] = x[n] + (off_line(b, x, n) - mid) * fade(n) / 42;
        n += 1;
    }
}

/// Evens out the 4th partials from about C3 to E5, as tuners do by ear. A4 and every key outside G2 to B5 stay. Lean: `even_spec`.
pub fn even(b: &[u64; KEYS], x: &[i64; KEYS]) -> Option<[i64; KEYS]> {
    if !valid(b) || !in_range(x) {
        return None;
    }
    let mut o = *x;
    let mid = off_line(b, x, 48);
    even_out(b, x, &mut o, mid);
    Some(o)
}

/// Beats per second of an interval, counted so that faster is always larger: minor thirds are narrow, the others wide.
fn rate(b: &[u64; KEYS], x: &[i64; KEYS], a4: u64, lo: usize, hi: usize, i: u64, j: u64) -> Option<i64> {
    match partial_freq(x[hi], j, a4, hi, b[hi]) {
        None => None,
        Some(u) => match partial_freq(x[lo], i, a4, lo, b[lo]) {
            None => None,
            Some(l) => {
                if u >= 4_611_686_018_427_387_904 || l >= 4_611_686_018_427_387_904 {
                    None
                } else if hi - lo == 3 {
                    Some(l as i64 - u as i64)
                } else {
                    Some(u as i64 - l as i64)
                }
            }
        },
    }
}

/// True when row w of the table holds: its second interval beats faster than its first by more than `margin`.
fn holds(b: &[u64; KEYS], x: &[i64; KEYS], a4: u64, margin: i64, w: usize) -> bool {
    let v = WINDOWS[w];
    match rate(b, x, a4, v[0] as usize, v[1] as usize, v[2], v[3]) {
        None => false,
        Some(l) => match rate(b, x, a4, v[4] as usize, v[5] as usize, v[6], v[7]) {
            None => false,
            Some(m) => (m as i128) > (l as i128) + (margin as i128),
        },
    }
}

/// True when every pair of thirds and sixths from F3 to A4 beats in the right order. Lean: `ordered_spec`.
pub fn ordered(b: &[u64; KEYS], x: &[i64; KEYS], a4: u64, margin: i64) -> bool {
    let mut w = 0;
    while w < WINDOWS.len() {
        if !holds(b, x, a4, margin, w) {
            return false;
        }
        w += 1;
    }
    true
}

/// The most the ordering may move a key: 3 cents.
const NUDGE: i64 = 12_884_901_888;

fn nudged(x: &[i64; KEYS], d: &[i64; KEYS]) -> Option<[i64; KEYS]> {
    let mut o = *x;
    let mut n = 32;
    while n < 48 {
        if d[n] > NUDGE || d[n] < -NUDGE {
            return None;
        }
        o[n] = x[n] + d[n];
        n += 1;
    }
    Some(o)
}

/// Puts the thirds and sixths between F3 and A4 in order. If they already are (by 0.05 beats a second), or the proposed moves `d`
/// don't manage it (by 0.1) with at most 3 cents on F3 to G♯4 alone, the curve stays as it was. Lean: `settle_spec`.
pub fn settle(b: &[u64; KEYS], x: &[i64; KEYS], a4: u64, d: &[i64; KEYS]) -> Option<[i64; KEYS]> {
    if !valid(b) || !in_range(x) || a4 == 0 || a4 >= 4_398_046_511_104 {
        return None;
    }
    if ordered(b, x, a4, 214_748_365) {
        return Some(*x);
    }
    match nudged(x, d) {
        None => Some(*x),
        Some(o) => if ordered(b, &o, a4, 429_496_730) { Some(o) } else { Some(*x) },
    }
}
