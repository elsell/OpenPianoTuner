//! "Least roughness" (Giordano 2015): how wide each octave sounds smoothest, by Plomp and Levelt's curve as Sethares wrote it. That
//! the curve describes hearing is a matter of listening tests. That this finds the smoothest width it tries, by that curve, is proven.

use crate::curve::offset_of;
use crate::logs::{shift_cents, times};
use crate::{CENT, KEYS};

/// How loud each key's partials 1 to 16 were heard, 2^31 for the loudest.
pub type Loudness = [[u64; 16]; KEYS];

/// Widths are tried every quarter of a cent.
const STEP: i64 = 1_073_741_824;
/// 1 with 62 fractional bits.
const ONE: u64 = 4_611_686_018_427_387_904;

/// The product of two numbers up to 1, each with 62 fractional bits.
fn share(a: u64, b: u64) -> u64 {
    ((a as u128) * (b as u128) / 4_611_686_018_427_387_904) as u64
}

/// e^(-y) with 62 fractional bits, for y with 32 fractional bits; 0 from y = 40. Lean: `decay_spec`.
fn decay(y: u64) -> u64 {
    if y >= 171_798_691_840 {
        return 0;
    }
    // e^(-u) for u = y / 1024 by its series, then squared ten times
    let u = y * 1_048_576;
    let a = ONE - u / 4;
    let b = ONE - share(u, a) / 3;
    let c = ONE - share(u, b) / 2;
    let mut r = ONE - share(u, c);
    let mut i = 0;
    while i < 10 {
        r = share(r, r);
        i += 1;
    }
    r
}

/// e^(-i/16) with 32 fractional bits, for i below 640, worked out once so that `fade` is quick.
type Fades = [u64; 640];

fn fades() -> Fades {
    let mut o = [0u64; 640];
    let mut i = 0;
    while i < 640 {
        o[i] = decay(i as u64 * 268_435_456) / 1_073_741_824;
        i += 1;
    }
    o
}

/// e^(-y) with 32 fractional bits, for y below 40 with 32 fractional bits. Lean: `fade_spec`.
fn fade(e: &Fades, y: u64) -> u64 {
    if y == 0 {
        return 4_294_967_296;
    }
    let r = y % 268_435_456;
    // e^(-r) by its series, for r below 1/16
    let a = 4_294_967_296 - r / 5;
    let b = 4_294_967_296 - times(r, a) / 17_179_869_184;
    let c = 4_294_967_296 - times(r, b) / 12_884_901_888;
    let d = 4_294_967_296 - times(r, c) / 8_589_934_592;
    let f = 4_294_967_296 - times(r, d) / 4_294_967_296;
    times(e[(y / 268_435_456) as usize], f) / 4_294_967_296
}

/// a / b with 33 fractional bits, by long division, 11 digits at a time. a is under 6 b, and b under 2^53.
fn quotient(a: u64, b: u64) -> u64 {
    let mut q = a / b;
    let mut r = a % b;
    let mut i = 0;
    while i < 3 {
        q = q * 2048 + r * 2048 / b;
        r = r * 2048 % b;
        i += 1;
    }
    q
}

/// Roughness of two partials of frequencies f and g (32 fractional bits) and loudness v and w, with 48 fractional bits. 0 when either
/// is 0, or when they are six critical bandwidths apart or more, where less than a billionth is left. Lean: `pair_spec`.
fn pair(e: &Fades, f: u64, v: u64, g: u64, w: u64) -> u64 {
    if f == 0 || g == 0 {
        return 0;
    }
    let low = if f < g { f } else { g };
    let apart = if f < g { g - f } else { f - g };
    // s = 0.24 / (0.021 low + 19), and z = s times how far they are apart
    let over = 240 * apart;
    let under = 21 * low + 81_604_378_624_000;
    if over >= 6 * under {
        return 0;
    }
    let z = quotient(over, under);
    let p = fade(e, z * 7 / 4);
    let q = fade(e, z * 23 / 8);
    let r = if p > q { p - q } else { 0 };
    times(times(v, w) / 2_147_483_648, r) / 32_768
}

/// Partials 1 to `count` of key n in hertz (32 fractional bits) when its first partial is in equal temperament. They end, and the
/// rest are 0, at the first above 12,000 hertz. Lean: `tone_spec`.
fn tone(b: u64, a4: u64, n: usize, count: usize) -> [u64; 16] {
    let mut t = [0u64; 16];
    let at = (n as i64 - 48) * 100 * CENT - offset_of(b, 1);
    let mut i = 0;
    while i < count {
        let k = i as u64 + 1;
        match shift_cents(a4 * k, at + offset_of(b, k)) {
            None => return t,
            Some(f) => {
                if f > 51_539_607_552_000 {
                    return t;
                }
                t[i] = f;
            }
        }
        i += 1;
    }
    t
}

/// The partials moved up by a ratio with 40 fractional bits.
fn moved(t: &[u64; 16], ratio: u64) -> [u64; 16] {
    let mut o = [0u64; 16];
    let mut i = 0;
    while i < 16 {
        o[i] = ((t[i] as u128) * (ratio as u128) / 1_099_511_627_776) as u64;
        i += 1;
    }
    o
}

/// Roughness of one partial against a whole tone.
fn against(e: &Fades, f: u64, v: u64, g: &[u64; 16], w: &[u64; 16]) -> u64 {
    let mut s: u64 = 0;
    let mut j = 0;
    while j < 16 {
        s += pair(e, f, v, g[j], w[j]);
        j += 1;
    }
    s
}

/// Roughness of two tones, the upper one moved up by `ratio`. Lean: `roughness_spec`.
fn roughness(e: &Fades, f: &[u64; 16], v: &[u64; 16], g: &[u64; 16], w: &[u64; 16], ratio: u64) -> u64 {
    let g = moved(g, ratio);
    let mut s: u64 = 0;
    let mut i = 0;
    while i < 16 {
        s += against(e, f[i], v[i], &g, w);
        i += 1;
    }
    s
}

/// The width of try i, in cents past 1200: from 4.25 below, a quarter of a cent at a time.
fn width_of(i: usize) -> i64 {
    (i as i64 - 17) * STEP
}

/// The ratio of every width, with 40 fractional bits.
fn ratios() -> [u64; 259] {
    let mut o = [0u64; 259];
    let mut i = 0;
    while i < 259 {
        match shift_cents(1_099_511_627_776, width_of(i)) {
            None => return o,
            Some(r) => o[i] = r,
        }
        i += 1;
    }
    o
}

/// The last try for a key: up to its 8th partial's stretch times 1.2 and 6 cents more, but not past 60 cents.
fn last_try(b: u64) -> usize {
    let c = (offset_of(b, 8) - offset_of(b, 1)) * 6 / 5 + 6 * CENT;
    let c = if c < 0 { 0 } else if c > 60 * CENT { 60 * CENT } else { c };
    ((c + 4 * CENT) / STEP) as usize + 1
}

/// The try between the first and the last, both included, that is least rough; the first of them where several are.
/// Lean: `smoothest_spec`.
fn smoothest(e: &Fades, f: &[u64; 16], v: &[u64; 16], g: &[u64; 16], w: &[u64; 16], r: &[u64; 259], last: usize) -> usize {
    let mut best = 1;
    let mut least = roughness(e, f, v, g, w, r[1]);
    let mut i = 2;
    while i <= last {
        let s = roughness(e, f, v, g, w, r[i]);
        if s < least {
            best = i;
            least = s;
        }
        i += 1;
    }
    best
}

/// Where between its neighbours the bottom of a parabola through the best try lies: at most a quarter of a cent away.
fn nudge(p: u64, least: u64, q: u64) -> i64 {
    let bend = p as i128 - 2 * least as i128 + q as i128;
    if bend <= 0 {
        return 0;
    }
    let x = (STEP / 2) as i128 * (p as i128 - q as i128) / bend;
    if x > STEP as i128 { STEP } else if x < -(STEP as i128) { -STEP } else { x as i64 }
}

/// How many partials of a lower key count. The upper key brings half as many.
fn partials(n: usize) -> usize {
    if n < 25 { 16 } else if n < 37 { 10 } else if n < 49 { 8 } else { 6 }
}

/// The smoothest width of the octave above key n, first partial to first partial, in cents past 1200.
fn width(e: &Fades, b: &[u64; KEYS], a4: u64, loud: &Loudness, r: &[u64; 259], n: usize) -> i64 {
    let count = partials(n);
    let f = tone(b[n], a4, n, count);
    let g = tone(b[n + 12], a4, n + 12, count / 2);
    let v = &loud[n];
    let w = &loud[n + 12];
    let best = smoothest(e, &f, v, &g, w, r, last_try(b[n]));
    let p = roughness(e, &f, v, &g, w, r[best - 1]);
    let least = roughness(e, &f, v, &g, w, r[best]);
    let q = roughness(e, &f, v, &g, w, r[best + 1]);
    width_of(best) + nudge(p, least, q)
}

fn sane_row(v: &[u64; 16]) -> bool {
    let mut k = 0;
    while k < 16 {
        if v[k] > 2_147_483_648 {
            return false;
        }
        k += 1;
    }
    true
}

fn sane(loud: &Loudness) -> bool {
    let mut n = 0;
    while n < KEYS {
        if !sane_row(&loud[n]) {
            return false;
        }
        n += 1;
    }
    true
}

/// The width of every octave, for `octaves::from_octaves`. `a4` in hertz with 32 fractional bits, under 1,024. None for strings that
/// aren't sane. Lean: `widths_spec`.
pub fn widths(b: &[u64; KEYS], a4: u64, loud: &Loudness) -> Option<[i64; 76]> {
    if !crate::curve::valid(b) || !sane(loud) || a4 == 0 || a4 >= 4_398_046_511_104 {
        return None;
    }
    let e = fades();
    let r = ratios();
    let mut o = [0i64; 76];
    let mut n = 0;
    while n < 76 {
        o[n] = width(&e, b, a4, loud, &r, n);
        n += 1;
    }
    Some(o)
}
