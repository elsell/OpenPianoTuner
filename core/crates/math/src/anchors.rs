//! "Six A's" (after Reyburn, US 5,719,343): the A's are set from their own partials as heard, the keys between them along steps.

use crate::curve::{offset_of, valid};
use crate::logs::cents_between;
use crate::mix::{along, span_up, steps};
use crate::raise::{in_range, MAX_OFF};
use crate::tables::{LINE, TREBLE, TWELFTH_ROOT};
use crate::{CENT, KEYS};

const ONE: i64 = 1_099_511_627_776; // the whole of LINE, TREBLE and TWELFTH_ROOT

/// What was heard: `l[a][k]` is how far partial k of the a-th A (0 is A0, 6 is A6) sits above k times its first partial, in cents.
pub type Ladders = [[i64; 9]; 7];

/// The first partial of each A in cents from equal temperament, and the sizes the keys between are laid out with.
#[derive(Clone, Copy)]
pub struct Anchors {
    pub s: [i64; 7],
    /// 4th partial of A2; how far to A3's; and from there to A4's.
    pub a2: i64,
    pub up23: i64,
    pub up34: i64,
    /// 6th partial of A1, and how far to A2's; 8th partial of A1, and how far to A0's.
    pub a1: i64,
    pub up12: i64,
    pub a1e: i64,
    pub down10: i64,
}

fn small_row(r: &[i64; 9]) -> bool {
    let mut k = 0;
    while k < 9 {
        if r[k] > MAX_OFF || r[k] < -MAX_OFF {
            return false;
        }
        k += 1;
    }
    true
}
fn small(l: &Ladders) -> bool {
    let mut a = 0;
    while a < 7 {
        if !small_row(&l[a]) {
            return false;
        }
        a += 1;
    }
    true
}

/// The six A's below A4 and above it, by the patent's rules. Lean: `anchors_spec`.
pub fn anchors(l: &Ladders) -> Anchors {
    let t = 66 * CENT / 100; // the 4:2 octave A3 to A4 is this much wide
    // A3 and A2, and if A2 would then beat too fast against A4, both a little up
    let s3 = l[4][2] - t - l[3][4];
    let s2 = s3 + l[3][3] - CENT - l[2][6];
    let past = -(s2 + l[2][4]) - 4 * CENT;
    let over = if past > 0 { past } else { 0 };
    let s2 = s2 + over;
    let s3 = s3 + over / 3;
    let ta = l[4][2] - (s3 + l[3][4]);
    let ba = s3 + l[3][3] - (s2 + l[2][6]);
    let da = -(s2 + l[2][4]);
    let a2 = s2 + l[2][4];
    let up23 = s3 + l[3][4] - a2;
    let up34 = l[4][4] - (s3 + l[3][4]);
    // A5 and A6
    let s5 = (l[4][4] - l[5][2] + (l[4][2] + ta) + (s3 + l[3][4] + 3 * CENT / 10)) / 3;
    let s6 = (s5 + l[5][2] + ta + l[4][4]) / 2;
    // A1 on its 6th partial, A0 on its 8th
    let a1 = (s2 + l[2][3] - 3 * ba + (s2 + l[2][4] - (l[1][8] - l[1][6])) + (s3 + l[1][6] - l[1][4]) - da) / 3;
    let s1 = a1 - l[1][6];
    let up12 = s2 + l[2][6] - a1;
    let a0 = (s1 + l[1][4] - ba + (s2 + l[2][2] - da) + (s3 - da)) / 3;
    let a1e = s1 + l[1][8];
    Anchors { s: [a0 - l[0][8], s1, s2, s3, 0, s5, s6], a2, up23, up34, a1, up12, a1e, down10: a0 - a1e }
}

/// The step factor between two spans, as cents of a ratio; 0 (even steps) when either is under a twentieth of a cent.
fn growth(up: i64, down: i64) -> i64 {
    if up > CENT / 20 && down > CENT / 20 { cents_between(up as u64, down as u64) } else { 0 }
}

/// Twice the ratio of two spans in cents, held within a factor 20 either way.
fn bass_growth(up12: i64, up23: i64) -> i64 {
    let p = if up12 < 0 { -up12 } else { up12 };
    let q = if up23 < 0 { -up23 } else { up23 };
    if p == 0 && q == 0 {
        return 0;
    }
    let c = 2 * (cents_between(p as u64 + 1, q as u64 + 1));
    let m = 22_273_819_545_600; // 1200 log2(20) cents
    if c > m { m } else if c < -m { -m } else { c }
}

/// Puts partial 8 of the keys below A1 along a span, by the shares in `t`.
fn span_down(b: &[u64; KEYS], x: &mut [i64; KEYS], from: i64, span: i64, t: &[i64; 16], total: i64) {
    let mut i = 1;
    while i < 12 {
        x[12 - i] = along(from, span, t[i], total) - offset_of(b[12 - i], 8);
        i += 1;
    }
}

/// The A's themselves: each fundamental is its first partial less the first partial's own offset.
fn set_as(b: &[u64; KEYS], x: &mut [i64; KEYS], s: &[i64; 7]) {
    let mut a = 0;
    while a < 7 {
        x[12 * a] = s[a] - offset_of(b[12 * a], 1);
        a += 1;
    }
}

/// The whole curve. Lean: `six_as_spec`.
pub fn six_as(b: &[u64; KEYS], l: &Ladders) -> Option<[i64; KEYS]> {
    if !valid(b) || !small(l) {
        return None;
    }
    let k = anchors(l);
    let s5 = k.s[5];
    let s6 = k.s[6];
    let a4 = l[4][2];
    match steps(growth(k.up34, k.up23)) {
        None => None,
        Some(t) => match steps(bass_growth(k.up12, k.up23)) {
            None => None,
            Some(q) => {
                if t[12] <= 0 || q[12] <= 0 {
                    return None;
                }
                let mut x = [0i64; KEYS];
                set_as(b, &mut x, &k.s);
                span_down(b, &mut x, k.a1e, k.down10, &q, q[12]);
                span_up(b, &mut x, 12, 12, 6, k.a1, k.up12, &LINE, ONE);
                span_up(b, &mut x, 24, 12, 4, k.a2, k.up23, &t, t[12]);
                span_up(b, &mut x, 36, 12, 4, k.a2 + k.up23, k.up34, &t, t[12]);
                span_up(b, &mut x, 48, 12, 2, a4, s5 + l[5][2] - a4, &TWELFTH_ROOT, ONE);
                span_up(b, &mut x, 60, 12, 1, s5, s6 - s5, &TWELFTH_ROOT, ONE);
                span_up(b, &mut x, 72, 16, 1, s6, s5 + l[5][4] - s6, &TREBLE, ONE);
                if in_range(&x) { Some(x) } else { None }
            }
        },
    }
}
