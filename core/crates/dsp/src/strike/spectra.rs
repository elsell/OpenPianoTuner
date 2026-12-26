//! The pictures of one strike that every candidate key is measured against.

use crate::math::{db, ratio, samples};
use crate::spectrum::Workspace;

/// How much of the spectrum from before the onset is taken off.
const SUBTRACT: f64 = 1.36;
/// Samples in the short windows either side of the onset.
pub(super) const SHORT: usize = 2048;

/// A frequency band around a centre, as ratios.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reach {
    below: f64,
    above: f64,
}

impl Reach {
    /// This many cents either side.
    pub fn cents(cents: f64) -> Reach {
        Reach {
            below: ratio(-cents),
            above: ratio(cents),
        }
    }
}

/// The strongest bin of a band.
#[derive(Clone, Copy, Debug)]
pub(super) struct BandPeak {
    pub power: f64,
    pub bin: usize,
}

/// Spectra of one strike: 0.25 s windows before the onset and at three moments after it, and short ones around it.
#[derive(Clone, Debug)]
pub(super) struct Spectra {
    pub sample_rate: f64,
    /// Onset, in samples from the start of the segment.
    pub onset: i64,
    /// Samples after the onset.
    pub available: i64,
    pub bin_hz: f64,
    pub before: Option<Vec<f64>>,
    /// From 0.04 s, 0.35 s and 0.85 s after the onset.
    pub early: Vec<f64>,
    pub late: Option<Vec<f64>>,
    pub end: Option<Vec<f64>>,
    /// `early` and `late` with what was already sounding taken off.
    pub new_early: Vec<f64>,
    pub new_late: Option<Vec<f64>>,
    /// Geometric mean of the two: only what is new and lasts.
    pub lasting: Vec<f64>,
    pub floor_early: Vec<f64>,
    pub floor_late: Option<Vec<f64>>,
    pub floor_lasting: Vec<f64>,
    pub short_bin_hz: f64,
    pub just_before: Vec<f64>,
    pub just_after: Vec<f64>,
    /// 0.15 s and 0.25 s after the onset.
    pub soon_after: Vec<Vec<f64>>,
}

impl Spectra {
    pub fn new(work: &mut Workspace, x: &[f32], sample_rate: f64, onset: i64) -> Spectra {
        let at = |seconds: f64| onset + samples(seconds, sample_rate);
        let len = samples(0.25, sample_rate) as usize;
        let size = len.next_power_of_two();
        let bin_hz = sample_rate / size as f64;
        let available = x.len() as i64 - onset;

        let before = (onset >= samples(0.12, sample_rate)).then(|| {
            work.spectrum(
                x,
                onset - len as i64 - samples(0.01, sample_rate),
                len,
                size,
            )
        });
        let early = work.spectrum(x, at(0.04), len, size);
        let late =
            (available >= samples(0.6, sample_rate)).then(|| work.spectrum(x, at(0.35), len, size));
        let end = (available >= samples(1.15, sample_rate))
            .then(|| work.spectrum(x, at(0.85), len, size));

        let subtract = |a: &[f64]| -> Vec<f64> {
            match &before {
                Some(b) => a
                    .iter()
                    .zip(b)
                    .map(|(a, b)| (a - SUBTRACT * b).max(0.0))
                    .collect(),
                None => a.to_vec(),
            }
        };
        let new_early = subtract(&early);
        let new_late = late.as_deref().map(subtract);
        let mean = |a: &[f64], b: &[f64]| -> Vec<f64> {
            a.iter().zip(b).map(|(a, b)| (a * b).sqrt()).collect()
        };
        let lasting = new_late
            .as_ref()
            .map_or_else(|| new_early.clone(), |l| mean(&new_early, l));
        let floor_early = noise_floor(&early, bin_hz);
        let floor_late = late.as_deref().map(|l| noise_floor(l, bin_hz));
        let floor_lasting = mean(&floor_early, floor_late.as_ref().unwrap_or(&floor_early));

        let just_before = work.spectrum(
            x,
            onset - SHORT as i64 - samples(0.005, sample_rate),
            SHORT,
            SHORT,
        );
        let just_after = work.spectrum(x, at(0.01), SHORT, SHORT);
        let soon_after = [0.15, 0.25]
            .map(at)
            .into_iter()
            .filter(|&from| from + SHORT as i64 <= x.len() as i64)
            .map(|from| work.spectrum(x, from, SHORT, SHORT))
            .collect();

        Spectra {
            sample_rate,
            onset,
            available,
            bin_hz,
            before,
            early,
            late,
            end,
            new_early,
            new_late,
            lasting,
            floor_early,
            floor_late,
            floor_lasting,
            short_bin_hz: sample_rate / SHORT as f64,
            just_before,
            just_after,
            soon_after,
        }
    }

    /// First bin at or above a frequency, to the nearest.
    pub fn bin(&self, frequency: f64) -> usize {
        crate::math::round(frequency / self.bin_hz) as usize
    }

    /// Strongest bin of `spectrum` (one of the 0.25 s ones) around a frequency.
    pub fn band(&self, spectrum: &[f64], frequency: f64, reach: Reach) -> BandPeak {
        let first = ((frequency * reach.below / self.bin_hz).floor() as usize).max(1);
        let last =
            ((frequency * reach.above / self.bin_hz).ceil() as usize).min(spectrum.len() - 1);
        let mut peak = BandPeak {
            power: 0.0,
            bin: first,
        };
        for (bin, &power) in spectrum.iter().enumerate().take(last + 1).skip(first) {
            if power > peak.power {
                peak = BandPeak { power, bin };
            }
        }
        peak
    }

    /// How far a band peak of `lasting` stands above the local noise floor, in dB. NaN past the end of the spectrum.
    pub fn snr(&self, peak: BandPeak) -> f64 {
        db(peak.power)
            - self
                .floor_lasting
                .get(peak.bin)
                .map_or(f64::NAN, |&f| db(f))
    }

    /// Interpolated frequency of the peak near `bin`.
    pub fn peak_frequency(&self, spectrum: &[f64], bin: usize) -> f64 {
        let n = spectrum.len();
        let mut top = bin;
        for q in bin.saturating_sub(2).max(1)..=(bin + 2).min(n - 2) {
            if spectrum.get(top).is_some_and(|&t| spectrum[q] > t) {
                top = q;
            }
        }
        if top < 1 || top >= n - 1 {
            return top as f64 * self.bin_hz;
        }
        let [a, b, c] = [spectrum[top - 1], spectrum[top], spectrum[top + 1]].map(db);
        let den = a - 2.0 * b + c;
        let shift = if den < 0.0 {
            (0.5 * (a - c) / den).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        (top as f64 + shift) * self.bin_hz
    }
}

/// Local noise floor: the median of the spectrum about 8 % either side of each bin, interpolated in the logarithm.
fn noise_floor(power: &[f64], bin_hz: f64) -> Vec<f64> {
    let n = power.len();
    let mut anchors: Vec<(f64, f64)> = Vec::new();
    let mut sample = Vec::with_capacity(48);
    let mut i = (crate::math::round(20.0 / bin_hz) as usize).max(4);
    while i < n {
        let half = (crate::math::round(i as f64 * 0.08) as usize).max(6);
        let (a, b) = (i.saturating_sub(half).max(1), (i + half).min(n));
        sample.clear();
        sample.extend(power[a..b].iter().step_by(((b - a) / 24).max(1))); // a sparse sample is plenty for a median
        let median = crate::math::upper_median(&mut sample).unwrap_or(0.0);
        anchors.push((i as f64, (median + 1e-30).ln()));
        i = (i + 1).max(crate::math::round(i as f64 * 1.04) as usize);
    }
    let mut j = 0;
    (0..n)
        .map(|i| {
            let i = i as f64;
            while j + 2 < anchors.len() && anchors[j + 1].0 < i {
                j += 1;
            }
            let (x0, y0) = anchors[j];
            let (x1, y1) = anchors.get(j + 1).copied().unwrap_or((x0 + 1.0, y0));
            let t = ((i - x0) / (x1 - x0)).clamp(0.0, 1.0);
            (y0 + t * (y1 - y0)).exp()
        })
        .collect()
}
