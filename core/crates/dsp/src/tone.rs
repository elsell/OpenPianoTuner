//! Measuring single tones: power at one frequency, the peak near a guess, and the precise frequency of a partial.

use std::f64::consts::PI;

use crate::math::{ratio, round};

/// Goertzel coefficient of a frequency.
fn coefficient(frequency: f64, sample_rate: f64) -> f64 {
    2.0 * (2.0 * PI * frequency / sample_rate).cos()
}

/// Power of `x` at `N` frequencies in one pass (Goertzel).
pub(crate) fn powers_at<const N: usize>(
    x: &[f64],
    sample_rate: f64,
    frequencies: [f64; N],
) -> [f64; N] {
    let c = frequencies.map(|f| coefficient(f, sample_rate));
    let (mut s1, mut s2) = ([0.0; N], [0.0; N]);
    for &v in x {
        for i in 0..N {
            let s = v + c[i] * s1[i] - s2[i];
            s2[i] = s1[i];
            s1[i] = s;
        }
    }
    std::array::from_fn(|i| (s1[i] * s1[i] + s2[i] * s2[i] - c[i] * s1[i] * s2[i]).max(0.0))
}

/// Power of `x` at one frequency.
pub(crate) fn power_at(x: &[f64], sample_rate: f64, frequency: f64) -> f64 {
    powers_at(x, sample_rate, [frequency])[0]
}

/// Walks `first, first + step, ...` up to `last` and gives the frequency of the largest power seen, with that power.
pub(crate) fn strongest_on_grid(
    x: &[f64],
    sample_rate: f64,
    first: f64,
    last: f64,
    step: f64,
) -> Option<(f64, f64)> {
    const LANES: usize = 8;
    let mut best: Option<(f64, f64)> = None;
    let mut f = first;
    while f <= last {
        let grid: [f64; LANES] = std::array::from_fn(|_| {
            let here = f;
            f += step;
            here
        });
        for (f, p) in grid
            .into_iter()
            .zip(powers_at(x, sample_rate, grid))
            .filter(|(f, _)| *f <= last)
        {
            if best.is_none_or(|(_, top)| p > top) {
                best = Some((f, p));
            }
        }
    }
    best
}

/// A spectral peak.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Peak {
    pub frequency: f64,
    pub power: f64,
}

/// The strongest peak within `reach` cents of `guess` in a windowed segment.
pub(crate) fn find_peak(segment: &[f64], sample_rate: f64, guess: f64, reach: f64) -> Peak {
    let step = sample_rate / segment.len() as f64 / 4.0;
    let top = strongest_on_grid(
        segment,
        sample_rate,
        guess * ratio(-reach),
        guess * ratio(reach),
        step,
    )
    .map_or(guess, |b| b.0);
    // Sixteen steps of a section search, two at a time: both outcomes of the first are measured in the same pass.
    let (mut a, mut b) = (top - step, top + step);
    let split = |a: f64, b: f64| (a + (b - a) * 0.382, a + (b - a) * 0.618);
    for _ in 0..8 {
        let (m1, m2) = split(a, b);
        let ((left1, left2), (right1, right2)) = (split(a, m2), split(m1, b));
        let p = powers_at(segment, sample_rate, [m1, m2, left1, left2, right1, right2]);
        (a, b) = match (p[0] > p[1], p[2] > p[3], p[4] > p[5]) {
            (true, true, _) => (a, left2),
            (true, false, _) => (left1, m2),
            (false, _, true) => (m1, right2),
            (false, _, false) => (right1, b),
        };
    }
    let frequency = (a + b) / 2.0;
    Peak {
        frequency,
        power: power_at(segment, sample_rate, frequency),
    }
}

/// Precise frequency of one partial over a stretch of sound.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlopeReading {
    pub frequency: f64,
    /// The same reading on the first and second half (halves by weight): how far they differ gives the uncertainty.
    pub first_half: f64,
    pub second_half: f64,
    /// Total power weight.
    pub weight: f64,
}

impl SlopeReading {
    /// Standard deviation of the reading in cents: with this scale and floor 95 % of real repeat strikes fall within two.
    pub fn sigma(&self) -> f64 {
        (1.25 * crate::math::cents(self.first_half, self.second_half).abs() / 2.0).hypot(0.1)
    }
}

/// Reads a partial's power-weighted mean frequency.
///
/// The partial is demodulated in short Hann frames, long enough to separate it from its neighbours and short enough to
/// keep every string of the unison in band. The phase advance between frames, weighted by their power, gives
/// `sum(A_i^2 f_i) / sum(A_i^2)` over the strings, so a beating unison reads the same whatever its beat phase.
#[derive(Clone, Debug, Default)]
pub(crate) struct SlopeReader {
    window: Vec<f64>,
    cos: Vec<f64>,
    sin: Vec<f64>,
    /// Demodulated frames.
    frames: Vec<(f64, f64)>,
    /// Phase advance (beyond the demodulator's own) and weight of each frame step.
    steps: Vec<(f64, f64)>,
}

/// Seconds of one analysis frame for a string of this fundamental.
pub(crate) fn frame_seconds(fundamental: f64) -> f64 {
    (6.0 / fundamental).clamp(0.045, 0.25)
}

fn frame_and_hop(sample_rate: f64, fundamental: f64) -> (usize, usize) {
    let frame = (round(frame_seconds(fundamental) * sample_rate) as usize).max(256);
    (frame, (frame / 4).max(32))
}

/// Dot products of `x` with two weight vectors.
fn dot_pair(x: &[f32], a: &[f64], b: &[f64]) -> (f64, f64) {
    const LANES: usize = 8;
    let (mut sum_a, mut sum_b) = ([0.0f64; LANES], [0.0f64; LANES]);
    let ((xs, x_rest), (a8, a_rest), (b8, b_rest)) = (
        x.as_chunks::<LANES>(),
        a.as_chunks::<LANES>(),
        b.as_chunks::<LANES>(),
    );
    let (mut tail_a, mut tail_b) = (0.0, 0.0);
    for ((&v, a), b) in x_rest.iter().zip(a_rest).zip(b_rest) {
        tail_a += f64::from(v) * a;
        tail_b += f64::from(v) * b;
    }
    for ((x, a), b) in xs.iter().zip(a8).zip(b8) {
        for i in 0..LANES {
            let v = f64::from(x[i]);
            sum_a[i] += v * a[i];
            sum_b[i] += v * b[i];
        }
    }
    (
        sum_a.iter().sum::<f64>() + tail_a,
        sum_b.iter().sum::<f64>() + tail_b,
    )
}

impl SlopeReader {
    /// Demodulates `x` at `frequency` and fills `steps`.
    fn demodulate(
        &mut self,
        x: &[f32],
        sample_rate: f64,
        frequency: f64,
        frame: usize,
        hop: usize,
    ) {
        if self.window.len() != frame {
            self.window = (0..frame)
                .map(|i| 0.5 - 0.5 * (2.0 * PI * (i as f64 + 0.5) / frame as f64).cos())
                .collect();
        }
        let omega = 2.0 * PI * frequency / sample_rate;
        self.cos.clear();
        self.sin.clear();
        for (i, w) in self.window.iter().enumerate() {
            let (s, c) = (omega * i as f64).sin_cos();
            self.cos.push(w * c);
            self.sin.push(-w * s);
        }
        self.frames.clear();
        self.frames.extend(
            x.windows(frame)
                .step_by(hop)
                .map(|part| dot_pair(part, &self.cos, &self.sin)),
        );
        let advance = omega * hop as f64;
        self.steps.clear();
        self.steps.extend(self.frames.windows(2).map(|z| {
            let ((r0, i0), (r1, i1)) = (z[0], z[1]);
            let (re, im) = (r1 * r0 + i1 * i0, i1 * r0 - r1 * i0);
            let turn = im.atan2(re) - advance;
            (
                turn - 2.0 * PI * round(turn / (2.0 * PI)),
                (re * re + im * im).sqrt(),
            )
        }));
    }

    /// Frequency of the partial near `guess` over all of `x`, for a string of this fundamental.
    pub fn read(
        &mut self,
        x: &[f32],
        sample_rate: f64,
        guess: f64,
        fundamental: f64,
    ) -> Option<SlopeReading> {
        let (frame, hop) = frame_and_hop(sample_rate, fundamental);
        if x.len() < frame + 2 * hop {
            return None;
        }
        let mut centre = guess;
        for pass in 0..2 {
            self.demodulate(x, sample_rate, centre, frame, hop);
            if self.frames.len() < 3 {
                return None;
            }
            let weight = self.steps.iter().fold(0.0, |sum, (_, w)| sum + w);
            // not a plain `weight <= 0.0`: NaN must stop here too
            if !(weight > 0.0) {
                return None;
            }
            let (mut all, mut first, mut first_weight, mut in_first) = (0.0, 0.0, 0.0, true);
            for (turn, w) in &self.steps {
                all += w * turn;
                if in_first {
                    first += w * turn;
                    first_weight += w;
                    in_first = first_weight < weight / 2.0;
                }
            }
            let to_hz = sample_rate / (2.0 * PI * hop as f64);
            let frequency = centre + to_hz * all / weight;
            let first_half = centre + to_hz * first / first_weight;
            let rest = weight - first_weight;
            let second_half = if rest > 0.0 {
                centre + to_hz * (all - first) / rest
            } else {
                first_half
            };
            if pass == 1 || (frequency - centre).abs() < 0.02 * fundamental / 6.0 {
                return Some(SlopeReading {
                    frequency,
                    first_half,
                    second_half,
                    weight,
                });
            }
            centre = frequency;
        }
        None
    }

    /// The reading, plus its wobble: weighted RMS in cents of the frame-to-frame frequency about a straight line. A pin
    /// turn moves the frequency along a line; a beat null swings it up and down, so a large wobble marks a rough reading.
    pub fn read_with_wobble(
        &mut self,
        x: &[f32],
        sample_rate: f64,
        guess: f64,
        fundamental: f64,
    ) -> Option<(SlopeReading, f64)> {
        let reading = self.read(x, sample_rate, guess, fundamental)?;
        let (frame, hop) = frame_and_hop(sample_rate, fundamental);
        self.demodulate(x, sample_rate, reading.frequency, frame, hop);
        if self.steps.len() < 3 {
            return Some((reading, 0.0));
        }
        let to_cents = 1200.0 / std::f64::consts::LN_2 * (sample_rate / (2.0 * PI * hop as f64))
            / reading.frequency;
        let (mut w, mut wx, mut wy, mut wxx, mut wxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (m, (turn, weight)) in self.steps.iter().enumerate() {
            let (m, y) = (m as f64, turn * to_cents);
            w += weight;
            wx += weight * m;
            wy += weight * y;
            wxx += weight * m * m;
            wxy += weight * m * y;
        }
        let den = w * wxx - wx * wx;
        let slope = if den > 0.0 {
            (w * wxy - wx * wy) / den
        } else {
            0.0
        };
        let level = (wy - slope * wx) / w;
        let error = self
            .steps
            .iter()
            .enumerate()
            .fold(0.0, |sum, (m, (turn, weight))| {
                let off = turn * to_cents - (level + slope * m as f64);
                sum + weight * off * off
            });
        Some((reading, (error / w).sqrt()))
    }
}
