//! Pitch of whatever is sounding, for the live needle: a periodicity estimate (YIN) with subharmonic checks.

use crate::math::round;
use crate::spectrum::Workspace;
use crate::tone::find_peak;

/// A pitch estimate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pitch {
    /// Frequency in Hz.
    pub frequency: f64,
    /// 1 when the sound is perfectly periodic, 0 when it is not periodic at all.
    pub quality: f64,
}

/// One look at the last moments of sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveFrame {
    /// The pitch heard.
    pub pitch: Pitch,
    /// Level (root mean square, full scale 1).
    pub rms: f64,
}

/// Reads pitches; keeps its buffers between calls.
#[derive(Clone, Debug, Default)]
pub struct PitchReader {
    work: Workspace,
    segment: Vec<f64>,
    decimated: Vec<f64>,
    normalised: Vec<f64>,
}

impl PitchReader {
    /// Pitch and level of `x`, or `None` when it is silent or has no pitch.
    pub fn live_frame(&mut self, x: &[f32], sample_rate: f64) -> Option<LiveFrame> {
        let energy = x.iter().fold(0.0, |s, &v| s + f64::from(v) * f64::from(v));
        let rms = (energy / x.len() as f64).sqrt();
        // not a plain `rms < 2e-4`: an empty buffer gives NaN
        if !(rms >= 2e-4) {
            return None;
        }
        self.pitch(x, sample_rate)
            .map(|pitch| LiveFrame { pitch, rms })
    }

    /// Pitch of `x` between 25 Hz and 4.4 kHz.
    pub fn pitch(&mut self, x: &[f32], sample_rate: f64) -> Option<Pitch> {
        let found = self.two_range(x, sample_rate)?;
        Some(self.lift_subharmonic(x, sample_rate, found))
    }

    /// A low-range pass and a high-range pass, and a choice between them.
    fn two_range(&mut self, x: &[f32], sample_rate: f64) -> Option<Pitch> {
        let low = self.yin(x, sample_rate, 25.0, 1000.0);
        let short = x.len().min(round(sample_rate * 0.06) as usize);
        let high = self.yin(&x[..short], sample_rate, 400.0, 4400.0);
        let Some(high) = high.filter(|h| h.quality >= 0.75) else {
            return low.or(high);
        };
        let Some(low) = low else { return Some(high) };
        let multiple = round(high.frequency / low.frequency);
        if multiple < 2.0 || (high.frequency / low.frequency / multiple - 1.0).abs() > 0.03 {
            return Some(if high.quality > low.quality {
                high
            } else {
                low
            });
        }
        // high is a multiple of low: a real low note has partials between, a subharmonic slip has none
        self.load(x, sample_rate);
        let top = find_peak(&self.segment, sample_rate, high.frequency, 30.0).power;
        let between = (1..multiple.min(6.0) as usize)
            .map(|j| find_peak(&self.segment, sample_rate, j as f64 * low.frequency, 30.0).power)
            .fold(0.0, f64::max);
        Some(if between < top * 0.003 { high } else { low })
    }

    /// If every strong partial sits on a multiple of `m f`, then `f` was a subharmonic slip and the pitch is `m f`.
    fn lift_subharmonic(&mut self, x: &[f32], sample_rate: f64, pitch: Pitch) -> Pitch {
        let count = (5000.0 / pitch.frequency).floor().clamp(1.0, 8.0) as usize;
        if count < 2 {
            return pitch;
        }
        self.load(x, sample_rate);
        let mut powers = [0.0; 9];
        for (j, p) in powers.iter_mut().enumerate().take(count + 1).skip(1) {
            *p = find_peak(&self.segment, sample_rate, j as f64 * pitch.frequency, 30.0).power;
        }
        let top = powers.iter().copied().fold(0.0, f64::max);
        let common = (1..=count).filter(|&j| powers[j] > top * 0.01).fold(0, gcd);
        if common > 1 {
            Pitch {
                frequency: pitch.frequency * common as f64,
                ..pitch
            }
        } else {
            pitch
        }
    }

    /// Windows the first 0.12 s of `x`.
    fn load(&mut self, x: &[f32], sample_rate: f64) {
        let len = x.len().min(round(sample_rate * 0.12) as usize);
        self.work.windowed_into(x, 0, len, &mut self.segment);
    }

    /// YIN over all of `x`, for pitches between `lowest` and `highest`.
    fn yin(&mut self, x: &[f32], sample_rate: f64, lowest: f64, highest: f64) -> Option<Pitch> {
        let mut factor = 1;
        while sample_rate / (factor as f64 * 2.0) > highest * 8.0 && factor < 8 {
            factor *= 2;
        }
        let rate = sample_rate / factor as f64;
        let y = &mut self.decimated;
        y.clear();
        y.extend(
            x.chunks_exact(factor)
                .map(|c| c.iter().fold(0.0, |s, &v| s + f64::from(v)) / factor as f64),
        );
        let max_lag = ((rate / lowest).floor() as usize).min(y.len() / 2);
        let min_lag = ((rate / highest).floor() as usize).max(2);
        let width = y.len() - max_lag;
        if width < 64 {
            return None;
        }
        // cumulative mean normalised difference
        let cm = &mut self.normalised;
        cm.clear();
        cm.push(1.0);
        let mut running = 0.0;
        for lag in 1..=max_lag {
            let d = squared_distance(&y[..width], &y[lag..lag + width]);
            running += d;
            cm.push(if running > 0.0 {
                d * lag as f64 / running
            } else {
                1.0
            });
        }
        let tau = match (min_lag..max_lag).find(|&t| cm[t] < 0.15) {
            Some(mut t) => {
                while t + 1 < max_lag && cm[t + 1] < cm[t] {
                    t += 1;
                }
                t
            }
            None => {
                let least = |a: usize, b: usize| if cm[b] < cm[a] { b } else { a };
                (min_lag..max_lag).reduce(least)?
            }
        };
        let mut lag = tau as f64;
        if tau > 1 && tau < max_lag {
            let (a, b, c) = (cm[tau - 1], cm[tau], cm[tau + 1]);
            let den = a - 2.0 * b + c;
            if den > 0.0 {
                lag += 0.5 * (a - c) / den;
            }
        }
        Some(Pitch {
            frequency: rate / lag,
            quality: (1.0 - cm[tau]).max(0.0),
        })
    }
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn squared_distance(a: &[f64], b: &[f64]) -> f64 {
    const LANES: usize = 8;
    let ((a8, a_rest), (b8, b_rest)) = (a.as_chunks::<LANES>(), b.as_chunks::<LANES>());
    let tail: f64 = a_rest
        .iter()
        .zip(b_rest)
        .map(|(a, b)| (a - b) * (a - b))
        .sum();
    let mut sums = [0.0; LANES];
    for (a, b) in a8.iter().zip(b8) {
        for i in 0..LANES {
            let d = a[i] - b[i];
            sums[i] += d * d;
        }
    }
    sums.iter().sum::<f64>() + tail
}
