//! One string: its partials in a strike, and the stiffness they give.
//!
//! Partial k of a stiff string sits at `k f sqrt(1 + B k^2)` (Fletcher 1964), so `(f_k / k)^2` against `k^2` is a straight
//! line whose slope gives the inharmonicity B.

use opentuner_dsp::Key;

use crate::choice::choices;
use crate::keyboard::KeyboardModel;
use crate::math::{
    cents, db, equal, median, partial, peak_offset, per_cent, power_spectrum, ratio, round,
    two_partials, upper_median, windowed,
};

/// One partial heard in a strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Partial {
    /// 1 for the fundamental.
    pub number: u32,
    /// In Hz.
    pub frequency: f64,
    /// In dB, comparable within a strike.
    pub level: f64,
    /// False when it was left out of the fit as an outlier.
    pub used: bool,
}

/// The partials of one strike and the stiffness they give. This is what to save with a strike: every method works from it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// The key struck.
    pub key: Key,
    /// Nominal fundamental in Hz: partial k sits at `k f sqrt(1 + B k^2)`.
    pub fundamental: f64,
    /// Inharmonicity B.
    pub inharmonicity: f64,
    /// Uncertainty of ln B.
    pub ln_sigma: f64,
    /// Partials that went into the fit.
    pub used: usize,
    /// Every partial found, lowest first.
    pub partials: Vec<Partial>,
    /// The longer look at a string from C6 up, when it was taken ([`read_top`]).
    pub top: Option<TopReading>,
}

impl Reading {
    /// Cents a partial sits above its harmonic.
    pub fn above_harmonic(&self, partial: &Partial) -> f64 {
        cents(
            partial.frequency,
            f64::from(partial.number) * self.fundamental,
        )
    }

    /// Cents a partial sits from where the fitted string puts it.
    pub fn misfit(&self, heard: &Partial) -> f64 {
        let fitted = partial(
            self.fundamental,
            self.inharmonicity,
            f64::from(heard.number),
        );
        cents(heard.frequency, fitted)
    }
}

/// A longer look at one string of the top octaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopReading {
    /// Inharmonicity B.
    pub inharmonicity: f64,
    /// Partials it rests on.
    pub partials: usize,
}

/// A point on the line of a stiff string: x = k^2, y = (f / k)^2.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
    pub weight: f64,
}

impl Point {
    pub fn new(k: f64, frequency: f64, weight: f64) -> Point {
        Point {
            x: k * k,
            y: (frequency / k).powi(2),
            weight,
        }
    }
}

/// Sums of a weighted line fit, for its uncertainty.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sums {
    pub s: f64,
    pub sx: f64,
    pub sxx: f64,
    pub det: f64,
}

/// The line `y = a + b x`: the fundamental squared, and B times it.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub a: f64,
    pub b: f64,
    /// Weights left after outliers were turned down.
    pub weights: Vec<f64>,
    pub sums: Option<Sums>,
    /// Spread of the points in cents.
    pub scale: f64,
}

impl Line {
    /// Weighted least squares, re-weighted by Tukey's biweight on the misfit in cents.
    pub fn fit(points: &[Point], rounds: usize) -> Line {
        let mut weights: Vec<f64> = points.iter().map(|p| p.weight).collect();
        let (mut a, mut b, mut scale, mut sums) = (0.0, 0.0, 1.0, None);
        for _ in 0..rounds {
            let (mut s, mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for (p, w) in points.iter().zip(&weights) {
                s += w;
                sx += w * p.x;
                sy += w * p.y;
                sxx += w * p.x * p.x;
                sxy += w * p.x * p.y;
            }
            let det = s * sxx - sx * sx;
            if !(s > 0.0) || det.abs() < 1e-30 * s * sxx {
                (a, b) = (sy / if s == 0.0 { 1.0 } else { s }, 0.0);
            } else {
                b = (s * sxy - sx * sy) / det;
                a = (sy - b * sx) / s;
            }
            if !(a > 0.0) {
                break;
            }
            let misfit: Vec<f64> = points
                .iter()
                .map(|p| 600.0 * (p.y.max(1e-30) / (a + b * p.x).max(1e-30)).log2())
                .collect();
            let middle = upper_median(misfit.iter().map(|r| r.abs()).collect()).unwrap_or(0.0);
            scale = (1.4826 * middle).max(0.6);
            for ((w, p), r) in weights.iter_mut().zip(points).zip(&misfit) {
                let u = r / (4.685 * scale);
                *w = if u.abs() >= 1.0 {
                    0.0
                } else {
                    p.weight * (1.0 - u * u) * (1.0 - u * u)
                };
            }
            sums = Some(Sums { s, sx, sxx, det });
        }
        Line {
            a,
            b,
            weights,
            sums,
            scale,
        }
    }

    /// Points that kept some weight.
    pub fn used(&self) -> usize {
        self.weights.iter().filter(|w| **w > 0.0).count()
    }

    /// The spread in the units of `y`.
    pub fn y_scale(&self) -> f64 {
        self.a * ((self.scale / 600.0).exp2() - 1.0)
    }
}

struct Peak {
    k: f64,
    frequency: f64,
    level: f64,
    point: Point,
}

/// Finds the partials of a strike of `key` that starts at sample `onset`, one by one from a prediction (Hodgkinson et al.
/// 2009), and fits the string. `frequency` and `inharmonicity` are first guesses where known: the engine's reading of the
/// fundamental, and the B of the curve in use.
pub fn read_partials(
    audio: &[f32],
    sample_rate: f64,
    onset: usize,
    key: Key,
    frequency: Option<f64>,
    inharmonicity: Option<f64>,
) -> Option<Reading> {
    let number = f64::from(key.number());
    // skip the hammer, then listen long enough to split close partials
    let skip = round(sample_rate * (0.22 - 0.16 * ((number - 20.0) / 50.0).clamp(0.0, 1.0)));
    let seconds = match key.number() {
        ..=20 => 1.2,
        21..=40 => 0.75,
        41..=60 => 0.42,
        _ => 0.26,
    };
    let len = round(sample_rate * seconds).min(audio.len() as f64 - onset as f64 - skip);
    if !(len >= 0.1 * sample_rate) {
        return None;
    }
    let (skip, len) = (skip as usize, len as usize);
    let size = (len.next_power_of_two() * 2).min(1 << 17);
    let mut power = power_spectrum(&windowed(audio, onset + skip, len), size);
    power.iter_mut().for_each(|p| *p += 1e-30);
    let (bin, bins) = (sample_rate / size as f64, power.len() as i64);
    let at = |i: i64| power[i as usize];
    // local noise: the middle power of a band around a bin
    let noise = |centre: i64, half: i64| {
        let (a, b) = ((centre - half).max(1), (centre + half).min(bins - 1));
        let step = ((b - a) / 120).max(1);
        upper_median((a..=b).step_by(step as usize).map(at).collect()).unwrap_or(1e-30)
    };

    let mut f0 = frequency.unwrap_or_else(|| equal(440.0, key.index()));
    let mut stiffness =
        inharmonicity.unwrap_or_else(|| KeyboardModel::default().inharmonicity(key));
    let highest = (0.45 * sample_rate).min(if key.number() < 30 { 7000.0 } else { 9500.0 });
    let last = (highest / f0).floor().min(48.0) as u32;
    let mut found: Vec<Peak> = Vec::new();
    let mut missed = 0;
    let points = |found: &[Peak]| found.iter().map(|p| p.point).collect::<Vec<_>>();
    for k in (1..=last).map(f64::from) {
        let expected = partial(f0, stiffness, k);
        if expected > highest {
            break;
        }
        // look widely until three partials pin the string down
        let share = if found.len() < 3 {
            0.035
        } else {
            0.009 + 0.0006 * k
        };
        let reach = (expected * share).max(3.0 * bin).min(0.3 * f0);
        let from = (((expected - reach) / bin).floor() as i64).max(2);
        let to = (((expected + reach) / bin).ceil() as i64).min(bins - 3);
        let floor = noise(
            round(expected / bin) as i64,
            (round(0.45 * f0 / bin) as i64).max(8),
        );
        let top = (from..=to).map(at).fold(0.0, f64::max);
        // 10 dB above the noise and within 20 dB of the band's top, so not a sidelobe
        let bar = (floor * 10.0).max(top * 0.01);
        let mut nearest: Option<(f64, i64)> = None;
        for i in from..=to {
            if at(i) > at(i - 1) && at(i) >= at(i + 1) && at(i) > bar {
                let distance = (i as f64 * bin - expected).abs();
                if nearest.is_none_or(|(d, _)| distance < d) {
                    nearest = Some((distance, i));
                }
            }
        }
        let Some((_, i)) = nearest else {
            missed += 1;
            if missed >= 5 && k > 6.0 {
                break;
            }
            continue;
        };
        missed = 0;
        let f = (i as f64 + peak_offset(at(i - 1), at(i), at(i + 1))) * bin;
        let weight = ((db(at(i) / floor) - 10.0) / 30.0).clamp(0.05, 1.0);
        let point = Point::new(k, f, weight);
        found.push(Peak {
            k,
            frequency: f,
            level: db(at(i)),
            point,
        });
        match found.as_slice() {
            [_] => f0 = f / (k * (1.0 + stiffness * k * k).sqrt()),
            [p, q] => {
                let b = two_partials((p.k, p.frequency), (q.k, q.frequency));
                if b > 0.0 && b < 0.05 {
                    stiffness = b;
                }
                f0 = p.frequency / (p.k * (1.0 + stiffness * p.k * p.k).sqrt());
            }
            all => {
                let line = Line::fit(&points(all), 4);
                if line.a > 0.0 {
                    f0 = line.a.sqrt();
                    if line.b > 0.0 {
                        stiffness = line.b / line.a;
                    }
                }
            }
        }
    }
    if found.is_empty() {
        return None;
    }

    let mut ln_sigma = if found.len() == 2 { 1.0 } else { 1.5 };
    let mut used = found.len();
    let line = (found.len() >= 3).then(|| Line::fit(&points(&found), 6));
    if let Some(line) = line.as_ref().filter(|line| line.a > 0.0) {
        f0 = line.a.sqrt();
        stiffness = if line.b > 0.0 { line.b / line.a } else { 1e-6 };
        ln_sigma = match line.sums {
            Some(sums) if line.b > 0.0 && sums.det > 0.0 => {
                let y2 = line.y_scale().powi(2);
                let (vb, va) = (y2 * sums.s / sums.det, y2 * sums.sxx / sums.det);
                (vb / (line.b * line.b) + va / (line.a * line.a))
                    .sqrt()
                    .min(3.0)
            }
            _ => 3.0,
        };
        used = line.used();
    }
    let partials = found
        .iter()
        .enumerate()
        .map(|(i, p)| Partial {
            number: p.k as u32,
            frequency: p.frequency,
            level: p.level,
            used: line.as_ref().is_none_or(|line| line.weights[i] > 0.0),
        })
        .collect();
    Some(Reading {
        key,
        fundamental: f0,
        inharmonicity: stiffness,
        ln_sigma,
        used,
        partials,
        top: None,
    })
}

/// A partial of the top octaves: cents above its harmonic.
struct TopPartial {
    k: f64,
    cents: f64,
    weight: f64,
}

/// Reads a string from C6 up over a longer stretch of its ring, taking each partial at the middle of its energy. With three
/// strings beating, the peak of a short window wanders by a cent or more from strike to strike; the energy's middle does not.
/// Needs a third of a second of sound. Only [`StringFit::LongLook`] uses it.
pub fn read_top(
    audio: &[f32],
    sample_rate: f64,
    onset: usize,
    key: Key,
    frequency: f64,
    inharmonicity: Option<f64>,
) -> Option<TopReading> {
    let number = key.number();
    if number < 64 || !(frequency > 0.0) {
        return None;
    }
    let (start, end) = (0.03, if number >= 83 { 1.2 } else { 0.7 });
    let last = if number >= 76 { 3 } else { 4 };
    let from = onset + round(start * sample_rate) as usize;
    let len = round((end - start) * sample_rate).min(audio.len() as f64 - from as f64);
    if !(len >= 0.3 * sample_rate) {
        return None;
    }
    let len = len as usize;
    let size = (2 * len).next_power_of_two();
    let power = power_spectrum(&windowed(audio, from, len), size);
    let bin = sample_rate / size as f64;
    let half = power.len() as i64;
    let at = |i: i64| power.get(i as usize).copied().unwrap_or(0.0);
    let highest = (0.46 * sample_rate).min(16_000.0);

    let noise = |f: f64| {
        let (a, b) = (f * (-0.09f64).exp2(), f * 0.09f64.exp2());
        let step = (((b - a) / bin / 400.0).floor() as usize).max(1);
        let first = ((a / bin).floor() as i64).max(2);
        let band = (first..half)
            .step_by(step)
            .take_while(|i| (*i as f64) < (half as f64 - 1.0).min(b / bin));
        upper_median(band.map(at).collect())
            .filter(|v| *v != 0.0)
            .unwrap_or(1e-30)
    };
    let middle = |f: f64, floor: f64| {
        let reach = f * 8.0 / 1731.0;
        let first = (((f - reach) / bin).floor() as i64).max(2);
        let (mut sum, mut moment) = (0.0, 0.0);
        for i in first..=((f + reach) / bin).ceil() as i64 {
            let p = (at(i) - 1.4 * floor).max(0.0);
            sum += p;
            moment += p * i as f64;
        }
        (sum > 0.0).then(|| moment / sum * bin)
    };
    // the strongest peak of a band: frequency and dB above the noise
    let find = |low: f64, high: f64| {
        let (mut top, mut best) = (0.0, 0);
        for i in ((low / bin).ceil() as i64).max(2)..=((high / bin).floor() as i64).min(half - 2) {
            let p = at(i);
            if p > top && p >= at(i - 1) && p >= at(i + 1) {
                (top, best) = (p, i);
            }
        }
        if best == 0 {
            return None;
        }
        let mut f = best as f64 * bin;
        let floor = noise(f);
        let snr = db(top / floor);
        if snr < 15.0 {
            return None;
        }
        for _ in 0..4 {
            f = middle(f, floor)?;
        }
        Some((f, snr))
    };
    let weight = |snr: f64| ((snr - 10.0) / 20.0).min(1.0);

    let mut b = inharmonicity.unwrap_or_else(|| KeyboardModel::default().inharmonicity(key));
    let heard = frequency * (1.0 + b).sqrt();
    let (first, snr) = find(heard * ratio(-25.0), heard * ratio(25.0))?;
    let mut found = vec![TopPartial {
        k: 1.0,
        cents: 0.0,
        weight: weight(snr),
    }];
    for k in (2..=last).map(f64::from) {
        let expected = 600.0 * ((1.0 + k * k * b) / (1.0 + b)).log2();
        // a peak at exactly the harmonic is distortion, not the partial, so the search starts above it
        let (low, high) = if found.len() >= 2 {
            (0.72 * expected, 1.35 * expected)
        } else {
            (
                (0.4 * expected).max((0.6 * expected).min(5.0)),
                2.3 * expected + 4.0,
            )
        };
        let harmonic = k * first;
        if harmonic * ratio(low) > highest {
            break;
        }
        let Some((f, snr)) = find(harmonic * ratio(low), (harmonic * ratio(high)).min(highest))
        else {
            continue;
        };
        found.push(TopPartial {
            k,
            cents: cents(f, harmonic),
            weight: weight(snr),
        });
        b = fit_top(&found, b);
    }
    (found.len() >= 2 && b > 1e-5).then_some(TopReading {
        inharmonicity: b,
        partials: found.len(),
    })
}

/// Least squares in cents with the level and B free.
fn fit_top(found: &[TopPartial], start: f64) -> f64 {
    let mut b = start;
    let mut weights: Vec<f64> = found.iter().map(|p| p.weight).collect();
    for _ in 0..25 {
        let (mut s, mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (p, w) in found.iter().zip(&weights) {
            let k2 = p.k * p.k;
            let u = 865.617 * k2 / (1.0 + b * k2);
            let y = p.cents - 600.0 * (1.0 + b * k2).log2();
            s += w;
            sx += w * u;
            sy += w * y;
            sxx += w * u * u;
            sxy += w * u * y;
        }
        let det = s * sxx - sx * sx;
        if !(det > 0.0) {
            return b;
        }
        let d = (s * sxy - sx * sy) / det;
        let a = (sy - d * sx) / s;
        b = (b + d.clamp(-0.5 * b, 0.5 * b)).clamp(1e-6, 0.2);
        if found.len() > 3 {
            let misfit: Vec<f64> = found
                .iter()
                .map(|p| (p.cents - a - 600.0 * (1.0 + b * p.k * p.k).log2()).abs())
                .collect();
            let q = (1.4826 * upper_median(misfit.clone()).unwrap_or(0.0)).max(0.3);
            for ((w, p), r) in weights.iter_mut().zip(found).zip(&misfit) {
                *w = p.weight * if *r > 2.0 * q { 2.0 * q / r } else { 1.0 };
            }
        }
        if d.abs() < 1e-7 * b {
            break;
        }
    }
    b
}

choices! {
    /// How a string's stiffness is worked out from its partials.
    StringFit {
        /// Weighted least squares with outliers turned down.
        WeightedLine: "robust", "Weighted line", "OpenTuner, after Hodgkinson 2009",
            "Uses every partial it heard, trusts the clear ones most and leaves out any that don't fit the string.";
        /// Least absolute deviation.
        StraightLine: "lad", "Straightest line", "Rigaud, David and Daudet 2011",
            "Finds the string that most of the partials agree on, so one or two false ones hardly matter.";
        /// As the first, with [`read_top`] from C6 up.
        LongLook: "long", "Longer listen at the top", "OpenTuner",
            "Like the weighted line, but from C6 up it listens to more of each ring. Repeat strikes of the top strings then agree better.";
        /// Median over pairs of partials.
        PartialPairs: "pairs", "Middle of all pairs", "Hodgkinson 2009, Dixon 2012",
            "Works out the stiffness from every pair of partials and takes the middle answer.";
    }
}

/// Stiffness of one key from all its strikes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StringStiffness {
    /// The key.
    pub key: Key,
    /// Its inharmonicity B: the middle strike.
    pub inharmonicity: f64,
    /// Uncertainty of ln B, as the two-lines fit weighs it.
    pub ln_sigma: f64,
    /// A more careful uncertainty of ln B, for display.
    pub sigma: f64,
    /// Uncertainty of ln B going by how far repeat strikes differ in this part of the piano.
    pub error: f64,
    /// Strikes it rests on.
    pub strikes: usize,
}

const PLAUSIBLE: std::ops::Range<f64> = 1e-6..0.2;

fn plausible(b: f64) -> bool {
    b > PLAUSIBLE.start && b < PLAUSIBLE.end
}

/// B of a strike under the straightest line. The best line passes through two of the points, so every pair is tried.
fn straightest(partials: &[Partial]) -> Option<f64> {
    let points: Vec<Point> = partials
        .iter()
        .map(|p| Point::new(f64::from(p.number), p.frequency, 1.0))
        .collect();
    let mut best: Option<(f64, f64)> = None;
    for (i, p) in points.iter().enumerate() {
        for q in &points[i + 1..] {
            let b = (q.y - p.y) / (q.x - p.x);
            let a = p.y - b * p.x;
            if !(a > 0.0) {
                continue;
            }
            let limit = best.map_or(f64::INFINITY, |(s, _)| s);
            let mut sum = 0.0;
            for r in &points {
                if !(sum < limit) {
                    break;
                }
                let v = a + b * r.x;
                sum += if v > 0.0 {
                    (600.0 * (r.y / v).log2()).abs()
                } else {
                    1e3
                };
            }
            if sum < limit {
                best = Some((sum, b / a));
            }
        }
    }
    best.map(|(_, b)| b)
}

/// Middle B over pairs of partials that aren't close together: soundboard shifts upset those (Ortiz-Berenguer 2004).
fn middle_pair(partials: &[Partial]) -> Option<f64> {
    let mut values = Vec::new();
    for (i, p) in partials.iter().enumerate() {
        for q in &partials[i + 1..] {
            let (j, k) = (f64::from(p.number), f64::from(q.number));
            if k >= 1.5 * j {
                values.push(two_partials((j, p.frequency), (k, q.frequency)));
            }
        }
    }
    values.retain(|b| b.is_finite());
    (values.len() >= 2).then(|| median(values))
}

struct Sample {
    b: f64,
    ln_sigma: f64,
    error: f64,
    is_long: bool,
}

fn sample(reading: &Reading, fit: StringFit) -> Option<Sample> {
    let number = reading.key.number();
    // zero and NaN both mean unknown
    let known = |fallback: f64| {
        if reading.ln_sigma > 0.0 {
            reading.ln_sigma
        } else {
            fallback
        }
    };
    if fit == StringFit::LongLook
        && number >= 64
        && let Some(top) = reading.top
        && plausible(top.inharmonicity)
    {
        let spread =
            if number >= 76 { 0.7 } else { 0.25 } * if top.partials < 3 { 2.0 } else { 1.0 };
        return Some(Sample {
            b: top.inharmonicity,
            ln_sigma: known(0.1).max(0.03),
            error: per_cent(top.inharmonicity) * spread,
            is_long: true,
        });
    }
    if !(reading.inharmonicity > 0.0) || reading.used < 3 {
        return None;
    }
    let refit = match fit {
        _ if reading.partials.len() < 3 => None,
        StringFit::StraightLine => straightest(&reading.partials),
        StringFit::PartialPairs => middle_pair(&reading.partials),
        StringFit::WeightedLine | StringFit::LongLook => None,
    };
    let b = refit
        .filter(|b| plausible(*b))
        .unwrap_or(reading.inharmonicity);
    let spread = match number {
        76.. => 1.2,
        64.. => 0.5,
        52.. => 0.12,
        _ => 0.04,
    };
    Some(Sample {
        b,
        ln_sigma: known(1.0),
        error: (per_cent(b) * spread).max(0.004 + 0.5 * known(0.1)),
        is_long: false,
    })
}

/// Stiffness of every key struck, in the order first struck. Strikes with under three good partials are left out.
pub fn measure(readings: &[Reading], fit: StringFit) -> Vec<StringStiffness> {
    let mut keys: Vec<(Key, Vec<Sample>)> = Vec::new();
    for reading in readings {
        let Some(sample) = sample(reading, fit) else {
            continue;
        };
        match keys.iter_mut().find(|(key, _)| *key == reading.key) {
            Some((_, samples)) => samples.push(sample),
            None => keys.push((reading.key, vec![sample])),
        }
    }
    keys.into_iter()
        .map(|(key, mut samples)| {
            if samples.iter().any(|s| s.is_long) {
                samples.retain(|s| s.is_long);
            }
            let of = |value: fn(&Sample) -> f64| samples.iter().map(value).collect::<Vec<_>>();
            let root = (samples.len() as f64).sqrt();
            let spread = upper_median(of(|s| s.ln_sigma)).unwrap_or(1.0);
            StringStiffness {
                key,
                inharmonicity: upper_median(of(|s| s.b.ln())).unwrap_or(0.0).exp(),
                ln_sigma: (spread / root).max(0.08),
                sigma: (1.5 * spread / root).max(if key.number() > 64 { 0.08 } else { 0.02 }),
                error: (median(of(|s| s.error)) / root).max(0.02),
                strikes: samples.len(),
            }
        })
        .collect()
}
