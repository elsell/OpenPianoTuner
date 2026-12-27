//! Logarithms and powers, digit by digit. Every tuning number goes through these.

const TOP: u64 = 9_223_372_036_854_775_808; // 2^63

/// Doubles x until its top bit is set: x * 2^(63 - e) = m.
fn normalise(x: u64) -> (u64, u32) {
    let mut m = x;
    let mut e: u32 = 63;
    while m < TOP {
        m *= 2;
        e -= 1;
    }
    (m, e)
}

/// The first 44 binary digits of log2(m / 2^63), for m with its top bit set: square, and each time it passes 2, note a 1 and halve.
fn log_digits(m0: u64) -> u64 {
    let mut m = m0;
    let mut r: u64 = 0;
    let mut i: u32 = 0;
    while i < 44 {
        let p = (m as u128) * (m as u128);
        if p >= 170_141_183_460_469_231_731_687_303_715_884_105_728 {
            m = (p / 18_446_744_073_709_551_616) as u64;
            r = 2 * r + 1;
        } else {
            m = (p / 9_223_372_036_854_775_808) as u64;
            r *= 2;
        }
        i += 1;
    }
    r
}

/// log2(x) with 44 fractional bits, rounded down. x = 0 gives 0. Lean: `log2_q44_spec`.
pub fn log2_q44(x: u64) -> i64 {
    if x == 0 {
        return 0;
    }
    let (m, e) = normalise(x);
    (e as i64) * 17_592_186_044_416 + (log_digits(m) as i64)
}

/// 1200 log2(a / b) in cents, within half a billionth of a cent. Lean: `cents_between_spec`.
pub fn cents_between(a: u64, b: u64) -> i64 {
    (log2_q44(a) - log2_q44(b)) * 75 / 256
}

/// Whole square root, rounded down.
fn isqrt(n: u128) -> u64 {
    let mut lo: u64 = 0;
    let mut bit: u64 = TOP;
    while bit > 0 {
        let t = lo + bit;
        if (t as u128) * (t as u128) <= n {
            lo = t;
        }
        bit /= 2;
    }
    lo
}

/// 2^(t / 2^44) with 63 fractional bits, for t below 2^44, from the last binary digit to the first: double if the digit is 1, then
/// take the square root.
fn pow2_frac(t: u64) -> u64 {
    let mut y: u64 = TOP;
    let mut r = t;
    let mut i: u32 = 0;
    while i < 44 {
        let s = if r % 2 == 1 { 18_446_744_073_709_551_616u128 } else { 9_223_372_036_854_775_808u128 };
        y = isqrt((y as u128) * s);
        r /= 2;
        i += 1;
    }
    y
}

/// 2^n, one doubling at a time.
fn pow2_whole(n: u32) -> u128 {
    let mut d: u128 = 1;
    let mut i: u32 = 0;
    while i < n {
        d *= 2;
        i += 1;
    }
    d
}

/// f moved by c cents: f 2^(c / 1200), for f below 2^48 (65,536 Hz) and c within 10 octaves. None outside that.
/// Lean: `shift_cents_spec`.
pub fn shift_cents(f: u64, c: i64) -> Option<u64> {
    if f >= 281_474_976_710_656 || c <= -51_539_607_552_000 || c >= 51_539_607_552_000 {
        return None;
    }
    // ten octaves up, so that everything is positive; then octaves with 44 fractional bits
    let u = (c + 51_539_607_552_000) as u64 * 256 / 75;
    let whole = (u / 17_592_186_044_416) as u32;
    let y = pow2_frac(u % 17_592_186_044_416);
    Some(((f as u128) * (y as u128) / pow2_whole(73 - whole)) as u64)
}

/// A product known to stay below 2^64, without the check for it, which is slow in a browser. The proofs show that it does.
pub fn times(a: u64, b: u64) -> u64 {
    a.wrapping_mul(b)
}
