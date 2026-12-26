//! Curves that listen to the whole tone: every partial with its loudness.

use crate::curve::heard::HeardPartials;
use crate::curve::strings::{Cents, Strings};
use crate::curve::{Curve, CurveMethod};
use crate::math::{median, ratio, round};

/// Partials of one key, first partial on equal temperament: frequency and loudness.
fn tone(strings: &Strings, heard: &HeardPartials, n: usize, partials: u32) -> Vec<(f64, f64)> {
    (1..=partials)
        .map(|k| {
            let rise = strings.rise(n, f64::from(k));
            let octaves = (n as f64 - 49.0) / 12.0 + rise / 1200.0;
            (strings.a4 * octaves.exp2() * f64::from(k), k)
        })
        .take_while(|(f, _)| *f <= 12_000.0)
        .map(|(f, k)| (f, 10f64.powf(heard.level(n, k) / 20.0)))
        .collect()
}

/// Roughness of two tones, the upper one moved by some cents (Plomp and Levelt's curve as Sethares wrote it).
fn roughness(lower: &[(f64, f64)], upper: &[(f64, f64)], cents: f64) -> f64 {
    let m = ratio(cents);
    let mut sum = 0.0;
    for (f, a) in lower {
        for (g, b) in upper {
            let g = g * m;
            let z = 0.24 / (0.021 * f.min(g) + 19.0) * (g - f).abs();
            if z <= 3.0 {
                sum += a * b * ((-3.5 * z).exp() - (-5.75 * z).exp());
            }
        }
    }
    sum
}

/// Each octave is as wide as makes the partials of its two notes least rough together (Giordano 2015).
pub(super) fn least_roughness(strings: &Strings, heard: &HeardPartials) -> Curve {
    const OCTAVES: usize = 76;
    const STEP: f64 = 0.25;
    // stretch of the octave above each key, between first partials
    let widest: Vec<f64> = (1..=OCTAVES)
        .map(|n| {
            let partials = match n {
                ..=25 => 16,
                26..=37 => 10,
                38..=49 => 8,
                _ => 6,
            };
            let lower = tone(strings, heard, n, partials);
            let upper = tone(strings, heard, n + 12, partials / 2);
            let rough = |x: f64| roughness(&lower, &upper, x);
            let limit = (strings.rise(n, 8.0) * 1.2 + 6.0).min(60.0);
            let (mut least, mut best) = (f64::INFINITY, 0.0);
            let mut x = -4.0;
            while x <= limit {
                let v = rough(x);
                if v < least {
                    (least, best) = (v, x);
                }
                x += STEP;
            }
            let (p, q) = (rough(best - STEP), rough(best + STEP));
            let den = p - 2.0 * least + q;
            best + if den > 0.0 {
                (0.5 * STEP * (p - q) / den).clamp(-STEP, STEP)
            } else {
                0.0
            }
        })
        .collect();
    // neighbouring octaves should not jump: a running median, then a light average
    let around = |i: usize| 2.min(i).min(OCTAVES - 1 - i);
    let steady: Vec<f64> = (0..OCTAVES)
        .map(|i| median(widest[i - around(i)..=i + around(i)].to_vec()))
        .collect();
    let width: Vec<f64> = (0..OCTAVES)
        .map(|i| {
            let r = around(i);
            let (mut sum, mut weights) = (0.0, 0.0);
            for (j, v) in steady.iter().enumerate().skip(i - r).take(2 * r + 1) {
                let w = 3.0 - i.abs_diff(j) as f64;
                sum += w * v;
                weights += w;
            }
            sum / weights
        })
        .collect();

    let mut s: Cents = [0.0; 89];
    s[37] = -width[36];
    for i in 1..12 {
        s[37 + i] = s[37] * (1.0 - i as f64 / 12.0);
    }
    for n in 50..=88 {
        s[n] = s[n - 12] + width[n - 13];
    }
    for n in (1..=36).rev() {
        s[n] = s[n + 12] - width[n - 1];
    }
    strings.curve(CurveMethod::LeastRoughness, &strings.even_middle(&s))
}

/// The chain of octaves the entropy search starts from: part 4:2 and part 2:1 going up, 6:3 turning into 10:5 going down.
fn first_guess(strings: &Strings) -> Cents {
    let c = |n: usize, k: f64| strings.rise(n, k);
    let mut s: Cents = [0.0; 89];
    s[61] = c(49, 2.0);
    s[37] = c(49, 2.0) - c(37, 4.0);
    for i in 1..12 {
        s[37 + i] = s[37] * (1.0 - i as f64 / 12.0);
        s[49 + i] = s[61] * i as f64 / 12.0;
    }
    for n in 62..=88 {
        let below = n - 12;
        s[n] = 0.3 * (s[below] + c(below, 4.0) - c(n, 2.0)) + 0.7 * (s[below] + c(below, 2.0));
    }
    for n in (1..=36).rev() {
        let (above, u) = (n + 12, (n as f64 - 1.0) / 36.0);
        s[n] = u * (s[above] + c(above, 3.0) - c(n, 6.0))
            + (1.0 - u) * (s[above] + c(above, 5.0) - c(n, 10.0));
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

/// One partial spread over the bins: the first bin and the energies.
type Smear = (i64, Vec<f64>);

/// The energies of one key's partials on the grid, at first partial on equal temperament.
fn smears(strings: &Strings, heard: &HeardPartials, n: usize) -> Vec<Smear> {
    let partials: Vec<(f64, f64, f64)> = (1..=30u32)
        .map(|k| {
            let f = strings.a4 * ((n as f64 - 49.0) / 12.0).exp2() * f64::from(k);
            (f64::from(k), f, k)
        })
        .take_while(|(_, f, _)| *f <= 9500.0)
        .map(|(k, f, number)| (k, f, 10f64.powf(heard.level(n, number) / 10.0)))
        .collect();
    let mut total = 0.0;
    for (_, _, p) in &partials {
        total += p;
    }
    let mut out = Vec::new();
    for (k, f, p) in partials {
        let energy = 10f64.powf(a_weighting(f) / 10.0) * p / total;
        if energy < 1e-7 {
            continue;
        }
        let at = 1200.0 * (f / LOWEST).log2() + strings.rise(n, k);
        let sigma = 1731.0 * (55.0 / f + f / 2000.0) / f;
        let half = (3.0 * sigma).ceil() as i64;
        let first = at.floor() as i64 - half;
        let mut shape: Vec<f64> = (0..2 * half + 2)
            .map(|i| (-0.5 * (((first + i) as f64 - at) / sigma).powi(2)).exp())
            .collect();
        let sum: f64 = shape.iter().sum();
        shape.iter_mut().for_each(|v| *v *= energy / sum);
        out.push((first, shape));
    }
    out
}

/// The spectrum of the whole piano added up.
struct Sum {
    energy: Vec<f64>,
    /// `x_ln_x` of each bin, kept up to date.
    terms: Vec<f64>,
    /// Work space of [`Sum::gain`]: what one key adds to each bin, and the bins it touches in the order touched.
    added: Vec<f64>,
    touched: Vec<usize>,
}

impl Sum {
    fn new() -> Sum {
        Sum {
            energy: vec![0.0; BINS],
            terms: vec![0.0; BINS],
            added: vec![0.0; BINS],
            touched: Vec::new(),
        }
    }

    /// Adds (or with -1 takes away) a key moved by whole cents.
    fn put(&mut self, key: &[Smear], shift: i64, sign: f64) {
        for (first, shape) in key {
            for (i, v) in (first + shift..).zip(shape) {
                if (0..BINS as i64).contains(&i) {
                    let i = i as usize;
                    self.energy[i] = (self.energy[i] + sign * v).max(0.0);
                    self.terms[i] = x_ln_x(self.energy[i]);
                }
            }
        }
    }

    /// How much the sum of x ln x would grow with a key added; the entropy falls when it grows.
    fn gain(&mut self, key: &[Smear], shift: i64) -> f64 {
        for (first, shape) in key {
            for (i, v) in (first + shift..).zip(shape) {
                if (0..BINS as i64).contains(&i) {
                    let i = i as usize;
                    if self.added[i] == 0.0 {
                        self.touched.push(i);
                    }
                    self.added[i] += v;
                }
            }
        }
        let mut gain = 0.0;
        for i in self.touched.drain(..) {
            gain += x_ln_x(self.energy[i] + self.added[i]) - self.terms[i];
            self.added[i] = 0.0;
        }
        gain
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

/// Hinrichsen 2012: add up every key's spectrum on a 1-cent grid and move keys, a cent at a time, while the entropy of the
/// sum falls. Written from the published description. Same start and same order every time, so the answer repeats.
pub(super) fn lowest_entropy(strings: &Strings, heard: &HeardPartials) -> Curve {
    let start = first_guess(strings);
    let keys: Vec<Vec<Smear>> = (0..=88)
        .map(|n| {
            if n == 0 {
                vec![]
            } else {
                smears(strings, heard, n)
            }
        })
        .collect();
    let up: Vec<usize> = (1..=88).filter(|n| *n != 49).collect();
    let down: Vec<usize> = up.iter().rev().copied().collect();
    let outward: Vec<usize> = (1..=48)
        .flat_map(|d| [49 + d, 49 - d])
        .filter(|n| (1..=88).contains(n))
        .collect();
    // where a search like this stops depends on the order it visits the keys: three orders, averaged
    let mut mean: Cents = [0.0; 89];
    for order in [outward, up, down] {
        let mut sum = Sum::new();
        let mut at = [0i64; 89];
        for n in 1..=88 {
            at[n] = round(start[n]) as i64;
            sum.put(&keys[n], at[n], 1.0);
        }
        for _ in 0..25 {
            let mut has_moved = false;
            for &n in &order {
                let (key, here) = (&keys[n], at[n]);
                sum.put(key, here, -1.0);
                let (mut best, mut most) = (here, sum.gain(key, here));
                for s in (here - 6..=here + 6).filter(|s| *s != here) {
                    if (s as f64 - start[n]).abs() > leash(n) {
                        continue;
                    }
                    let gain = sum.gain(key, s);
                    if gain > most + 1e-12 {
                        (most, best) = (gain, s);
                    }
                }
                has_moved |= best != here;
                at[n] = best;
                sum.put(key, best, 1.0);
            }
            if !has_moved {
                break;
            }
        }
        for n in 1..=88 {
            mean[n] += (at[n] - at[49]) as f64 / 3.0;
        }
    }

    // the search leaves neighbouring keys a cent or two apart at random, enough to upset thirds: keep the stretch it found and
    // average its distance from the start over about four keys each side, by a straight line so that the ends are steadied too
    let mut out: Cents = [0.0; 89];
    for n in 1..=88usize {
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
        out[n] = start[n] + (xx * y - x * xy) / (w * xx - x * x);
    }
    let a4 = out[49];
    out.iter_mut().for_each(|v| *v -= a4);
    strings.curve(CurveMethod::LowestEntropy, &strings.even_middle(&out))
}
