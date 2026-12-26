//! The beat wave: the last three seconds of one partial, band-passed, as a scrolling envelope.

use std::f64::consts::PI;

use crate::math::samples;

/// Columns of the picture, 10 ms each.
pub const WAVE_COLUMNS: usize = 300;

/// Band-pass filter around one partial.
#[derive(Clone, Copy, Debug)]
struct BandPass {
    b0: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl BandPass {
    fn new(sample_rate: f64, frequency: f64) -> BandPass {
        let q = (frequency / 12.0).clamp(4.0, 30.0);
        let w = 2.0 * PI * frequency.min(0.45 * sample_rate) / sample_rate;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        BandPass {
            b0: alpha / a0,
            b2: -alpha / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn step(&mut self, v: f64) -> f64 {
        let y = self.b0 * v + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = self.b2 * v - self.a2 * y;
        y
    }
}

/// Lowest and highest value of the wave in one column.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaveColumn {
    /// Lowest value.
    pub min: f32,
    /// Highest value.
    pub max: f32,
}

/// Filters sound as it comes in and keeps its envelope. The raw sound is kept too, so that a change of partial redraws
/// the whole picture at once.
#[derive(Clone, Debug)]
pub struct BeatWave {
    sample_rate: f64,
    frequency: f64,
    filter: BandPass,
    raw: Vec<f32>,
    write: usize,
    filled: usize,
    hop: usize,
    columns: Vec<WaveColumn>,
    next: usize,
    in_column: usize,
    min: f64,
    max: f64,
}

impl BeatWave {
    /// A wave of the partial at `frequency`.
    pub fn new(sample_rate: f64, frequency: f64) -> BeatWave {
        BeatWave {
            sample_rate,
            frequency,
            filter: BandPass::new(sample_rate, frequency),
            raw: vec![0.0; samples(3.5, sample_rate) as usize],
            write: 0,
            filled: 0,
            hop: samples(0.01, sample_rate) as usize,
            columns: vec![WaveColumn::default(); WAVE_COLUMNS],
            next: 0,
            in_column: 0,
            min: 0.0,
            max: 0.0,
        }
    }

    /// Frequency of the partial shown.
    pub fn frequency(&self) -> f64 {
        self.frequency
    }

    /// The columns, oldest first.
    pub fn columns(&self) -> impl Iterator<Item = WaveColumn> {
        self.columns[self.next..]
            .iter()
            .chain(&self.columns[..self.next])
            .copied()
    }

    /// Takes in sound.
    pub fn push(&mut self, chunk: &[f32]) {
        for &v in chunk {
            self.raw[self.write] = v;
            self.write = (self.write + 1) % self.raw.len();
            self.filled = (self.filled + 1).min(self.raw.len());
            self.filter_in(v);
        }
    }

    /// Shows another partial, redrawn from the sound kept.
    pub fn set_frequency(&mut self, frequency: f64) {
        self.frequency = frequency;
        self.filter = BandPass::new(self.sample_rate, frequency);
        self.columns.fill(WaveColumn::default());
        (self.next, self.in_column, self.min, self.max) = (0, 0, 0.0, 0.0);
        let len = self.raw.len();
        let start = self.write + len - self.filled;
        for i in 0..self.filled {
            self.filter_in(self.raw[(start + i) % len]);
        }
    }

    fn filter_in(&mut self, v: f32) {
        let y = self.filter.step(f64::from(v));
        self.min = self.min.min(y);
        self.max = self.max.max(y);
        self.in_column += 1;
        if self.in_column >= self.hop {
            self.columns[self.next] = WaveColumn {
                min: self.min as f32,
                max: self.max as f32,
            };
            self.next = (self.next + 1) % WAVE_COLUMNS;
            (self.in_column, self.min, self.max) = (0, 0.0, 0.0);
        }
    }
}
