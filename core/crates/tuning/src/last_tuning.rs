//! How a piano was tuned last time, from one sweep taken before any pin is turned.
//!
//! What makes it possible: a temperament repeats every twelve keys and drift does not. Each key's reading is taken as the last
//! tuning (level, stretch, temperament, and the tuner's own slips by note name), plus smooth drift (humidity, strongest just
//! above the wound strings; age; steps), plus scatter with a heavy tail; and every pair of temperament and stretch is weighed
//! against the same drift. No published method exists. The bars were set on simulated pianos only.

use std::f64::consts::{LN_2, PI};

use opentuner_dsp::Key;

use crate::curve::{CurveContext, CurveMethod, curve};
use crate::keyboard::{KeyboardModel, USUAL_BREAK};
use crate::math::{PerKey, cents, equal, median, ratio};
use crate::temperament::Temperament;

/// One key of a sweep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweptKey {
    /// The key.
    pub key: Key,
    /// Its first partial in cents from equal temperament at A4 = 440.
    pub cents: f64,
    /// Standard deviation of the reading, where known.
    pub sigma: Option<f64>,
}

impl SweptKey {
    /// From a nominal fundamental in Hz, as the engine reads it.
    pub fn from_frequency(
        key: Key,
        frequency: f64,
        sigma: Option<f64>,
        model: &KeyboardModel,
    ) -> SweptKey {
        let nominal = cents(frequency, equal(440.0, key.index()));
        let rise = 600.0 * (1.0 + model.inharmonicity(key)).log2();
        SweptKey {
            key,
            cents: nominal + rise,
            sigma,
        }
    }
}

/// Temperaments that a drifted piano can't tell apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TemperamentFamily {
    /// Equal or very close to it.
    Equal,
    /// Mildly unequal.
    Mild,
    /// Strongly unequal.
    Strong,
    /// Meantone.
    Meantone,
}

impl TemperamentFamily {
    /// Every family, from the most even.
    pub const ALL: [TemperamentFamily; 4] = [
        TemperamentFamily::Equal,
        TemperamentFamily::Mild,
        TemperamentFamily::Strong,
        TemperamentFamily::Meantone,
    ];

    /// Short name for saved data; never changes.
    pub fn id(self) -> &'static str {
        match self {
            TemperamentFamily::Equal => "equal",
            TemperamentFamily::Mild => "mild",
            TemperamentFamily::Strong => "strong",
            TemperamentFamily::Meantone => "meantone",
        }
    }

    /// What to call it on screen.
    pub fn title(self) -> &'static str {
        match self {
            TemperamentFamily::Equal => "Equal, or nearly",
            TemperamentFamily::Mild => "Mildly unequal",
            TemperamentFamily::Strong => "Strongly unequal",
            TemperamentFamily::Meantone => "Meantone",
        }
    }

    /// Probability needed to say so, and to say "probably".
    fn bars(self) -> (f64, f64) {
        match self {
            TemperamentFamily::Equal => (0.92, 0.85),
            TemperamentFamily::Mild => (0.97, 0.92),
            TemperamentFamily::Strong => (0.96, 0.85),
            TemperamentFamily::Meantone => (0.9, 0.8),
        }
    }
}

/// A temperament the last tuner may have set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PastTemperament {
    /// One you can also tune to.
    Known(Temperament),
    /// Sixth-comma meantone, which is only looked for here.
    SixthCommaMeantone,
    /// Something else.
    NoneOfThese,
}

impl PastTemperament {
    /// What to call it on screen.
    pub fn title(self) -> &'static str {
        match self {
            PastTemperament::Known(temperament) => temperament.title(),
            PastTemperament::SixthCommaMeantone => "Sixth-comma meantone",
            PastTemperament::NoneOfThese => "None of the known ones",
        }
    }

    /// Its family; `None` for something else.
    pub fn family(self) -> Option<TemperamentFamily> {
        use Temperament::*;
        Some(match self {
            PastTemperament::Known(Equal | Koval13 | Moore) => TemperamentFamily::Equal,
            PastTemperament::Known(Kirnberger3 | Werckmeister3) => TemperamentFamily::Strong,
            PastTemperament::Known(QuarterCommaMeantone) => TemperamentFamily::Meantone,
            PastTemperament::Known(_) => TemperamentFamily::Mild,
            PastTemperament::SixthCommaMeantone => TemperamentFamily::Meantone,
            PastTemperament::NoneOfThese => return None,
        })
    }

    fn all_known() -> impl Iterator<Item = PastTemperament> {
        Temperament::ALL
            .into_iter()
            .map(PastTemperament::Known)
            .chain([PastTemperament::SixthCommaMeantone])
    }

    /// Cents from equal by note name, from A up.
    fn offsets(self) -> [f64; 12] {
        match self {
            PastTemperament::Known(temperament) => {
                let mut octave = Key::all();
                std::array::from_fn(|_| octave.next().map_or(0.0, |key| temperament.offset(key)))
            }
            PastTemperament::SixthCommaMeantone => {
                // fifths from A: up to G♯, down to E♭
                let fifth = 701.955 - 21.506 / 6.0;
                let mut offsets = [0.0; 12];
                for i in -6..=5i32 {
                    let name = (7 * i).rem_euclid(12);
                    let above = f64::from(i) * fifth - 100.0 * f64::from(name);
                    offsets[name as usize] = (above % 1200.0 + 1800.0) % 1200.0 - 600.0;
                }
                offsets
            }
            PastTemperament::NoneOfThese => [0.0; 12],
        }
    }
}

/// Whether the octaves had been stretched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PastStretch {
    /// Set to the same mathematical pitches as any piano, as a plain chromatic tuner does.
    None,
    /// Stretched, as a tuner or a tuning app does it.
    Stretched,
}

/// How the air has changed since the last tuning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Air {
    /// The notes just above the wound strings have gone sharp of the rest.
    Wetter,
    /// They have gone flat of the rest.
    Drier,
}

/// A string out of line with its neighbours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovedString {
    /// The key.
    pub key: Key,
    /// How far out of line, in cents.
    pub cents: f64,
    /// The same in standard deviations.
    pub score: f64,
}

/// Why there is no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LastTuningError {
    /// Every note name is needed in several octaves.
    TooFewKeys {
        /// Keys in the sweep.
        have: usize,
        /// Keys needed.
        needed: usize,
    },
    /// The readings could not be fitted.
    NoFit,
}

/// What a sweep says about the last tuning.
#[derive(Clone, Debug, PartialEq)]
pub struct LastTuning {
    /// Keys it rests on.
    pub keys: usize,
    /// Cents each key has drifted on its own.
    pub scatter: f64,
    /// The keys have drifted too unevenly for any pattern to be trusted.
    pub is_too_uneven: bool,
    /// Cents the middle of the piano is from A440 now.
    pub level: f64,
    /// The same as a pitch of A4, in Hz.
    pub a4_now: f64,
    /// Lowest and highest A4 the last tuner can have used, in Hz, going by how far pianos usually drift.
    pub a4_then: (f64, f64),
    /// The family of temperament, when it can be said outright.
    pub family: Option<TemperamentFamily>,
    /// The same, or a family that can only be called probable.
    pub likely: Option<TemperamentFamily>,
    /// Probability of the likeliest family, or of none of these if that is likelier.
    pub family_probability: f64,
    /// Every family with its probability.
    pub families: Vec<(TemperamentFamily, f64)>,
    /// Probability that it was none of the known temperaments.
    pub none_of_these: f64,
    /// Every temperament with its probability, likeliest first.
    pub temperaments: Vec<(PastTemperament, f64)>,
    /// Families the sweep speaks against.
    pub ruled_out: Vec<TemperamentFamily>,
    /// Whether the octaves were stretched, when it can be said.
    pub stretch: Option<PastStretch>,
    /// Probability that they were not.
    pub plain_probability: f64,
    /// Whether the air is wetter or drier now, when it can be said.
    pub air: Option<Air>,
    /// Size of that change in the middle of the piano, in cents, with its standard deviation.
    pub air_cents: f64,
    /// Standard deviation of `air_cents`.
    pub air_sigma: f64,
    /// Strings that moved on their own, or were tuned another time.
    pub moved: Vec<MovedString>,
}

const KEYS_NEEDED: usize = 40;
/// Scatter in cents past which nothing is said, and past which nothing is even called probable.
const UNEVEN: f64 = 9.0;
const UNEVEN_FOR_LIKELY: f64 = 12.0;
const STRETCH_BAR: f64 = 0.93;
const AIR_SIGMAS: f64 = 3.0;
const AIR_CENTS: f64 = 5.0;
const MOVED_SIGMAS: f64 = 5.0;
const MOVED_CENTS: f64 = 7.0;
/// Where the last A4 can have been against the middle now, in cents.
const A4_RANGE: (f64, f64) = (-17.0, 42.0);
/// Stretches to weigh, as a share of this piano's own, with how likely each is beforehand.
const STRETCHES: [(f64, f64); 4] = [(0.0, 0.4), (0.6, 0.2), (1.0, 0.2), (1.4, 0.2)];
/// Sizes of the tuner's slips by note name, in cents, with how likely each is. Slips repeat in every octave, as a temperament
/// does.
const SLIPS: [(f64, f64); 4] = [(0.6, 0.25), (1.1, 0.35), (1.7, 0.25), (2.4, 0.15)];
/// Freedom of each note name when no temperament is assumed.
const FREE_NAMES: f64 = 7.0;
/// Degrees of freedom of the scatter.
const TAIL: f64 = 3.0;
/// Hypotheses this far behind the leader, in ln, are out of it.
const OUT_OF_IT: f64 = 9.0;

/// Shape of a humidity change over the keys: 1 in the middle, more just above the wound strings, less in bass and top.
fn air_shape(n: i32, plain: i32) -> f64 {
    if n < plain {
        return 0.8;
    }
    let top = if n > 64 {
        1.0 - 0.5 * (f64::from(n - 64) / 20.0).min(1.0)
    } else {
        1.0
    };
    top * (1.0 + 1.4 * (-f64::from(n - plain) / 5.0).exp())
}

/// The top octaves are never set or held as closely.
fn looseness(n: i32) -> f64 {
    if n > 64 {
        1.0 + 1.6 * f64::from(n - 64) / 24.0
    } else {
        1.0
    }
}

/// A lower triangle, or a full matrix, of the swept keys.
type Matrix = Vec<Vec<f64>>;

/// Cholesky factor of a symmetric matrix, from its lower triangle; `None` when it isn't positive definite.
fn factor(mut a: Matrix) -> Option<Matrix> {
    for i in 0..a.len() {
        let (above, rest) = a.split_at_mut(i);
        let row = &mut rest[0];
        for j in 0..i {
            let known = dot(&row[..j], &above[j][..j]);
            row[j] = (row[j] - known) / above[j][j];
        }
        let d = row[i] - dot(&row[..i], &row[..i]);
        if !(d > 0.0) {
            return None;
        }
        row[i] = d.sqrt();
    }
    Some(a)
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Solves `factor x = v`.
fn whiten(factor: &Matrix, v: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = Vec::with_capacity(v.len());
    for (row, v) in factor.iter().zip(v) {
        let known = dot(&row[..x.len()], &x);
        x.push((v - known) / row[x.len()]);
    }
    x
}

/// Inverse of the matrix a factor came from.
fn inverse(factor: &Matrix) -> Matrix {
    let n = factor.len();
    // rows of the inverse of the factor, one per column of it
    let columns: Vec<Vec<f64>> = (0..n)
        .map(|c| {
            let mut x = vec![0.0; n];
            for i in c..n {
                let known = dot(&factor[i][c..i], &x[c..i]);
                x[i] = (if i == c { 1.0 } else { 0.0 } - known) / factor[i][i];
            }
            x
        })
        .collect();
    let mut out = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let v = dot(&columns[i][i..], &columns[j][i..]);
            (out[i][j], out[j][i]) = (v, v);
        }
    }
    out
}

fn half_log_det(factor: &Matrix) -> f64 {
    factor.iter().enumerate().map(|(i, row)| row[i].ln()).sum()
}

fn ln_gamma(z: f64) -> f64 {
    const C: [f64; 8] = [
        676.5203681218851,
        -1259.1392167224028,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507343278686905,
        -0.13857109526572012,
        9.984_369_578_019_572e-6,
        1.5056327351493116e-7,
    ];
    let z = z - 1.0;
    let mut x = 0.999_999_999_999_809_9;
    for (i, c) in C.iter().enumerate() {
        x += c / (z + i as f64 + 1.0);
    }
    let t = z + 7.5;
    0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + x.ln()
}

fn digamma(mut x: f64) -> f64 {
    let mut r = 0.0;
    while x < 6.0 {
        r -= 1.0 / x;
        x += 1.0;
    }
    let f = 1.0 / (x * x);
    r + x.ln() - 0.5 / x - f * (1.0 / 12.0 - f * (1.0 / 120.0 - f / 252.0))
}

/// The swept keys, lowest first.
struct Sweep {
    keys: Vec<Key>,
    /// Standard deviation of each reading.
    sigma: Vec<f64>,
    /// Lowest plain string.
    plain: i32,
}

/// How a set of readings was explained.
struct Explained {
    /// Lower bound on the ln probability of the readings.
    evidence: f64,
    scatter: f64,
    /// Trust in each key: low for wild strings.
    weights: Vec<f64>,
}

impl Sweep {
    fn len(&self) -> usize {
        self.keys.len()
    }

    fn looseness(&self, i: usize) -> f64 {
        looseness(self.keys[i].number())
    }

    fn air(&self) -> Vec<f64> {
        self.keys
            .iter()
            .map(|key| air_shape(key.number(), self.plain))
            .collect()
    }

    /// How the smooth drift ties keys together. `name_freedom`: cents each note name may be off, in every octave alike.
    fn drift(&self, name_freedom: f64) -> Matrix {
        let air = self.air();
        let wide = |n: i32| 1.5 + 9.0 * (f64::from(n - 46).abs() / 42.0).powi(2);
        (0..self.len())
            .map(|i| {
                let mut row = vec![0.0; self.len()];
                for j in 0..=i {
                    let (a, b) = (self.keys[i].number(), self.keys[j].number());
                    let d = f64::from(a - b);
                    let mut v = 1600.0
                        + 25.0 * air[i] * air[j]
                        + wide(a) * wide(b) * (-0.5 * d * d / 225.0).exp()
                        + 4.0 * (-0.5 * d * d / 25.0).exp();
                    v += 0.3 * f64::from(a.min(b)); // small steps anywhere, at the struts
                    if a >= self.plain && b >= self.plain {
                        v += 12.0; // a step at the break
                    }
                    if (a - b) % 12 == 0 {
                        v += name_freedom * name_freedom;
                    }
                    row[j] = v;
                }
                row
            })
            .collect()
    }

    /// Adds each key's own variance: its scatter, shared out by weight, and its reading error.
    fn with_noise(&self, drift: &Matrix, scatter: f64, weights: &[f64]) -> (Matrix, Vec<f64>) {
        let mut a = drift.clone();
        let noise: Vec<f64> = (0..self.len())
            .map(|i| self.own_variance(i, scatter) / weights[i] + self.sigma[i] * self.sigma[i])
            .collect();
        for (i, v) in noise.iter().enumerate() {
            a[i][i] += v;
        }
        (a, noise)
    }

    fn own_variance(&self, i: usize, scatter: f64) -> f64 {
        (scatter * self.looseness(i)).powi(2)
    }

    /// Scatter, noise and what is left of each key once the drift is taken off, with every note name free. Heavy-tailed noise
    /// (4 degrees of freedom) by reweighting.
    fn scatter(&self, y: &[f64]) -> Option<(f64, Vec<f64>, Vec<f64>)> {
        let n = self.len();
        let drift = self.drift(8.0);
        let mut weights = vec![1.0; n];
        let mut scatter = 4.0;
        let (mut noise, mut rest) = (Vec::new(), vec![0.0; n]);
        for _ in 0..14 {
            let (a, own) = self.with_noise(&drift, scatter, &weights);
            noise = own;
            let solved = inverse(&factor(a)?);
            let mut sum = 0.0;
            for i in 0..n {
                let loose = self.looseness(i).powi(2);
                rest[i] = noise[i] * dot(&solved[i], y);
                let variance = (noise[i] - noise[i] * noise[i] * solved[i][i]).max(0.0);
                let square = (rest[i] * rest[i] + variance) / loose;
                weights[i] = 5.0 / (4.0 + square / (scatter * scatter));
                sum += weights[i] * square;
            }
            let before = std::mem::replace(&mut scatter, (sum / n as f64).sqrt().max(0.6));
            if (scatter - before).abs() < 0.01 {
                break;
            }
        }
        Some((scatter, noise, rest))
    }

    /// How well one tuning explains the readings `r`, each with its own trust (variational Student t).
    fn explain(
        &self,
        drift: &Matrix,
        r: &[f64],
        mut scatter: f64,
        weights: &[f64],
        rounds: usize,
        is_scatter_free: bool,
    ) -> Option<Explained> {
        let n = self.len();
        let (half, a) = (TAIL / 2.0, (TAIL + 1.0) / 2.0);
        let mut weights = weights.to_vec();
        let mut evidence = f64::NEG_INFINITY;
        for round in 1..=rounds {
            let (matrix, noise) = self.with_noise(drift, scatter, &weights);
            let factor = factor(matrix)?;
            let solved = inverse(&factor);
            evidence = -half_log_det(&factor);
            let mut squares = vec![0.0; n];
            let mut sum = 0.0;
            for i in 0..n {
                let al = dot(&solved[i], r);
                evidence -= 0.5 * al * r[i];
                let e = noise[i] * al;
                let variance = (noise[i] - noise[i] * noise[i] * solved[i][i]).max(0.0);
                let share = self.own_variance(i, scatter) / weights[i] / noise[i];
                squares[i] = (e * e + variance) * share * share + (1.0 - share) * share * noise[i];
                sum += weights[i] * squares[i] / self.looseness(i).powi(2);
                let b = half + 0.5 * squares[i] / self.own_variance(i, scatter);
                evidence -= (a - half) * digamma(a) - ln_gamma(a)
                    + ln_gamma(half)
                    + half * (b.ln() - half.ln())
                    + a * (half - b) / b;
            }
            if round < rounds {
                for i in 0..n {
                    weights[i] = (TAIL + 1.0) / (TAIL + squares[i] / self.own_variance(i, scatter));
                }
                if is_scatter_free {
                    scatter = (sum / n as f64).sqrt().max(0.6);
                }
            }
        }
        Some(Explained {
            evidence,
            scatter,
            weights,
        })
    }
}

/// A last tuning to weigh: a temperament and a share of this piano's own stretch.
struct Hypothesis {
    temperament: PastTemperament,
    stretch: f64,
    /// ln probability, and then the probability.
    weight: f64,
}

/// Works out how a piano was probably tuned last time. The sweep must come from before any pin was turned; `model` is the
/// stiffness of its strings, and `lowest_plain` the lowest plain string if the tuner gave it.
pub fn last_tuning(
    sweep: &[SweptKey],
    model: &KeyboardModel,
    lowest_plain: Option<Key>,
) -> Result<LastTuning, LastTuningError> {
    let context = CurveContext::new(440.0, &[]);
    let own_stretch = curve(CurveMethod::IntervalWeighted, model, &context).first_partial;
    let plain = lowest_plain
        .or(model.lowest_plain)
        .map_or(USUAL_BREAK, Key::number);
    weigh(sweep, &own_stretch, plain)
}

fn weigh(
    sweep: &[SweptKey],
    own_stretch: &PerKey<f64>,
    plain: i32,
) -> Result<LastTuning, LastTuningError> {
    let mut swept: Vec<&SweptKey> = sweep.iter().filter(|k| k.cents.is_finite()).collect();
    swept.sort_by_key(|k| k.key);
    let n = swept.len();
    if n < KEYS_NEEDED {
        return Err(LastTuningError::TooFewKeys {
            have: n,
            needed: KEYS_NEEDED,
        });
    }
    let sweep = Sweep {
        keys: swept.iter().map(|k| k.key).collect(),
        sigma: swept
            .iter()
            .map(|k| k.sigma.filter(|s| *s > 0.0).unwrap_or(0.5).clamp(0.3, 6.0))
            .collect(),
        plain,
    };
    let stretch = |i: usize| own_stretch[sweep.keys[i].index()];
    let middle: Vec<f64> = (0..n)
        .filter(|i| (37..=61).contains(&sweep.keys[*i].number()))
        .map(|i| swept[i].cents - stretch(i))
        .collect();
    let level = if middle.is_empty() {
        median(swept.iter().map(|k| k.cents).collect())
    } else {
        median(middle)
    };
    // readings about a tuning stretched as this piano would be
    let y: Vec<f64> = (0..n)
        .map(|i| swept[i].cents - level - stretch(i))
        .collect();
    let no_fit = LastTuningError::NoFit;
    let (own_scatter, noise, rest) = sweep.scatter(&y).ok_or(no_fit)?;

    // every temperament and stretch against the same drift
    let free = sweep.drift(FREE_NAMES);
    let base = sweep
        .explain(&free, &y, 4.0, &vec![1.0; n], 14, true)
        .ok_or(no_fit)?;
    let slips = SLIPS.map(|(size, _)| sweep.drift(size));
    let factors = slips
        .each_ref()
        .map(|drift| factor(sweep.with_noise(drift, base.scatter, &base.weights).0));
    let left = |temperament: PastTemperament, share: f64| -> Vec<f64> {
        let offsets = temperament.offsets();
        (0..n)
            .map(|i| y[i] - (share - 1.0) * stretch(i) - offsets[sweep.keys[i].index() % 12])
            .collect()
    };
    struct Contender {
        temperament: PastTemperament,
        stretch: f64,
        slip: usize,
        left: Vec<f64>,
        prior: f64,
        weight: f64,
    }
    let mut contenders = Vec::new();
    for temperament in PastTemperament::all_known() {
        let relatives = PastTemperament::all_known()
            .filter(|t| t.family() == temperament.family())
            .count();
        for (share, stretch_prior) in STRETCHES {
            let left = left(temperament, share);
            for (slip, (_, slip_prior)) in SLIPS.iter().enumerate() {
                let Some(factor) = &factors[slip] else {
                    continue;
                };
                let z = whiten(factor, &left);
                let prior = slip_prior.ln() - (relatives as f64).ln() + stretch_prior.ln();
                let weight = -0.5 * dot(&z, &z) - half_log_det(factor) + prior;
                let left = left.clone();
                contenders.push(Contender {
                    temperament,
                    stretch: share,
                    slip,
                    left,
                    prior,
                    weight,
                });
            }
        }
    }
    // the leaders get weights of their own for wild strings
    let lead = contenders
        .iter()
        .map(|c| c.weight)
        .fold(f64::NEG_INFINITY, f64::max);
    contenders.retain(|c| c.weight >= lead - OUT_OF_IT);
    let mut hypotheses: Vec<Hypothesis> = Vec::new();
    let explain = |drift: &Matrix, left: &[f64]| {
        sweep
            .explain(drift, left, base.scatter, &base.weights, 5, false)
            .map(|e| e.evidence)
    };
    for c in &contenders {
        if let Some(evidence) = explain(&slips[c.slip], &c.left) {
            hypotheses.push(Hypothesis {
                temperament: c.temperament,
                stretch: c.stretch,
                weight: evidence + c.prior,
            });
        }
    }
    for (share, prior) in STRETCHES {
        let temperament = PastTemperament::NoneOfThese;
        if let Some(evidence) = explain(&free, &left(temperament, share)) {
            let weight = evidence + prior.ln() - LN_2;
            hypotheses.push(Hypothesis {
                temperament,
                stretch: share,
                weight,
            });
        }
    }
    let top = hypotheses
        .iter()
        .map(|h| h.weight)
        .fold(f64::NEG_INFINITY, f64::max);
    hypotheses
        .iter_mut()
        .for_each(|h| h.weight = (h.weight - top).exp());
    let total: f64 = hypotheses.iter().map(|h| h.weight).sum();
    hypotheses.iter_mut().for_each(|h| h.weight /= total);
    let probability = |is_it: &dyn Fn(&Hypothesis) -> bool| -> f64 {
        hypotheses
            .iter()
            .filter(|h| is_it(h))
            .map(|h| h.weight)
            .sum()
    };

    let families = TemperamentFamily::ALL.map(|family| {
        (
            family,
            probability(&|h| h.temperament.family() == Some(family)),
        )
    });
    let none_of_these = probability(&|h| h.temperament.family().is_none());
    let mut temperaments: Vec<(PastTemperament, f64)> = PastTemperament::all_known()
        .chain([PastTemperament::NoneOfThese])
        .map(|t| (t, probability(&|h| h.temperament == t)))
        .collect();
    temperaments.sort_by(|a, b| b.1.total_cmp(&a.1));

    let is_too_uneven = base.scatter > UNEVEN;
    let (best, chance) = families
        .into_iter()
        .fold((families[0].0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    let is_known = chance > none_of_these;
    let (bar, likely_bar) = best.bars();
    let family = (is_known && !is_too_uneven && chance >= bar).then_some(best);
    let is_likely = base.scatter <= UNEVEN_FOR_LIKELY && chance >= likely_bar;
    let likely = family.or((is_known && is_likely).then_some(best));
    let plain_probability = probability(&|h| h.stretch == 0.0);
    let stretched = if is_too_uneven {
        None
    } else if plain_probability >= STRETCH_BAR {
        Some(PastStretch::None)
    } else if plain_probability <= 1.0 - STRETCH_BAR {
        Some(PastStretch::Stretched)
    } else {
        None
    };

    // wetter or drier: the part of the drift shaped like a humidity change, given the likeliest tuning
    let likeliest = hypotheses
        .iter()
        .reduce(|a, b| if b.weight > a.weight { b } else { a });
    let likeliest = likeliest.ok_or(no_fit)?;
    let is_other = likeliest.temperament == PastTemperament::NoneOfThese;
    let mut drift = sweep.drift(if is_other { FREE_NAMES } else { 1.4 });
    for (i, v) in noise.iter().enumerate() {
        drift[i][i] += v;
    }
    let drift = factor(drift).ok_or(no_fit)?;
    let left = whiten(&drift, &left(likeliest.temperament, likeliest.stretch));
    let shape = whiten(&drift, &sweep.air());
    let air_cents = 25.0 * dot(&shape, &left);
    let air_sigma = (25.0 - 625.0 * dot(&shape, &shape)).max(0.01).sqrt();
    let has_break = sweep
        .keys
        .iter()
        .any(|key| (plain..=plain + 4).contains(&key.number()));
    let is_clear = air_cents.abs() > AIR_SIGMAS * air_sigma && air_cents.abs() > AIR_CENTS;
    let air = (!is_too_uneven && has_break && is_clear).then_some(if air_cents > 0.0 {
        Air::Wetter
    } else {
        Air::Drier
    });

    let moved = (0..n)
        .filter_map(|i| {
            let loose = sweep.looseness(i);
            let score = rest[i].abs() / f64::hypot(own_scatter * loose, sweep.sigma[i]);
            (score > MOVED_SIGMAS && rest[i].abs() > MOVED_CENTS * loose).then_some(MovedString {
                key: sweep.keys[i],
                cents: rest[i],
                score,
            })
        })
        .collect();
    let a4 = |cents: f64| 440.0 * ratio(level + cents);
    Ok(LastTuning {
        keys: n,
        scatter: base.scatter,
        is_too_uneven,
        level,
        a4_now: a4(0.0),
        a4_then: (a4(A4_RANGE.0), a4(A4_RANGE.1)),
        family,
        likely,
        family_probability: chance.max(none_of_these),
        families: families.to_vec(),
        none_of_these,
        temperaments,
        ruled_out: if is_too_uneven {
            Vec::new()
        } else {
            families
                .iter()
                .filter(|(_, p)| *p < 0.01)
                .map(|(family, _)| *family)
                .collect()
        },
        stretch: stretched,
        plain_probability,
        air,
        air_cents,
        air_sigma,
        moved,
    })
}
