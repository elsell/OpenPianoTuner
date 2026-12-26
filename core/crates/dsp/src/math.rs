//! Small numeric helpers shared by the whole engine.

/// Distance from `b` up to `a` in cents.
pub fn cents(a: f64, b: f64) -> f64 {
    1200.0 * (a / b).log2()
}

/// Frequency ratio of an interval in cents.
pub(crate) fn ratio(cents: f64) -> f64 {
    (cents / 1200.0).exp2()
}

/// Power to decibels, with a floor so silence stays finite.
pub(crate) fn db(power: f64) -> f64 {
    10.0 * (power + 1e-30).log10()
}

/// Nearest integer, halves rounded up (also below zero), which fixes every sample index the models were trained with.
pub(crate) fn round(v: f64) -> f64 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// A time in seconds as a whole number of samples.
pub(crate) fn samples(seconds: f64, sample_rate: f64) -> i64 {
    round(seconds * sample_rate) as i64
}

/// Middle value (the upper one of an even count) of an unsorted list; `None` when empty.
pub(crate) fn upper_median(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mid = values.len() / 2;
    Some(*values.select_nth_unstable_by(mid, f64::total_cmp).1)
}
