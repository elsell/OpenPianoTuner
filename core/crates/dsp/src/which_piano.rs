//! Is this the piano that is loaded? Compares the strings being struck now with the ones saved before.
//!
//! Tension moves both the pitch `f` of a string and its inharmonicity `B`: B goes as 1/T, f as the square root of T. So
//! `B f^2` depends only on the wire and its length, and stays put when a piano drifts, is raised in pitch or is tuned to
//! another A4. Pitch itself is never evidence. One key at a time: how likely is the difference if it is the same string,
//! and how likely if it is a string of some other piano, both with room for a wild reading.

use crate::key::{KEY_COUNT, Key};

/// Seconds without a strike that end a visit.
const PAUSE: f64 = 20.0 * 60.0;
/// Spread of the same key between two pianos of one model, around a steady shift of the scale, and of a wild reading.
const SAME_MODEL: f64 = 0.1;
const AROUND_SHIFT: f64 = 0.12;
const WILD: f64 = 1.2;
/// Evidence (natural log of how many times likelier) needed to warn, and to say it is the same piano.
const WARN_BAR: f64 = 7.0;
const SAME_BAR: f64 = 8.0;
const MIN_KEYS: usize = 5;
const MIN_ODD: usize = 4;
/// Keys up to this one have wound strings.
const LAST_WOUND: i32 = 30;
/// Shares of wild readings considered, with their weights: the true share is not known.
const WILD_SHARES: [(f64, f64); 4] = [(0.04, 0.45), (0.12, 0.3), (0.3, 0.17), (0.5, 0.08)];
/// How another piano may differ, with weights: no relation, the same model, a steady shift of the whole scale (wound and
/// plain strings each their own).
const KINDS: [f64; 3] = [0.45, 0.25, 0.3];
const SHIFTS: usize = 17;

/// Steady shifts considered, with their weights.
fn shift_weights() -> [(f64, f64); SHIFTS] {
    let shifts: [f64; SHIFTS] = std::array::from_fn(|i| (i as f64 - 8.0) * 0.125);
    let weights = shifts.map(|s| normal(s, 0.45));
    let total: f64 = weights.iter().sum();
    std::array::from_fn(|i| (shifts[i], weights[i] / total))
}

/// One strike's inharmonicity reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StringReading {
    /// The key struck.
    pub key: Key,
    /// Inharmonicity B.
    pub inharmonicity: f64,
    /// Fundamental in Hz.
    pub frequency: f64,
    /// Partials the reading rests on.
    pub partials: usize,
    /// Standard deviation of `ln B`, if known.
    pub ln_sigma: Option<f64>,
}

/// `ln(B f^2)` of one key's strings, over its strikes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StringPrint {
    value: f64,
    sigma: f64,
}

/// The strings of a piano as far as they have been struck.
#[derive(Clone, Debug, PartialEq)]
pub struct PianoPrint([Option<StringPrint>; KEY_COUNT]);

/// How far two readings of one string differ, by register.
fn reading_spread(key: i32) -> f64 {
    match key {
        ..=30 => 0.02,
        31..=45 => 0.015,
        46..=57 => 0.03,
        58..=69 => 0.06,
        _ => 0.12,
    }
}

/// How far the same key differs between two pianos: wound strings far more than plain ones.
fn piano_spread(key: i32) -> f64 {
    if key <= LAST_WOUND { 0.6 } else { 0.25 }
}

fn normal(x: f64, sigma: f64) -> f64 {
    (-0.5 * x * x / (sigma * sigma)).exp() / (sigma * 2.5066282746)
}

/// Student's t with three degrees of freedom.
fn student(x: f64, scale: f64) -> f64 {
    let z = x / scale;
    0.3675525969 / (scale * (1.0 + z * z / 3.0).powi(2))
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let m = values.len() / 2;
    if values.len() % 2 == 1 {
        values[m]
    } else {
        (values[m - 1] + values[m]) / 2.0
    }
}

/// Logarithm of a sum, from the logarithms of its terms.
fn log_sum(terms: impl Iterator<Item = f64> + Clone) -> f64 {
    let most = terms.clone().fold(f64::NEG_INFINITY, f64::max);
    most + terms.map(|t| (t - most).exp()).sum::<f64>().ln()
}

impl PianoPrint {
    /// One value per key: the middle of its usable strikes.
    pub fn new<'a>(strikes: impl IntoIterator<Item = &'a StringReading>) -> PianoPrint {
        let mut by_key = vec![(Vec::new(), Vec::new()); KEY_COUNT];
        for s in strikes {
            if s.inharmonicity > 0.0 && s.frequency > 0.0 && s.partials >= 3 {
                let (values, errors) = &mut by_key[s.key.index()];
                values.push(s.inharmonicity.ln() + 2.0 * s.frequency.ln());
                errors.push(s.ln_sigma.filter(|&e| e > 0.0).unwrap_or(0.1).min(0.5));
            }
        }
        let mut print = PianoPrint([None; KEY_COUNT]);
        for (key, (values, errors)) in Key::all().zip(by_key) {
            if !values.is_empty() {
                let strikes = values.len().min(3) as f64;
                let sigma = reading_spread(key.number()).hypot(median(errors)) / strikes.sqrt();
                print.0[key.index()] = Some(StringPrint {
                    value: median(values),
                    sigma,
                });
            }
        }
        print
    }

    /// Compares the strings struck on both.
    pub fn compare(&self, other: &PianoPrint) -> Comparison {
        const N: usize = WILD_SHARES.len();
        let mut same_logs = [0.0; N];
        let mut unrelated_logs = [0.0; N];
        let mut model_logs = [0.0; N];
        let mut shifted_logs = [[[0.0; SHIFTS]; N]; 2];
        let shift_weights = shift_weights();
        let mut keys = Vec::new();
        let (mut odd, mut fitting) = (0, 0);
        for key in Key::all() {
            let (Some(a), Some(b)) = (self.0[key.index()], other.0[key.index()]) else {
                continue;
            };
            let (n, difference) = (key.number(), a.value - b.value);
            if difference.abs() > 2.0 {
                keys.push(KeyDifference {
                    key,
                    difference,
                    evidence: 0.0,
                }); // no two strings differ that much: a misread
                continue;
            }
            let s = reading_spread(n).max(a.sigma.hypot(b.sigma));
            let wild = normal(difference, WILD);
            let same = student(difference, s);
            let unrelated = normal(difference, piano_spread(n).hypot(s));
            let model = normal(difference, SAME_MODEL.hypot(s));
            let shifted =
                shift_weights.map(|(shift, _)| normal(difference - shift, AROUND_SHIFT.hypot(s)));
            for (i, (share, _)) in WILD_SHARES.into_iter().enumerate() {
                let mixed = |p: f64| ((1.0 - share) * p + share * wild).ln();
                same_logs[i] += mixed(same);
                unrelated_logs[i] += mixed(unrelated);
                model_logs[i] += mixed(model);
                for (log, p) in shifted_logs[usize::from(n > LAST_WOUND)][i]
                    .iter_mut()
                    .zip(shifted)
                {
                    *log += mixed(p);
                }
            }
            let evidence = ((0.85 * unrelated + 0.15 * wild) / (0.85 * same + 0.15 * wild)).ln();
            odd += usize::from(evidence > 0.5);
            fitting += usize::from(evidence < -0.5);
            keys.push(KeyDifference {
                key,
                difference,
                evidence,
            });
        }
        let shift_logs: [f64; N] = std::array::from_fn(|i| {
            shifted_logs
                .iter()
                .map(|part| {
                    log_sum(
                        part[i]
                            .iter()
                            .zip(shift_weights.iter())
                            .map(|(log, (_, w))| log + w.ln()),
                    )
                })
                .sum()
        });
        let different = [unrelated_logs, model_logs, shift_logs];
        let evidence = if keys.is_empty() {
            0.0
        } else {
            let other = different.iter().zip(KINDS).flat_map(|(logs, kind)| {
                logs.iter()
                    .zip(WILD_SHARES)
                    .map(move |(log, (_, w))| log + (kind * w).ln())
            });
            log_sum(other)
                - log_sum(
                    same_logs
                        .iter()
                        .zip(WILD_SHARES)
                        .map(|(log, (_, w))| log + w.ln()),
                )
        };
        Comparison {
            evidence,
            odd,
            fitting,
            keys,
        }
    }
}

/// How one key's strings differ between two prints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyDifference {
    /// The key.
    pub key: Key,
    /// Difference of `ln(B f^2)`.
    pub difference: f64,
    /// Above 0 when another piano is likelier.
    pub evidence: f64,
}

/// Two prints compared.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    /// Natural log of how many times likelier another piano is than the same one.
    pub evidence: f64,
    /// Keys that speak for another piano.
    pub odd: usize,
    /// Keys that speak for the same one.
    pub fitting: usize,
    /// Every key struck on both.
    pub keys: Vec<KeyDifference>,
}

impl Comparison {
    /// Another piano, clearly enough to warn.
    pub fn is_different(&self) -> bool {
        self.keys.len() >= MIN_KEYS && self.odd >= MIN_ODD && self.evidence > WARN_BAR
    }

    /// The same piano, clearly enough to say so.
    pub fn is_same(&self) -> bool {
        self.keys.len() >= MIN_KEYS && self.evidence < -SAME_BAR
    }
}

/// What today's strikes say about the piano that is loaded.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadedPiano<V> {
    /// Nothing speaks against it.
    Fits,
    /// This does not look like the loaded piano.
    Other,
    /// It matches one earlier visit, and these visits do not belong with it.
    Mixed(Vec<V>),
}

/// Compares today's strikes with those saved for the loaded piano, together and visit by visit, because one visit's
/// strikes can be another piano's. Also gives the comparison with all of them.
pub fn check_loaded_piano<V: Clone + PartialEq>(
    now: &[StringReading],
    before: &[(V, StringReading)],
) -> (LoadedPiano<V>, Comparison) {
    let print = PianoPrint::new(now);
    let mut visits: Vec<(V, Vec<StringReading>)> = Vec::new();
    for (visit, strike) in before {
        match visits.iter_mut().find(|(v, _)| v == visit) {
            Some((_, strikes)) => strikes.push(*strike),
            None => visits.push((visit.clone(), vec![*strike])),
        }
    }
    let all = print.compare(&PianoPrint::new(before.iter().map(|(_, s)| s)));
    let compared: Vec<(V, Comparison)> = visits
        .into_iter()
        .map(|(v, strikes)| (v, print.compare(&PianoPrint::new(&strikes))))
        .collect();
    let matches_a_visit = compared.iter().any(|(_, c)| c.is_same());
    let odd: Vec<V> = compared
        .into_iter()
        .filter(|(_, c)| c.is_different())
        .map(|(v, _)| v)
        .collect();
    let verdict = if matches_a_visit && !odd.is_empty() {
        LoadedPiano::Mixed(odd)
    } else if !matches_a_visit && !all.is_same() && all.is_different() {
        LoadedPiano::Other
    } else {
        LoadedPiano::Fits
    };
    (verdict, all)
}

/// The piano whose strings these are, if exactly one can be named.
pub fn recognise_piano<P: Clone>(
    now: &[StringReading],
    others: &[(P, Vec<StringReading>)],
) -> Option<P> {
    let print = PianoPrint::new(now);
    let mut same: Vec<(f64, &P)> = others
        .iter()
        .map(|(id, strikes)| (print.compare(&PianoPrint::new(strikes)), id))
        .filter(|(c, _)| c.is_same())
        .map(|(c, id)| (c.evidence, id))
        .collect();
    same.sort_by(|a, b| a.0.total_cmp(&b.0));
    match same[..] {
        [(first, id), (second, _), ..] => (first < second - 5.0).then(|| id.clone()),
        [(_, id)] => Some(id.clone()),
        [] => None,
    }
}

/// Splits strikes into those before and those of the latest run with no pause over 20 minutes. `time` gives a strike's
/// time in seconds.
pub fn split_latest_visit<T>(mut strikes: Vec<T>, time: impl Fn(&T) -> f64) -> (Vec<T>, Vec<T>) {
    strikes.sort_by(|a, b| time(a).total_cmp(&time(b)));
    let start = strikes
        .windows(2)
        .rposition(|pair| time(&pair[1]) - time(&pair[0]) > PAUSE)
        .map_or(0, |i| i + 1);
    let latest = strikes.split_off(start);
    (strikes, latest)
}
