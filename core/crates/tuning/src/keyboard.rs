//! Stiffness of all 88 strings, from the ones that were struck.
//!
//! ln B falls along one line through the wound strings and rises along another through the plain ones (Rigaud, David and
//! Daudet 2013), with a step at the break between them.

use std::f64::consts::LN_2;

use opentuner_dsp::Key;

use crate::choice::choices;
use crate::math::{PerKey, per_cent};
use crate::string::StringStiffness;

/// Stiffness of every string of a piano: two lines with a step at the break, or a value for each string.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardModel {
    /// Level of the wound strings' line (of ln B, at MIDI note 0).
    pub bass_level: f64,
    /// Its slope per key.
    pub bass_slope: f64,
    /// Level of the plain strings' line on a typical piano.
    pub treble_level: f64,
    /// Its slope per key.
    pub treble_slope: f64,
    /// How far this piano's plain strings are above that level. Small pianos are stiffer.
    pub treble_shift: f64,
    /// Step in ln B below `lowest_plain`.
    pub break_step: f64,
    /// The lowest plain string: given by the tuner, or found.
    pub lowest_plain: Option<Key>,
    /// Keys it was fitted to.
    pub measured: usize,
    /// B of each key where the fit gives a list and not two lines.
    pub strings: Option<PerKey<f64>>,
    /// How unsure the B of each key nobody struck is, in cents of partial 2 (0 for a struck key). Only
    /// [`KeyboardFit::FollowReadings`] can tell.
    pub uncertainty: Option<PerKey<f64>>,
}

impl Default for KeyboardModel {
    /// A piano nobody has measured: the average of six pianos, a little stiffer.
    fn default() -> Self {
        KeyboardModel {
            bass_level: -7.0,
            bass_slope: -0.089,
            treble_level: -13.64,
            treble_slope: 0.0926,
            treble_shift: 0.35,
            break_step: 0.0,
            lowest_plain: None,
            measured: 0,
            strings: None,
            uncertainty: None,
        }
    }
}

impl KeyboardModel {
    /// Inharmonicity B of a key.
    pub fn inharmonicity(&self, key: Key) -> f64 {
        if let Some(strings) = &self.strings
            && strings[key.index()] > 0.0
        {
            return strings[key.index()];
        }
        let midi = f64::from(key.number()) + 20.0;
        let bass = (self.bass_level + self.bass_slope * midi).exp();
        let treble = (self.treble_level + self.treble_shift + self.treble_slope * midi).exp();
        (bass + treble)
            * if self.is_wound(key) {
                self.break_step.exp()
            } else {
                1.0
            }
    }

    /// Inharmonicity of all 88 keys.
    pub fn all(&self) -> PerKey<f64> {
        per_key(|key| self.inharmonicity(key))
    }

    /// Below the break, where there is one.
    pub(crate) fn is_wound(&self, key: Key) -> bool {
        self.lowest_plain.is_some_and(|plain| key < plain)
    }
}

/// Where the plain strings start when nobody knows: B2.
pub(crate) const USUAL_BREAK: i32 = 27;

/// A table filled key by key.
pub(crate) fn per_key<T>(mut value: impl FnMut(Key) -> T) -> PerKey<T> {
    let mut keys = Key::all();
    std::array::from_fn(|_| value(keys.next().expect("88 keys")))
}

/// The five numbers of the two-lines model that can be fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Free {
    TrebleShift,
    BassLevel,
    BassSlope,
    TrebleSlope,
    BreakStep,
}

impl Free {
    const ALL: [Free; 5] = [
        Free::BassLevel,
        Free::BassSlope,
        Free::TrebleShift,
        Free::TrebleSlope,
        Free::BreakStep,
    ];

    fn of(self, model: &mut KeyboardModel) -> &mut f64 {
        match self {
            Free::TrebleShift => &mut model.treble_shift,
            Free::BassLevel => &mut model.bass_level,
            Free::BassSlope => &mut model.bass_slope,
            Free::TrebleSlope => &mut model.treble_slope,
            Free::BreakStep => &mut model.break_step,
        }
    }

    /// First step of the search.
    fn step(self) -> f64 {
        match self {
            Free::BassLevel => 0.5,
            Free::BassSlope => 0.01,
            Free::TrebleShift | Free::BreakStep => 0.3,
            Free::TrebleSlope => 0.004,
        }
    }

    /// How far from the typical piano this number usually is.
    fn usual_spread(self) -> f64 {
        match self {
            Free::BassLevel => 1.2,
            Free::BassSlope => 0.03,
            Free::TrebleShift => 1.0,
            Free::TrebleSlope => 0.008,
            Free::BreakStep => 0.6,
        }
    }
}

/// Misfit of the model: Huber residuals in ln B, and weak pulls towards a typical piano so that a few notes are enough.
fn loss(model: &KeyboardModel, strings: &[StringStiffness]) -> f64 {
    let mut sum = 0.0;
    for s in strings {
        let expected = model.inharmonicity(s.key);
        let r = (s.inharmonicity.ln() - expected.ln()) / s.ln_sigma.max(0.12);
        sum += if r.abs() < 1.5 {
            0.5 * r * r
        } else {
            1.5 * r.abs() - 1.125
        };
    }
    let (mut model, mut typical) = (model.clone(), KeyboardModel::default());
    for free in Free::ALL {
        let d = (*free.of(&mut model) - *free.of(&mut typical)) / free.usual_spread();
        sum += 0.5 * d * d;
    }
    sum
}

/// Nelder-Mead search over some of the model's numbers.
fn search(
    start: KeyboardModel,
    free: &[Free],
    strings: &[StringStiffness],
) -> (KeyboardModel, f64) {
    let dim = free.len();
    let model_at = |v: &[f64]| {
        let mut model = start.clone();
        for (free, v) in free.iter().zip(v) {
            *free.of(&mut model) = *v;
        }
        model
    };
    let evaluate = |v: Vec<f64>| {
        let loss = loss(&model_at(&v), strings);
        (loss, v)
    };
    let origin: Vec<f64> = free.iter().map(|f| *f.of(&mut start.clone())).collect();
    let mut simplex = vec![evaluate(origin.clone())];
    for (i, free) in free.iter().enumerate() {
        let mut v = origin.clone();
        v[i] += free.step();
        simplex.push(evaluate(v));
    }
    for _ in 0..220 {
        simplex.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut centre = vec![0.0; dim];
        for (_, v) in &simplex[..dim] {
            for (c, v) in centre.iter_mut().zip(v) {
                *c += v / dim as f64;
            }
        }
        let beyond = |t: f64| -> Vec<f64> {
            centre
                .iter()
                .zip(&simplex[dim].1)
                .map(|(c, v)| c + t * (c - v))
                .collect()
        };
        let reflected = evaluate(beyond(1.0));
        if reflected.0 < simplex[0].0 {
            let expanded = evaluate(beyond(2.0));
            simplex[dim] = if expanded.0 < reflected.0 {
                expanded
            } else {
                reflected
            };
        } else if reflected.0 < simplex[dim - 1].0 {
            simplex[dim] = reflected;
        } else {
            let contracted = evaluate(
                centre
                    .iter()
                    .zip(&simplex[dim].1)
                    .map(|(c, v)| c + 0.5 * (v - c))
                    .collect(),
            );
            if contracted.0 < simplex[dim].0 {
                simplex[dim] = contracted;
            } else {
                let best = simplex[0].1.clone();
                for corner in &mut simplex[1..] {
                    let closer = corner.1.iter().zip(&best).map(|(v, b)| b + 0.5 * (v - b));
                    *corner = evaluate(closer.collect());
                }
            }
        }
        if (simplex[dim].0 - simplex[0].0).abs() < 1e-7 {
            break;
        }
    }
    (model_at(&simplex[0].1), simplex[0].0)
}

fn usable(strings: &[StringStiffness]) -> Vec<StringStiffness> {
    let good = |s: &&StringStiffness| s.inharmonicity > 0.0 && s.inharmonicity.is_finite();
    strings.iter().filter(good).copied().collect()
}

fn two_lines(strings: &[StringStiffness], lowest_plain: Option<Key>) -> KeyboardModel {
    let strings = usable(strings);
    if strings.is_empty() {
        return KeyboardModel::default();
    }
    let bass = strings.iter().filter(|s| s.key.number() <= 30).count();
    let treble = strings.len() - bass;
    let mut free = vec![Free::TrebleShift];
    if bass >= 1 {
        free.push(Free::BassLevel);
    }
    if bass >= 3 {
        free.push(Free::BassSlope);
    }
    if treble >= 5 {
        free.push(Free::TrebleSlope);
    }
    let mut best = search(KeyboardModel::default(), &free, &strings);
    free.push(Free::BreakStep);
    let with_break = |model: &KeyboardModel, plain: Key| {
        let start = KeyboardModel {
            lowest_plain: Some(plain),
            break_step: 0.0,
            ..model.clone()
        };
        search(start, &free, &strings)
    };
    if let Some(plain) = lowest_plain.filter(|key| (2..=52).contains(&key.number())) {
        // the tuner looked: the step sits exactly there
        best = with_break(&best.0, plain);
    } else if bass >= 2 {
        for plain in Key::all().filter(|key| (14..=32).contains(&key.number())) {
            let below = strings.iter().any(|s| s.key < plain);
            let above = strings
                .iter()
                .any(|s| s.key >= plain && s.key.number() <= 40);
            if below && above {
                let tried = with_break(&best.0, plain);
                // a step has to earn its place
                if tried.1 < best.1 - 1.0 {
                    best = tried;
                }
            }
        }
    }
    KeyboardModel {
        measured: strings.len(),
        ..best.0
    }
}

/// Freedom of ln B around the two lines, how many keys it reaches over, and each string's own share.
const SPREAD: f64 = 0.25;
const REACH: f64 = 6.0;
const OWN: f64 = 0.04;
/// A reading further than this from its neighbours, in ln B, is taken for a stray.
const STRAY: f64 = 0.5;
/// An unstruck key known to this many cents of partial 2 can be skipped.
const TRUSTED: f64 = 0.55;

/// A Gaussian process around the two lines, separate on each side of the break, with a heavy tail so that a stray reading
/// pulls little.
fn follow(strings: &[StringStiffness], lowest_plain: Option<Key>) -> KeyboardModel {
    let model = two_lines(strings, lowest_plain);
    let points = usable(strings);
    let n = points.len();
    if n < 4 {
        return model;
    }
    let line = |key: Key| model.inharmonicity(key).ln();
    let kernel = |a: Key, b: Key| {
        if model.is_wound(a) != model.is_wound(b) {
            return 0.0;
        }
        let d = f64::from(a.number() - b.number());
        SPREAD * SPREAD * (-0.5 * d * d / (REACH * REACH)).exp()
    };
    let own = OWN * OWN;
    let error: Vec<f64> = points.iter().map(|s| s.error * s.error).collect();
    let residual: Vec<f64> = points
        .iter()
        .map(|s| s.inharmonicity.ln() - line(s.key))
        .collect();
    let mut weight = vec![1.0; n];
    let mut lower = vec![vec![0.0; n]; n];
    let mut solved = vec![0.0; n];
    for _ in 0..6 {
        for i in 0..n {
            for j in 0..n {
                let noise = if i == j {
                    (own + error[i]) / weight[i]
                } else {
                    0.0
                };
                lower[i][j] = kernel(points[i].key, points[j].key) + noise;
            }
        }
        for j in 0..n {
            for q in 0..j {
                lower[j][j] -= lower[j][q] * lower[j][q];
            }
            lower[j][j] = lower[j][j].sqrt();
            for i in j + 1..n {
                for q in 0..j {
                    lower[i][j] -= lower[i][q] * lower[j][q];
                }
                lower[i][j] /= lower[j][j];
            }
        }
        let z = forward(&lower, &residual);
        for i in (0..n).rev() {
            let known: f64 = z[i];
            solved[i] = (i + 1..n).fold(known, |t, q| t - lower[q][i] * solved[q]) / lower[i][i];
        }
        for i in 0..n {
            let v = own + error[i];
            let e = solved[i] * v / weight[i];
            weight[i] = 5.0 / (4.0 + e * e / v);
        }
    }

    let mut uncertainty = [0.0; opentuner_dsp::KEY_COUNT];
    let stiffness = per_key(|key| {
        let near: Vec<f64> = points.iter().map(|s| kernel(key, s.key)).collect();
        let mut shift = 0.0;
        for (a, b) in near.iter().zip(&solved) {
            shift += a * b;
        }
        if let Some(i) = points.iter().rposition(|s| s.key == key) {
            // a struck key keeps the part of its reading that isn't reading error, unless it is wild
            let d = residual[i] - shift;
            if d.abs() < STRAY {
                let v = own.max(d * d);
                shift += d * v / (v + error[i]);
            }
        } else {
            let known: f64 = forward(&lower, &near)
                .iter()
                .fold(SPREAD * SPREAD, |v, z| v - z * z);
            uncertainty[key.index()] =
                (known.max(0.0) + own).sqrt() / per_cent((line(key) + shift).exp());
        }
        (line(key) + shift).exp()
    });
    KeyboardModel {
        strings: Some(stiffness),
        uncertainty: Some(uncertainty),
        ..model
    }
}

/// Solves `lower x = v`.
fn forward(lower: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = Vec::with_capacity(v.len());
    for (row, v) in lower.iter().zip(v) {
        let t = row.iter().zip(&x).fold(*v, |t, (l, x)| t - l * x);
        x.push(t / row[x.len()]);
    }
    x
}

/// Carpenter's patent (US 6,613,971): measured keys keep their own value, the others follow how fast stiffness doubles
/// between up to five measured keys on each side.
fn each_string(strings: &[StringStiffness], lowest_plain: Option<Key>) -> KeyboardModel {
    let model = two_lines(strings, lowest_plain);
    let mut points = usable(strings);
    points.sort_by_key(|s| s.key);
    if points.len() < 2 {
        return model;
    }
    let ln = |s: &StringStiffness| s.inharmonicity.ln();
    let number = |key: Key| f64::from(key.number());
    let slope = |a: &StringStiffness, b: &StringStiffness| {
        (ln(b) - ln(a)) / (number(b.key) - number(a.key))
    };
    let stiffness = per_key(|key| {
        if let Some(own) = points.iter().rfind(|s| s.key == key) {
            return ln(own).exp();
        }
        let side: Vec<&StringStiffness> = points
            .iter()
            .filter(|s| model.is_wound(s.key) == model.is_wound(key))
            .collect();
        let split = side.partition_point(|s| s.key < key);
        let below = &side[split.saturating_sub(5)..split];
        let above = &side[split..side.len().min(split + 5)];
        let (nearest, slopes) = match (below.last(), above.first()) {
            (None, None) => return model.inharmonicity(key),
            (Some(lo), Some(hi)) => {
                let is_low = key.number() - lo.key.number() <= hi.key.number() - key.number();
                (if is_low { lo } else { hi }, vec![slope(lo, hi)])
            }
            (Some(end), None) | (None, Some(end)) => {
                let others = below.iter().chain(above).filter(|s| s.key != end.key);
                (end, others.map(|s| slope(end, s)).collect())
            }
        };
        let rate = if slopes.is_empty() {
            LN_2 / 8.3
        } else {
            (slopes.iter().sum::<f64>() / slopes.len() as f64).clamp(-0.2, 0.2)
        };
        (ln(nearest) + rate * (number(key) - number(nearest.key))).exp()
    });
    KeyboardModel {
        strings: Some(stiffness),
        ..model
    }
}

choices! {
    /// How stiffness is filled in over the whole keyboard.
    KeyboardFit {
        /// The two lines themselves.
        TwoLines: "rigaud", "Two smooth lines", "Rigaud, David and Daudet 2013",
            "Draws one smooth line through the wound strings and one through the plain strings. Works from a few keys, and one bad reading can't bend it far.";
        /// The two lines, bent towards the readings.
        FollowReadings: "section", "Follow the readings", "OpenTuner",
            "Starts from the two smooth lines, then follows what this piano's own strings show on each side of the break. Best after a full sweep.";
        /// Every measured key as it was read.
        EachString: "doubling", "Each string its own", "Carpenter (Verituner patent)",
            "Every key you struck keeps its own reading, and the rest are filled in from their neighbours. A bad reading stays in, so strike with care.";
    }
}

impl KeyboardFit {
    /// Fits a whole keyboard. `lowest_plain` is the lowest unwound string if the tuner looked; otherwise the break is
    /// searched for. With no strings it gives a typical piano.
    pub fn fit(self, strings: &[StringStiffness], lowest_plain: Option<Key>) -> KeyboardModel {
        match self {
            KeyboardFit::TwoLines => two_lines(strings, lowest_plain),
            KeyboardFit::FollowReadings => follow(strings, lowest_plain),
            KeyboardFit::EachString => each_string(strings, lowest_plain),
        }
    }
}

/// The keys a sweep left out.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SweepGaps {
    /// Their neighbours don't settle them.
    pub worth_striking: Vec<Key>,
    /// Known to within about a cent from their neighbours.
    pub safe_to_skip: Vec<Key>,
}

/// Sorts the keys nobody struck; `None` until twelve keys have a reading.
pub fn sweep_gaps(strings: &[StringStiffness], lowest_plain: Option<Key>) -> Option<SweepGaps> {
    if strings.len() < 12 {
        return None;
    }
    let uncertainty = follow(strings, lowest_plain).uncertainty?;
    let is_struck = |number: i32| strings.iter().any(|s| s.key.number() == number);
    // tested no further than three keys from a struck one on each side
    let is_near = |n: i32| (1..=3).any(|d| is_struck(n - d)) && (1..=3).any(|d| is_struck(n + d));
    let mut gaps = SweepGaps::default();
    for key in Key::all().filter(|key| !is_struck(key.number())) {
        if uncertainty[key.index()] < TRUSTED && is_near(key.number()) {
            gaps.safe_to_skip.push(key);
        } else {
            gaps.worth_striking.push(key);
        }
    }
    Some(gaps)
}
