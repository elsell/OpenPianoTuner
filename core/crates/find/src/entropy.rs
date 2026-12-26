//! Lowest entropy (Hinrichsen 2012): every key's spectrum on a 1-cent grid, and keys moved a cent at a time while the entropy of the
//! sum falls. It stops where no single key can improve, which is not always the lowest there is.

use crate::heard::Levels;
use crate::{Strings, pitch, steps};
use opentuner_math::{KEYS, curve::offset_of};
use std::collections::BTreeMap;

/// Cents of each string's first partial. Numbered by key; entry 0 is unused.
type Cents = [f64; 89];

/// The chain of octaves the entropy search starts from: part 4:2 and part 2:1 going up, 6:3 turning into 10:5 going down.
fn first_guess(strings: &Strings) -> Cents {
    let c = |n: usize, k: u32| strings.rise(n, k);
    let mut s: Cents = [0.0; 89];
    s[61] = c(49, 2);
    s[37] = c(49, 2) - c(37, 4);
    for i in 1..12 {
        s[37 + i] = s[37] * (1.0 - i as f64 / 12.0);
        s[49 + i] = s[61] * i as f64 / 12.0;
    }
    for n in 62..=88 {
        let below = n - 12;
        s[n] = 0.3 * (s[below] + c(below, 4) - c(n, 2)) + 0.7 * (s[below] + c(below, 2));
    }
    for n in (1..=36).rev() {
        let (above, u) = (n + 12, (n as f64 - 1.0) / 36.0);
        s[n] = u * (s[above] + c(above, 3) - c(n, 6))
            + (1.0 - u) * (s[above] + c(above, 5) - c(n, 10));
    }
    s
}

/// A-weighting in dB.
fn a_weighting(f: f64) -> f64 {
    let q = f * f;
    let r = 148693636.0 * q * q
        / ((q + 424.36) * ((q + 11599.29) * (q + 544496.41)).sqrt() * (q + 148693636.0));
    2.0 + 20.0 * r.log10()
}

/// x ln x, and 0 at 0.
fn x_ln_x(x: f64) -> f64 {
    if x > 1e-300 { x * x.ln() } else { 0.0 }
}

/// Bins of the summed spectrum, a cent each.
const BINS: usize = 10_800;
const LOWEST: f64 = 20.601722;

/// One key's energy on the grid, bin by bin, with its first partial on equal temperament.
type Tone = Vec<(i64, f64)>;

fn tone(strings: &Strings, levels: &Levels, a4: f64, n: usize) -> Tone {
    let partials: Vec<(u32, f64, f64)> = (1..=30)
        .map(|k| (k, pitch(a4, n, 0.0) * f64::from(k)))
        .take_while(|(_, f)| *f <= 9500.0)
        .map(|(k, f)| (k, f, 10f64.powf(levels.at(n, k) / 10.0)))
        .collect();
    let total: f64 = partials.iter().map(|p| p.2).sum();
    let mut bins = BTreeMap::new();
    for (k, f, power) in partials {
        let energy = 10f64.powf(a_weighting(f) / 10.0) * power / total;
        if energy < 1e-7 {
            continue;
        }
        let at = 1200.0 * (f / LOWEST).log2() + strings.rise(n, k);
        let sigma = 1731.0 * (55.0 / f + f / 2000.0) / f;
        let half = (3.0 * sigma).ceil() as i64;
        let first = at.floor() as i64 - half;
        let shape: Vec<f64> = (first..first + 2 * half + 2)
            .map(|i| (-0.5 * ((i as f64 - at) / sigma).powi(2)).exp())
            .collect();
        let sum: f64 = shape.iter().sum();
        for (i, v) in (first..).zip(shape) {
            *bins.entry(i).or_insert(0.0) += energy * v / sum;
        }
    }
    bins.into_iter().collect()
}

/// The spectrum of the whole piano added up: the energy in each bin and its x ln x.
struct Spectrum(Vec<(f64, f64)>);

impl Spectrum {
    /// Adds (or with -1 takes away) a key moved by whole cents.
    fn put(&mut self, tone: &Tone, shift: i64, sign: f64) {
        for (i, v) in tone {
            if let Some(bin) = self.0.get_mut((i + shift) as usize) {
                let energy = (bin.0 + sign * v).max(0.0);
                *bin = (energy, x_ln_x(energy));
            }
        }
    }

    /// How much the sum of x ln x would grow with a key added; the entropy falls when it grows.
    fn gain(&self, tone: &Tone, shift: i64) -> f64 {
        let bin = |(i, v): &(i64, f64)| Some((self.0.get((i + shift) as usize)?, *v));
        tone.iter()
            .filter_map(bin)
            .map(|((energy, term), v)| x_ln_x(energy + v) - term)
            .sum()
    }
}

/// How far from the start a key may go, in cents.
fn leash(n: usize) -> f64 {
    const POINTS: [(f64, f64); 6] = [
        (1.0, 30.0),
        (25.0, 15.0),
        (49.0, 5.0),
        (73.0, 15.0),
        (85.0, 30.0),
        (88.0, 30.0),
    ];
    let n = n as f64;
    let i = (1..POINTS.len() - 1)
        .take_while(|i| POINTS[*i].0 <= n)
        .last()
        .unwrap_or(0);
    let ((n0, a), (n1, b)) = (POINTS[i], POINTS[i + 1]);
    a + (b - a) * (n - n0) / (n1 - n0)
}

/// The curve the search ends at, before the middle is evened out, in the proven crate's steps.
pub(crate) fn lowest(b: &[u64; KEYS], a4: f64, levels: &Levels) -> [i64; KEYS] {
    let strings = Strings::new(b);
    let start = first_guess(&strings);
    let tones: Vec<Tone> = (1..=KEYS).map(|n| tone(&strings, levels, a4, n)).collect();
    let up: Vec<usize> = (1..=88).filter(|n| *n != 49).collect();
    let down: Vec<usize> = up.iter().rev().copied().collect();
    let outward: Vec<usize> = (1..=48)
        .flat_map(|d| [49 + d, 49 - d])
        .filter(|n| (1..=88).contains(n))
        .collect();
    // where a search like this stops depends on the order it visits the keys: three orders, averaged
    let mut mean: Cents = [0.0; 89];
    for order in [outward, up, down] {
        let mut at = start.map(|v| (v + 0.5).floor() as i64);
        let mut spectrum = Spectrum(vec![(0.0, 0.0); BINS]);
        for n in 1..=88 {
            spectrum.put(&tones[n - 1], at[n], 1.0);
        }
        for _ in 0..25 {
            let before = at;
            for &n in &order {
                let (tone, here) = (&tones[n - 1], at[n]);
                spectrum.put(tone, here, -1.0);
                let mut most = spectrum.gain(tone, here);
                for shift in here - 6..=here + 6 {
                    if shift == here || (shift as f64 - start[n]).abs() > leash(n) {
                        continue;
                    }
                    let gain = spectrum.gain(tone, shift);
                    if gain > most + 1e-12 {
                        (most, at[n]) = (gain, shift);
                    }
                }
                spectrum.put(tone, at[n], 1.0);
            }
            if at == before {
                break;
            }
        }
        for n in 1..=88 {
            mean[n] += (at[n] - at[49]) as f64 / 3.0;
        }
    }

    // the search leaves neighbouring keys a cent or two apart at random, enough to upset thirds: keep the stretch it found and
    // average its distance from the start over about four keys each side, by a straight line so that the ends are steadied too
    let first_partial = |n: usize| {
        let (mut w, mut x, mut y, mut xx, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for m in n.saturating_sub(12).max(1)..=(n + 12).min(88) {
            let d = m as f64 - n as f64;
            let q = (-0.5 * d * d / 16.0).exp();
            let v = mean[m] - start[m];
            w += q;
            x += q * d;
            y += q * v;
            xx += q * d * d;
            xy += q * d * v;
        }
        start[n] + (xx * y - x * xy) / (w * xx - x * x)
    };
    let a4 = first_partial(49);
    std::array::from_fn(|i| steps(first_partial(i + 1) - a4) - offset_of(b[i], 1))
}
