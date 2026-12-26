//! Pitch raise: how far past the target to pull each string. Whatever the rule, the result never passes the cap.

use crate::tables::REYBURN_PCT;
use crate::KEYS;

/// Largest offset from target a reading may have: 1200 cents.
pub const MAX_OFF: i64 = 5_153_960_755_200;

/// Fills keys that were not measured: a straight line between the measured neighbours, the nearest one at the ends.
/// None if nothing was measured or a reading is more than an octave out. Lean: `fill_spec`.
pub fn fill(d: &[i64; KEYS], have: &[bool; KEYS]) -> Option<[i64; KEYS]> {
    if next(have, 0) == KEYS || !in_range(d) {
        return None;
    }
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        o[n] = filled(d, have, n);
        n += 1;
    }
    Some(o)
}

/// Key n itself if measured, else from its measured neighbours. At least one key is measured.
fn filled(d: &[i64; KEYS], have: &[bool; KEYS], n: usize) -> i64 {
    let hi = next(have, n);
    let lo = last(have, n);
    if hi == n {
        d[n]
    } else if lo == KEYS {
        d[hi]
    } else if hi == KEYS {
        d[lo]
    } else {
        d[lo] + (d[hi] - d[lo]) * ((n - lo) as i64) / ((hi - lo) as i64)
    }
}

/// The first measured key at n or after, or KEYS.
fn next(have: &[bool; KEYS], n: usize) -> usize {
    let mut i = n;
    while i < KEYS {
        if have[i] {
            return i;
        }
        i += 1;
    }
    KEYS
}

/// The last measured key before n, or KEYS.
fn last(have: &[bool; KEYS], n: usize) -> usize {
    let mut i = n;
    while i > 0 {
        i -= 1;
        if have[i] {
            return i;
        }
    }
    KEYS
}

/// Share of the mean, in percent times 204, for the TuneLab rule. n is 1 to 88, mb the lowest plain string.
fn tunelab_share(n: i64, mb: i64) -> i64 {
    if n < mb {
        12 * 204
    } else if n <= 59 {
        29 * 204
    } else if n <= 71 {
        29 * 204 + 136 * (n - 59)
    } else {
        37 * 204 - 276 * (n - 71)
    }
}

fn reyburn_share(n: usize, mb: usize) -> i64 {
    let p = REYBURN_PCT[n];
    if n + 1 < mb {
        if p < 12 { p } else { 12 }
    } else if n + 1 < 27 {
        35
    } else {
        p
    }
}

/// Sum and number of the (up to) six keys below n.
fn six_below(d: &[i64; KEYS], n: usize) -> (i64, i64) {
    let mut s: i64 = 0;
    let mut k: usize = 0;
    while k < 6 && k < n {
        s += d[n - 1 - k];
        k += 1;
    }
    (s, k as i64)
}

/// Fading sum of key n and the six below it: 7, 6, 5, 4, 3, 2, 1.
fn fading(d: &[i64; KEYS], n: usize) -> (i64, i64) {
    let mut s: i64 = 0;
    let mut w: i64 = 0;
    let mut k: usize = 0;
    while k < 7 && k <= n {
        let q = 7 - k as i64;
        s += q * d[n - k];
        w += q;
        k += 1;
    }
    (s, w)
}

/// Which rule: 1 Reyburn (six keys below), 2 TuneLab (last seven readings), 3 Verituner (own flatness), 4 Accu-Tuner (every eighth
/// key). `at` is the key the Accu-Tuner rule last read.
fn one(rule: u8, d: &[i64; KEYS], n: usize, mb: usize, at: usize) -> i64 {
    if rule == 1 {
        let (s, k) = six_below(d, n);
        if k == 0 { 0 } else { -(reyburn_share(n, mb) * s / (100 * k)) }
    } else if rule == 2 {
        let (s, w) = fading(d, n);
        -(tunelab_share(n as i64 + 1, mb as i64) * s / (20_400 * w))
    } else if rule == 3 {
        let p = if n + 1 < mb { 10 } else if n < 56 { 30 } else { 36 };
        -(p * d[n] / 100)
    } else if rule == 4 {
        let p = if n + 1 >= mb && n + 1 < mb + 6 { 33 } else { 25 };
        -(p * d[at] / 100)
    } else {
        0
    }
}

/// Holds v between -c and c.
fn cap(v: i64, c: i64) -> i64 {
    if v > c {
        c
    } else if v < -c {
        -c
    } else {
        v
    }
}

/// The key the Accu-Tuner rule reads at key n: a new one at the first plain string, six keys above it, and after eight keys.
fn reads(n: usize, mb: usize, at: usize) -> usize {
    if n + 1 == mb || n + 1 == mb + 6 || n - at >= 8 { n } else { at }
}

/// The cap that holds for key n.
fn limit(n: usize, mb: usize, cap_wound: i64, cap_plain: i64) -> i64 {
    if n + 1 < mb { cap_wound } else { cap_plain }
}

/// Cents to add to each target. `d`: how far each key was from its target before tuning (negative when flat), from `fill`.
/// `mb`: the lowest plain string, 1 to 88 as counted on the piano. `cap_wound`, `cap_plain`: the most any string is pulled past its
/// target. Lean: `raise_spec` (never past the cap, never the wrong way, nothing on a piano at pitch).
pub fn raise(rule: u8, d: &[i64; KEYS], mb: usize, cap_wound: i64, cap_plain: i64) -> Option<[i64; KEYS]> {
    if mb == 0 || mb > KEYS || cap_wound < 0 || cap_plain < 0 || cap_wound > MAX_OFF || cap_plain > MAX_OFF {
        return None;
    }
    if !in_range(d) {
        return None;
    }
    let mut o = [0i64; KEYS];
    let mut at = 0;
    let mut n = 0;
    while n < KEYS {
        at = reads(n, mb, at);
        o[n] = cap(one(rule, d, n, mb, at), limit(n, mb, cap_wound, cap_plain));
        n += 1;
    }
    Some(o)
}

pub fn in_range(d: &[i64; KEYS]) -> bool {
    let mut i = 0;
    while i < KEYS {
        if d[i] > MAX_OFF || d[i] < -MAX_OFF {
            return false;
        }
        i += 1;
    }
    true
}

/// Caps offsets worked out elsewhere. Lean: `cap_all_spec`.
pub fn cap_all(v: &[i64; KEYS], mb: usize, cap_wound: i64, cap_plain: i64) -> Option<[i64; KEYS]> {
    if cap_wound < 0 || cap_plain < 0 || cap_wound > MAX_OFF || cap_plain > MAX_OFF {
        return None;
    }
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        o[n] = cap(v[n], limit(n, mb, cap_wound, cap_plain));
        n += 1;
    }
    Some(o)
}

/// How the bridge gives at key n when key k is raised: 0 for a key that is done, unless it is n itself.
fn give(r: &[u64; KEYS], done: &[bool; KEYS], n: usize, k: usize) -> u64 {
    if k != n && done[k] { 0 } else { r[k] }
}

/// How much key n drops as the keys still to be tuned are raised: `r[k]` is its drop when key k goes up by 1, with 40 fractional bits.
/// None if the drops add up to more than the raise itself, which no bridge can do.
fn drop(r: &[u64; KEYS], d: &[i64; KEYS], done: &[bool; KEYS], n: usize) -> Option<i64> {
    let mut s: i128 = 0;
    let mut w: u64 = 0;
    let mut k = 0;
    while k < KEYS {
        let q = give(r, done, n, k);
        if q > 1_099_511_627_776 {
            return None;
        }
        w += q;
        s += (q as i128) * (d[k] as i128);
        k += 1;
    }
    if w > 1_099_511_627_776 { None } else { Some((s / 1_099_511_627_776) as i64) }
}

/// The bridge model's pitch raise (after Hinrichsen & Wick). `r[n][k]` says how the bridge gives; it comes from the piano's geometry
/// and is not proven. Keys in `done` are tuned already and no longer count. Lean: `bridge_spec`.
pub fn bridge(r: &[[u64; KEYS]; KEYS], d: &[i64; KEYS], done: &[bool; KEYS], mb: usize, cap_wound: i64, cap_plain: i64) -> Option<[i64; KEYS]> {
    if cap_wound < 0 || cap_plain < 0 || cap_wound > MAX_OFF || cap_plain > MAX_OFF || !in_range(d) {
        return None;
    }
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        match drop(&r[n], d, done, n) {
            None => return None,
            Some(v) => o[n] = cap(-v, limit(n, mb, cap_wound, cap_plain)),
        }
        n += 1;
    }
    Some(o)
}
