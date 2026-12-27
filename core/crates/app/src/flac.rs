//! Saved sound without a bit lost, in a third of the room: FLAC, so that anything else can open it too. One channel of 16 bits is all
//! there is here. What is read can come from a server, so a damaged file gives None and nothing worse.

const BLOCK: usize = 4096;
/// Samples each one is told from, and the bits of a weight.
const ORDER: usize = 12;
const PRECISION: u32 = 14;
/// A block's leftovers are cut into at most 2^5 parts, each written with the length that suits it.
const MOST_PARTS: u32 = 5;
/// No sound here is longer than an hour, so whatever says so is damaged.
const LONGEST: usize = 48_000 * 3600;

struct Bits {
    out: Vec<u8>,
    held: u64,
    count: u32,
}
impl Bits {
    /// The lowest `n` bits of `value`, at most 32.
    fn put(&mut self, value: u64, n: u32) {
        self.held = self.held << n | value & ((1 << n) - 1);
        self.count += n;
        while self.count >= 8 {
            self.count -= 8;
            self.out.push((self.held >> self.count) as u8);
        }
    }
    fn signed(&mut self, value: i64, n: u32) {
        self.put(value as u64, n);
    }
    fn align(&mut self) {
        if self.count > 0 {
            self.put(0, 8 - self.count);
        }
    }
}

fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |crc, b| (0..8).fold(crc ^ b, |c, _| if c & 0x80 != 0 { c << 1 ^ 0x07 } else { c << 1 }))
}
fn crc16(bytes: &[u8]) -> u16 {
    const TABLE: [u16; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let (mut c, mut bit) = ((i as u16) << 8, 0);
            while bit < 8 {
                c = if c & 0x8000 != 0 { c << 1 ^ 0x8005 } else { c << 1 };
                bit += 1;
            }
            table[i] = c;
            i += 1;
        }
        table
    };
    bytes.iter().fold(0, |crc, b| crc << 8 ^ TABLE[(crc >> 8) as usize ^ *b as usize])
}

/// Where a sample is expected from the ones before it.
struct Guess {
    weights: Vec<i64>,
    shift: u32,
}
impl Guess {
    /// The one that leaves the least of this block, by Levinson and Durbin.
    fn new(x: &[i16]) -> Option<Guess> {
        let n = x.len() as f64;
        let faded: Vec<f64> = x.iter().enumerate().map(|(i, v)| f64::from(*v) * (std::f64::consts::PI * (i as f64 + 0.5) / n).sin()).collect();
        let like = |lag: usize| faded[lag..].iter().zip(&faded).map(|(a, b)| a * b).sum::<f64>();
        let r: Vec<f64> = (0..=ORDER).map(like).collect();
        let (mut a, mut left) = (vec![0.0; ORDER], r[0] * (1.0 + 1e-9));
        if left <= 0.0 {
            return None;
        }
        for i in 0..ORDER {
            let k = (r[i + 1] - (0..i).map(|j| a[j] * r[i - j]).sum::<f64>()) / left;
            let before = a.clone();
            a[i] = k;
            for j in 0..i {
                a[j] = before[j] - k * before[i - 1 - j];
            }
            left *= 1.0 - k * k;
        }
        let largest = a.iter().fold(0f64, |m, v| m.max(v.abs()));
        let top = f64::from((1i32 << (PRECISION - 1)) - 1);
        let shift = (0..15).rev().find(|s| largest * f64::from(1 << s) <= top)?;
        // what rounding one weight loses goes into the next
        let mut lost = 0.0;
        let weights = a.iter().map(|v| {
            let exact = v * f64::from(1 << shift) + lost;
            let whole = exact.round().clamp(-top, top);
            lost = exact - whole;
            whole as i64
        });
        Some(Guess { weights: weights.collect(), shift })
    }
    fn of(&self, before: &[i64]) -> i64 {
        self.weights.iter().zip(before.iter().rev()).map(|(w, v)| w * v).sum::<i64>() >> self.shift
    }
}

/// Bits that a part takes at its best length, and that length.
fn cost(part: &[u32]) -> (u64, u32) {
    let sum: u64 = part.iter().map(|v| u64::from(*v)).sum();
    let near = (sum / part.len().max(1) as u64).max(1).ilog2();
    let bits = |k: u32| part.iter().map(|v| u64::from(v >> k)).sum::<u64>() + part.len() as u64 * u64::from(k + 1);
    (near.saturating_sub(1)..=(near + 1)).map(|k| k.min(14)).map(|k| (bits(k), k)).min().expect("three to pick from")
}
/// The parts one block's leftovers go into: how often it is halved, each length, and the bits of it all.
fn parts(left: &[u32], order: usize) -> (u32, Vec<u32>, u64) {
    let n = left.len() + order;
    let halved = |p: u32| {
        let size = n >> p;
        let costs = (0..1usize << p).map(|i| cost(&left[(i * size).saturating_sub(order)..(i + 1) * size - order]));
        let (bits, lengths): (Vec<u64>, Vec<u32>) = costs.unzip();
        (p, lengths, bits.iter().sum::<u64>() + (4 << p))
    };
    (0..=MOST_PARTS).filter(|p| n.is_multiple_of(1 << p) && n >> p > order).map(halved).min_by_key(|p| p.2).expect("not halving always works")
}

pub fn encode(samples: &[i16], rate: f64) -> Vec<u8> {
    let mut b = Bits { out: b"fLaC".to_vec(), held: 0, count: 0 };
    b.put(0x80, 8); // the only block about the sound, and what it says
    b.put(34, 24);
    b.put(BLOCK as u64, 16);
    b.put(BLOCK as u64, 16);
    b.put(0, 24);
    b.put(0, 24);
    b.put((rate.round() as u64).clamp(1, 655_350), 20);
    b.put(0, 3);
    b.put(15, 5);
    b.put(0, 4);
    b.put(samples.len() as u64, 32);
    for _ in 0..4 {
        b.put(0, 32); // no fingerprint of the sound
    }
    for (number, x) in samples.chunks(BLOCK).enumerate() {
        block(&mut b, number as u32, x);
    }
    b.out
}
fn block(b: &mut Bits, number: u32, x: &[i16]) {
    let from = b.out.len();
    b.put(0xfff8, 16);
    b.put(if x.len() == BLOCK { 0xc0 } else { 0x70 }, 8);
    b.put(0x08, 8);
    // numbered the way UTF-8 writes characters
    match number {
        0..0x80 => b.put(number.into(), 8),
        0x80..0x800 => b.put((0xc080 | (number & 0x7c0) << 2 | number & 0x3f).into(), 16),
        _ => b.put((0xe0_8080 | (number & 0xf000) << 4 | (number & 0xfc0) << 2 | number & 0x3f).into(), 24),
    }
    if x.len() != BLOCK {
        b.put(x.len() as u64 - 1, 16);
    }
    let check = crc8(&b.out[from..]);
    b.put(check.into(), 8);

    let wide: Vec<i64> = x.iter().map(|v| i64::from(*v)).collect();
    let folded = |v: i64| (v << 1 ^ v >> 63) as u32;
    let guess = if x.len() > 4 * ORDER { Guess::new(x) } else { None };
    let guessed = guess.and_then(|g| {
        let left: Vec<u32> = (ORDER..x.len()).map(|i| folded(wide[i] - g.of(&wide[i - ORDER..i]))).collect();
        let parts = parts(&left, ORDER);
        (parts.2 + 16 * ORDER as u64 + 200 < 16 * x.len() as u64).then_some((g, left, parts))
    });
    if x.iter().all(|v| *v == x[0]) {
        b.put(0, 8);
        b.signed(wide[0], 16);
    } else if let Some((g, left, (halved, lengths, _))) = guessed {
        b.put(0x40 | (ORDER as u64 - 1) << 1, 8);
        wide[..ORDER].iter().for_each(|v| b.signed(*v, 16));
        b.put(u64::from(PRECISION) - 1, 4);
        b.put(g.shift.into(), 5);
        g.weights.iter().for_each(|w| b.signed(*w, PRECISION));
        b.put(0, 2);
        b.put(halved.into(), 4);
        let size = x.len() >> halved;
        for (i, k) in lengths.into_iter().enumerate() {
            b.put(k.into(), 4);
            for v in &left[(i * size).saturating_sub(ORDER)..(i + 1) * size - ORDER] {
                let mut zeros = v >> k;
                while zeros >= 24 {
                    b.put(0, 24);
                    zeros -= 24;
                }
                b.put(1, zeros + 1);
                b.put((*v).into(), k);
            }
        }
    } else {
        b.put(2, 8);
        wide.iter().for_each(|v| b.signed(*v, 16));
    }
    b.align();
    let check = crc16(&b.out[from..]);
    b.put(check.into(), 16);
}

struct Reader<'a> {
    bytes: &'a [u8],
    /// In bits.
    at: usize,
}
impl Reader<'_> {
    fn bit(&mut self) -> Option<bool> {
        let b = self.bytes.get(self.at / 8)? >> (7 - self.at % 8) & 1;
        self.at += 1;
        Some(b == 1)
    }
    /// At most 32.
    fn take(&mut self, n: u32) -> Option<u64> {
        let (first, last) = (self.at / 8, (self.at + n as usize).div_ceil(8));
        let all = self.bytes.get(first..last)?.iter().fold(0u64, |all, b| all << 8 | u64::from(*b));
        let spare = last * 8 - self.at - n as usize;
        self.at += n as usize;
        Some(all >> spare & ((1u64 << n) - 1))
    }
    fn signed(&mut self, n: u32) -> Option<i64> {
        let v = self.take(n)? as i64;
        Some(if n == 0 { 0 } else { v << (64 - n) >> (64 - n) })
    }
    fn zeros(&mut self) -> Option<u32> {
        let mut n = 0;
        while !self.bit()? {
            n += 1;
        }
        Some(n)
    }
}

/// The samples, and the rate the file names.
pub fn decode(bytes: &[u8]) -> Option<(Vec<i16>, f64)> {
    let mut r = Reader { bytes, at: 32 };
    if !bytes.starts_with(b"fLaC") {
        return None;
    }
    let (mut rate, mut length) = (0, 0);
    loop {
        let (last, kind, size) = (r.bit()?, r.take(7)?, r.take(24)? as usize);
        let next = r.at + 8 * size;
        if kind == 0 {
            r.at += 80;
            rate = r.take(20)?;
            if r.take(3)? != 0 || r.take(5)? != 15 {
                return None;
            }
            length = (r.take(4)? << 32 | r.take(32)?) as usize;
        }
        r.at = next;
        if last {
            break;
        }
    }
    if rate == 0 || length > LONGEST {
        return None;
    }
    // room only for what the file can hold: a block can't be shorter than ten bytes
    let mut out: Vec<i64> = Vec::with_capacity(length.min(bytes.len() / 10 * 65_536));
    while out.len() < length {
        read_block(&mut r, &mut out)?;
    }
    let whole: Option<Vec<i16>> = out.into_iter().map(|v| i16::try_from(v).ok()).collect();
    Some((whole.filter(|s| s.len() == length)?, rate as f64))
}
fn read_block(r: &mut Reader, out: &mut Vec<i64>) -> Option<()> {
    let from = r.at / 8;
    if r.take(15)? != 0x7ffc {
        return None;
    }
    r.at += 1;
    let (size, rate) = (r.take(4)?, r.take(4)?);
    if r.take(4)? != 0 || !matches!(r.take(3)?, 0 | 4) {
        return None;
    }
    r.at += 1;
    let more = (r.take(8)? as u8).leading_ones().saturating_sub(1);
    r.at += 8 * more as usize;
    let size = match size {
        1 => 192,
        2..=5 => 576 << (size - 2),
        6 => r.take(8)? + 1,
        7 => r.take(16)? + 1,
        8..=15 => 256 << (size - 8),
        _ => return None,
    } as usize;
    r.at += match rate {
        12 => 8,
        13 | 14 => 16,
        _ => 0,
    };
    let end = r.at / 8;
    if r.take(8)? as u8 != crc8(bytes_of(r, from, end)?) {
        return None;
    }
    if r.bit()? {
        return None;
    }
    let kind = r.take(6)? as usize;
    let wasted = if r.bit()? { r.zeros()? + 1 } else { 0 };
    let bits = 16u32.checked_sub(wasted).filter(|b| *b > 0)?;
    let start = out.len();
    match kind {
        0 => {
            let v = r.signed(bits)?;
            out.extend(std::iter::repeat_n(v, size));
        }
        1 => {
            for _ in 0..size {
                out.push(r.signed(bits)?);
            }
        }
        8..=12 => {
            const FIXED: [&[i64]; 5] = [&[], &[1], &[2, -1], &[3, -3, 1], &[4, -6, 4, -1]];
            let order = kind - 8;
            for _ in 0..order {
                out.push(r.signed(bits)?);
            }
            read_left(r, out, size, order, &Guess { weights: FIXED[order].to_vec(), shift: 0 })?;
        }
        32..=63 => {
            let order = kind - 31;
            for _ in 0..order {
                out.push(r.signed(bits)?);
            }
            let precision = r.take(4)? as u32 + 1;
            let shift = u32::try_from(r.signed(5)?).ok()?;
            let weights = (0..order).map(|_| r.signed(precision)).collect::<Option<_>>()?;
            read_left(r, out, size, order, &Guess { weights, shift })?;
        }
        _ => return None,
    }
    if wasted > 0 {
        out[start..].iter_mut().for_each(|v| *v <<= wasted);
    }
    r.at = r.at.next_multiple_of(8);
    let end = r.at / 8;
    (r.take(16)? as u16 == crc16(bytes_of(r, from, end)?)).then_some(())
}
fn bytes_of<'a>(r: &Reader<'a>, from: usize, to: usize) -> Option<&'a [u8]> {
    r.bytes.get(from..to)
}
fn read_left(r: &mut Reader, out: &mut Vec<i64>, size: usize, order: usize, guess: &Guess) -> Option<()> {
    let wide = match r.take(2)? {
        0 => 4,
        1 => 5,
        _ => return None,
    };
    let halved = r.take(4)?;
    let part = size >> halved;
    if part << halved != size || part < order {
        return None;
    }
    for i in 0..1usize << halved {
        let k = r.take(wide)? as u32;
        let plain = if k == (1 << wide) - 1 { Some(r.take(5)? as u32) } else { None };
        for _ in 0..if i == 0 { part - order } else { part } {
            let left = match plain {
                Some(n) => r.signed(n)?,
                None => {
                    let v = i64::from(r.zeros()?) << k | r.take(k)? as i64;
                    v >> 1 ^ -(v & 1)
                }
            };
            let v = guess.of(&out[out.len() - order..]) + left;
            // nothing near this large is sound, and it would run over further on
            if v.abs() > 1 << 24 {
                return None;
            }
            out.push(v);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A note that dies away with a little noise, silence, one level, and the loudest noise there can be.
    fn sounds() -> Vec<Vec<i16>> {
        let mut chance = 1u32;
        let mut noise = move || {
            chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (chance >> 16) as i16
        };
        let note = (0..60_000).map(|i| {
            let t = f64::from(i) / 24_000.0;
            let tone: f64 = (1..9).map(|n| (std::f64::consts::TAU * 220.0 * f64::from(n) * t).sin() / f64::from(n)).sum();
            (tone * 9000.0 * (-1.5 * t).exp()) as i16 + noise() / 4096
        });
        let note: Vec<i16> = note.collect();
        let loud: Vec<i16> = (0..9_000).map(|_| noise()).collect();
        let edges = (0..5_000).map(|i| if i / 7 % 2 == 0 { i16::MAX } else { i16::MIN }).collect();
        vec![note[..4096].to_vec(), note[..4097].to_vec(), note[..50].to_vec(), note[..1].to_vec(), note, loud, edges, vec![0; 10_000], vec![-7; 3], vec![]]
    }
    #[test]
    fn nothing_is_lost() {
        for s in sounds() {
            assert_eq!(decode(&encode(&s, 24_000.0)), Some((s, 24_000.0)));
        }
    }
    #[test]
    fn a_note_takes_less_room() {
        let note = &sounds()[4];
        assert!(encode(note, 24_000.0).len() * 2 < note.len() * 2);
    }
    #[test]
    fn damage_is_noticed_and_does_no_harm() {
        let good = encode(&sounds()[1], 24_000.0);
        for cut in 0..good.len().min(300) {
            assert_eq!(decode(&good[..cut]), None);
        }
        for at in (0..good.len()).step_by(3).filter(|at| !(4..42).contains(at)) {
            let mut bad = good.clone();
            bad[at] ^= 0x24;
            assert_eq!(decode(&bad), None, "at {at}");
        }
        for at in 4..42 {
            for value in [0, 0x55, 0xff] {
                let mut bad = good.clone();
                bad[at] = value;
                decode(&bad); // it may still be read, but it must come back
            }
        }
    }
}
