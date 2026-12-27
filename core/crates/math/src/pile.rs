//! "Tightest partials" (Hinrichsen 2012): every key's partials spread over a grid of cents, added up over the whole piano, and keys
//! moved a cent at a time while the pile gets tighter, which is what a lower entropy means. How each key's partials spread is a model
//! of hearing worked out elsewhere. That each move really tightens the pile, that no key strays past its leash, and that the search
//! ends where no single key can do better, is proven.

use crate::curve::{offset_of, valid};
use crate::logs::{log2_q44, times};
use crate::{CENT, KEYS};

/// Cents on the grid.
pub const BINS: usize = 12_800;

/// Part of a key's energy: how much of it lies on which cent of the grid while the key's first partial is in equal temperament.
#[derive(Clone, Copy, Default)]
pub struct Bin {
    pub at: usize,
    pub energy: u64,
}

/// The energy of the whole piano on each cent of the grid.
type Pile = [u64; BINS];
/// log2(1 + i / 1024) with 32 fractional bits.
type Logs = [u64; 1024];

/// The most energy one bin of one key, or a whole pile, may hold.
const MOST: u64 = 140_737_488_355_328; // 2^47

fn logs() -> Logs {
    let mut o = [0u64; 1024];
    let mut i = 0;
    while i < 1024 {
        o[i] = (log2_q44(1024 + i as u64) - 175_921_860_444_160) as u64 / 4096;
        i += 1;
    }
    o
}

/// x doubled until it is 2^47 or more, and the whole part of its log2. x is 1 to 2^48 - 1.
fn doubled(x: u64) -> (u64, u64) {
    let (x, e) = if x < 65_536 { (x * 4_294_967_296, 15) } else { (x, 47) };
    let (x, e) = if x < 4_294_967_296 { (x * 65_536, e - 16) } else { (x, e) };
    let (x, e) = if x < 1_099_511_627_776 { (x * 256, e - 8) } else { (x, e) };
    let (x, e) = if x < 17_592_186_044_416 { (x * 16, e - 4) } else { (x, e) };
    let (x, e) = if x < 70_368_744_177_664 { (x * 4, e - 2) } else { (x, e) };
    if x < 140_737_488_355_328 { (x * 2, e - 1) } else { (x, e) }
}

/// log2(x) with 32 fractional bits, right to a billionth. Lean: `log_spec`.
fn log(t: &Logs, x: u64) -> u64 {
    let (m, e) = doubled(x);
    // m = p (1 + u) with p on the table and u below 1/1024
    let i = m / 137_438_953_472;
    let u = m % 137_438_953_472 * 2048 / i; // 48 fractional bits
    let h = u / 128;
    let s = u - times(h, h) / 34_359_738_368; // u - u^2 / 2
    e * 4_294_967_296 + t[i as usize - 1024] + times(s, 24_204_406) / 1_099_511_627_776
}

/// x log2 x. Lean: `term_spec`.
fn term(t: &Logs, x: u64) -> u64 {
    if x == 0 {
        return 0;
    }
    // log2 x in two halves, so that every product fits
    let l = log(t, x);
    let low = l % 4_294_967_296;
    times(x, l / 4_294_967_296) + times(x / 65_536, low) / 65_536 + times(x % 65_536, low) / 4_294_967_296
}

/// The cent a bin lies on with its key moved.
fn cent(bin: Bin, shift: i64) -> usize {
    (bin.at as i64 + shift) as usize
}

/// Adds bins from..to to the pile, moved by whole cents.
fn put(p: &mut Pile, bins: &[Bin], from: usize, to: usize, shift: i64) {
    let mut i = from;
    while i < to {
        let j = cent(bins[i], shift);
        p[j] = p[j] + bins[i].energy;
        i += 1;
    }
}

/// Takes them away again.
fn take(p: &mut Pile, bins: &[Bin], from: usize, to: usize, shift: i64) {
    let mut i = from;
    while i < to {
        let j = cent(bins[i], shift);
        p[j] = p[j] - bins[i].energy;
        i += 1;
    }
}

/// How much tighter the pile gets with those bins added: the sum of x log2 x after, less before. Lean: `gain_spec`.
fn gain(t: &Logs, p: &Pile, bins: &[Bin], from: usize, to: usize, shift: i64) -> i128 {
    let mut s: i128 = 0;
    let mut i = from;
    while i < to {
        let x = p[cent(bins[i], shift)];
        s += term(t, x + bins[i].energy) as i128 - term(t, x) as i128;
        i += 1;
    }
    s
}

/// How far from the start key n may go, in 24ths of a cent: 30 cents at both ends, 5 at A4.
fn leash(n: usize) -> i64 {
    let n = n as i64;
    if n <= 24 {
        720 - 15 * n
    } else if n <= 48 {
        360 - 10 * (n - 24)
    } else if n <= 72 {
        120 + 10 * (n - 48)
    } else if n <= 84 {
        360 + 30 * (n - 72)
    } else {
        720
    }
}

/// Whether key n may stand at `at` cents when it started at `start`.
fn allowed(start: i64, n: usize, at: i64) -> bool {
    let d = at * CENT - start;
    let d = if d < 0 { -d } else { d };
    24 * d <= leash(n) * CENT
}

/// The best place for key n, taken out of the pile, within 6 cents of where it is: another only if that is tighter by more than
/// `margin`, which is more than all rounding together. Lean: `best_place_spec`.
fn best_place(t: &Logs, p: &Pile, bins: &[Bin], from: usize, to: usize, start: i64, n: usize, here: i64, margin: i128) -> i64 {
    let mut best = here;
    let mut most = gain(t, p, bins, from, to, here);
    let mut d = -6;
    while d <= 6 {
        let at = here + d;
        if d != 0 && allowed(start, n, at) {
            let g = gain(t, p, bins, from, to, at);
            if g > most + margin {
                best = at;
                most = g;
            }
        }
        d += 1;
    }
    best
}

/// The key a round visits at step i (0 to 86): outward from A4, up, or down. A4 itself never moves.
fn visits(order: usize, i: usize) -> usize {
    if order == 0 {
        // 49, 47, 50, 46 ... 87, 9, then 8 down to 0
        if i < 78 { if i % 2 == 0 { 49 + i / 2 } else { 47 - i / 2 } } else { 86 - i }
    } else if order == 1 {
        if i < 48 { i } else { i + 1 }
    } else if i < 39 {
        87 - i
    } else {
        86 - i
    }
}

/// Every key visited once. True if one moved.
fn round(t: &Logs, p: &mut Pile, bins: &[Bin], ends: &[usize; 89], start: &[i64; KEYS], at: &mut [i64; KEYS], order: usize, margin: i128) -> bool {
    let mut moved = false;
    let mut i = 0;
    while i < 87 {
        let n = visits(order, i);
        let from = ends[n];
        let to = ends[n + 1];
        take(p, bins, from, to, at[n]);
        let best = best_place(t, p, bins, from, to, start[n], n, at[n], margin);
        put(p, bins, from, to, best);
        if best != at[n] {
            moved = true;
        }
        at[n] = best;
        i += 1;
    }
    moved
}

/// The pile of all keys where they stand.
fn pile_up(p: &mut Pile, bins: &[Bin], ends: &[usize; 89], at: &[i64; KEYS]) {
    let mut n = 0;
    while n < KEYS {
        put(p, bins, ends[n], ends[n + 1], at[n]);
        n += 1;
    }
}

/// The most rounds a search takes.
const ROUNDS: usize = 25;

/// Rounds until no key moves, or 25. Gives back whether it came to rest. Lean: `search_spec`.
fn search(t: &Logs, p: &mut Pile, bins: &[Bin], ends: &[usize; 89], start: &[i64; KEYS], at: &mut [i64; KEYS], order: usize, margin: i128) -> bool {
    let mut i = 0;
    while i < ROUNDS {
        if !round(t, p, bins, ends, start, at, order, margin) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether every key has its own stretch of the bins.
fn in_order(ends: &[usize; 89], len: usize) -> bool {
    let mut n = 0;
    while n < KEYS {
        if ends[n] > ends[n + 1] {
            return false;
        }
        n += 1;
    }
    ends[KEYS] <= len
}

/// The energy of one key. None if its bins aren't in rising order, or lie where a key moved 700 cents could fall off the grid, or
/// hold more than 2^47.
fn energy(bins: &[Bin], from: usize, to: usize) -> Option<u64> {
    let mut s: u64 = 0;
    let mut low = 700;
    let mut i = from;
    while i < to {
        let b = bins[i];
        if b.at < low || b.at >= BINS - 700 || b.energy > MOST {
            return None;
        }
        low = b.at + 1;
        s += b.energy;
        if s > MOST {
            return None;
        }
        i += 1;
    }
    Some(s)
}

/// All energy together, if it is at most 2^47.
fn total(bins: &[Bin], ends: &[usize; 89]) -> Option<u64> {
    let mut s: u64 = 0;
    let mut n = 0;
    while n < KEYS {
        match energy(bins, ends[n], ends[n + 1]) {
            None => return None,
            Some(e) => s += e,
        }
        if s > MOST {
            return None;
        }
        n += 1;
    }
    Some(s)
}

/// Cents partial k of a string sits above k times its first partial.
fn stretch(b: &[u64; KEYS], n: usize, k: u64) -> i64 {
    offset_of(b[n], k) - offset_of(b[n], 1)
}

/// The chain of octaves the search starts from, first partials: part 4:2 and part 2:1 going up, 6:3 turning into 10:5 going down.
/// Lean: `guess_spec`.
fn guess(b: &[u64; KEYS]) -> [i64; KEYS] {
    let mut s = [0i64; KEYS];
    let a5 = stretch(b, 48, 2);
    let a3 = a5 - stretch(b, 36, 4);
    guess_middle(&mut s, a3, a5);
    guess_up(b, &mut s);
    guess_down(b, &mut s);
    s
}
/// i twelfths of x.
fn step(x: i64, i: i64) -> i64 {
    x * i / 12
}
fn guess_middle(s: &mut [i64; KEYS], a3: i64, a5: i64) {
    let mut i = 0;
    while i < 12 {
        s[36 + i] = step(a3, 12 - i as i64);
        s[49 + i] = step(a5, i as i64 + 1);
        i += 1;
    }
}
fn guess_up(b: &[u64; KEYS], s: &mut [i64; KEYS]) {
    let mut n = 61;
    while n < KEYS {
        let m = n - 12;
        s[n] = s[m] + (3 * (stretch(b, m, 4) - stretch(b, n, 2)) + 7 * stretch(b, m, 2)) / 10;
        n += 1;
    }
}
fn guess_down(b: &[u64; KEYS], s: &mut [i64; KEYS]) {
    let mut n = 36;
    while n > 0 {
        n -= 1;
        let m = n + 12;
        let u = n as i64;
        s[n] = s[m] + (u * (stretch(b, m, 3) - stretch(b, n, 6)) + (36 - u) * (stretch(b, m, 5) - stretch(b, n, 10))) / 36;
    }
}

/// The nearest whole cent.
fn whole(x: i64) -> i64 {
    // 1,000 cents up keeps the division on positive numbers
    (x + 1000 * CENT + CENT / 2) / CENT - 1000
}
fn wholes(s: &[i64; KEYS]) -> [i64; KEYS] {
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        o[n] = whole(s[n]);
        n += 1;
    }
    o
}
fn near(s: &[i64; KEYS]) -> bool {
    let mut n = 0;
    while n < KEYS {
        if s[n] > 600 * CENT || s[n] < -600 * CENT {
            return false;
        }
        n += 1;
    }
    true
}

/// Where a search in one order ends: whole cents for every key. Lean: `settled_spec`.
fn settled(t: &Logs, bins: &[Bin], ends: &[usize; 89], start: &[i64; KEYS], order: usize, margin: i128) -> ([i64; KEYS], bool) {
    let mut p = [0u64; BINS];
    let mut at = wholes(start);
    pile_up(&mut p, bins, ends, &at);
    let rest = search(t, &mut p, bins, ends, start, &mut at, order, margin);
    (at, rest)
}

/// e^(-d^2 / 32) with 26 fractional bits: how much a key d away counts when the search's cent-sized jitter is steadied.
const NEAR: [i64; 13] = [67_108_864, 65_044_141, 59_223_365, 50_656_428, 40_703_584, 30_724_677, 21_787_058, 14_513_310, 9_082_197, 5_339_148, 2_948_558, 1_529_692, 745_512];

/// Where key n lies on the straight line fitted to the distances `v` of the keys up to 12 either side. Lean: `steadied_spec`.
fn steadied(v: &[i64; KEYS], n: usize) -> i64 {
    let mut w: i128 = 0;
    let mut x: i128 = 0;
    let mut y: i128 = 0;
    let mut xx: i128 = 0;
    let mut xy: i128 = 0;
    let mut m = if n < 12 { 0 } else { n - 12 };
    let last = if n + 12 < KEYS { n + 12 } else { KEYS - 1 };
    while m <= last {
        let d = m as i64 - n as i64;
        let q = NEAR[(if d < 0 { -d } else { d }) as usize] as i128;
        let e = d as i128;
        let z = v[m] as i128;
        w += q;
        x += q * e;
        y += q * z;
        xx += q * e * e;
        xy += q * e * z;
        m += 1;
    }
    ((xx * y - x * xy) / (w * xx - x * x)) as i64
}

/// Three searches averaged, each counted from its own A4, as distances from the start.
fn averaged(p: &[i64; KEYS], q: &[i64; KEYS], r: &[i64; KEYS], start: &[i64; KEYS]) -> [i64; KEYS] {
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        o[n] = (p[n] - p[48] + q[n] - q[48] + r[n] - r[48]) * CENT / 3 - start[n];
        n += 1;
    }
    o
}

/// The curve: the start plus what the searches found, steadied, with A4 on pitch.
fn finished(b: &[u64; KEYS], start: &[i64; KEYS], v: &[i64; KEYS]) -> [i64; KEYS] {
    let a4 = start[48] + steadied(v, 48);
    let mut o = [0i64; KEYS];
    let mut n = 0;
    while n < KEYS {
        o[n] = start[n] + steadied(v, n) - a4 - offset_of(b[n], 1);
        n += 1;
    }
    o
}

/// The curve, before `smooth::even`. `bins` holds the energy of every key in turn, key n from ends[n] to ends[n + 1]. None where the
/// strings or the bins aren't sane. Where a search stops depends on the order it visits the keys, so three orders are averaged.
/// Lean: `tightest_spec`.
pub fn tightest(b: &[u64; KEYS], bins: &[Bin], ends: &[usize; 89]) -> Option<[i64; KEYS]> {
    if !valid(b) || !in_order(ends, bins.len()) {
        return None;
    }
    let all = match total(bins, ends) {
        None => return None,
        Some(s) => s,
    };
    let start = guess(b);
    if !near(&start) {
        return None;
    }
    let margin = (all / 268_435_456 + 65_536) as i128;
    let t = logs();
    let (p, _) = settled(&t, bins, ends, &start, 0, margin);
    let (q, _) = settled(&t, bins, ends, &start, 1, margin);
    let (r, _) = settled(&t, bins, ends, &start, 2, margin);
    let x = finished(b, &start, &averaged(&p, &q, &r, &start));
    if crate::raise::in_range(&x) { Some(x) } else { None }
}
