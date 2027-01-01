//! Partials of a stiff string, the octave blend curve (the app's default until version 0.20), temperaments, and what to compare on it.

use crate::logs::{cents_between, log2_q44, shift_cents};
use crate::tables::{Q2, TEMPER};
use crate::{A4, B_ONE, CENT, KEYS};

const K2_ONE: u64 = 4_294_967_296; // 1 with 32 fractional bits

/// How far a partial sits above its harmonic: 600 log2(1 + k^2 B) cents. `k2` is k squared with 32 fractional bits, up to 4096.
/// Lean: `partial_offset_spec`.
pub fn partial_offset(b: u64, k2: u64) -> i64 {
    let v = B_ONE + ((b as u128) * (k2 as u128) / 4_294_967_296) as u64;
    (log2_q44(v) - 844_424_930_131_968) * 75 / 512
}

/// The same for a whole partial number k, 1 to 64.
pub fn offset_of(b: u64, k: u64) -> i64 {
    partial_offset(b, k * k * K2_ONE)
}

/// True when every B is at most 1. Real strings are far below that; the curves refuse anything above.
pub fn valid(b: &[u64; KEYS]) -> bool {
    let mut i = 0;
    while i < KEYS {
        if b[i] > B_ONE {
            return false;
        }
        i += 1;
    }
    true
}

/// Cents from the fundamental of key lo to the fundamental of the key 12 above, past 1200, so that partial 2q of the lower meets
/// partial q of the upper. lo is 0 to 75.
fn octave(b: &[u64; KEYS], lo: usize) -> i64 {
    partial_offset(b[lo], 4 * Q2[lo]) - partial_offset(b[lo + 12], Q2[lo])
}

/// Key n of the octave A3 (36) to A4 (48), evenly spaced between the two.
fn between(lo: i64, hi: i64, n: usize) -> i64 {
    lo + (hi - lo) * (n as i64 - 36) / 12
}

fn fill_temperament(x: &mut [i64; KEYS], lo: i64, hi: i64) {
    let mut n = 37;
    while n < A4 {
        x[n] = between(lo, hi, n);
        n += 1;
    }
}

fn fill_up(b: &[u64; KEYS], x: &mut [i64; KEYS]) {
    let mut n = 49;
    while n < KEYS {
        x[n] = x[n - 12] + octave(b, n - 12);
        n += 1;
    }
}

fn fill_down(b: &[u64; KEYS], x: &mut [i64; KEYS]) {
    let mut n = 36;
    while n > 0 {
        n -= 1;
        x[n] = x[n + 12] - octave(b, n);
    }
}

/// The octave blend: a chain of octaves out from A4, whose first partial sits exactly on the reference pitch. Gives each string's
/// fundamental in cents from equal temperament. None if a B is above 1. Lean: `blend_spec`.
pub fn blend(b: &[u64; KEYS]) -> Option<[i64; KEYS]> {
    if !valid(b) {
        return None;
    }
    let mut x = [0i64; KEYS];
    let hi = -partial_offset(b[A4], K2_ONE);
    let lo = hi - octave(b, 36);
    x[A4] = hi;
    x[36] = lo;
    fill_temperament(&mut x, lo, hi);
    fill_up(b, &mut x);
    fill_down(b, &mut x);
    Some(x)
}

/// Moves every key by its note name's offset in the chosen temperament. An unknown id leaves the curve as it is.
/// Lean: `temper_spec`.
pub fn temper(x: &[i64; KEYS], id: usize) -> [i64; KEYS] {
    let mut o = *x;
    if id < TEMPER.len() {
        let mut n = 0;
        while n < KEYS {
            o[n] = x[n] + TEMPER[id][n % 12] * CENT / 100;
            n += 1;
        }
    }
    o
}

/// Where a string's fundamental is, in cents from equal temperament, from the frequency f of its partial k (1 to 64).
/// Lean: `fundamental_cents_spec`.
pub fn fundamental_cents(f: u64, k: u64, a4: u64, n: usize, b: u64) -> i64 {
    cents_between(f, a4 * k) - (n as i64 - 48) * 100 * CENT - offset_of(b, k)
}

/// Frequency of partial k of key n when its fundamental is x cents from equal temperament. Lean: `partial_freq_spec`.
pub fn partial_freq(x: i64, k: u64, a4: u64, n: usize, b: u64) -> Option<u64> {
    shift_cents(a4 * k, (n as i64 - 48) * 100 * CENT + x + offset_of(b, k))
}

/// Width of an interval in cents from beatless, positive when wide: partial i of the lower key n against partial j of the upper
/// key m. Lean: `interval_width_spec`.
pub fn interval_width(x: &[i64; KEYS], b: &[u64; KEYS], n: usize, m: usize, i: u64, j: u64) -> i64 {
    x[m] + offset_of(b[m], j) + (m as i64 - n as i64) * 100 * CENT - x[n] - offset_of(b[n], i) - cents_between(i, j)
}

/// The key a frequency is nearest to (index, may fall outside 0 to 87). Lean: `nearest_key_spec`.
pub fn nearest_key(f: u64, a4: u64) -> i64 {
    // 100 octaves up keeps the division on positive numbers
    (cents_between(f, a4) + 50 * CENT + 120_000 * CENT) / (100 * CENT) - 1200 + 48
}
