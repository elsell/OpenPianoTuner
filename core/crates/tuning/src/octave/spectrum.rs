//! One long spectrum and the peaks in it.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::math::{db, peak_offset, power_spectrum, upper_median, windowed};

/// dB above the local noise for a peak, and below the strongest of its band.
const CLEAR: f64 = 10.0;
const BELOW_TOP: f64 = 25.0;

/// Power spectrum of up to a second of sound.
pub(super) struct Spectrum {
    pub power: Vec<f64>,
    /// Hz per bin.
    pub bin: f64,
    /// Local noise by block of 16 bins.
    noise: RefCell<HashMap<i64, f64>>,
}

/// A peak of the spectrum.
#[derive(Clone, Copy, Debug)]
pub(super) struct Peak {
    pub frequency: f64,
    pub bin: i64,
    /// In dB.
    pub level: f64,
    /// dB above the local noise.
    pub snr: f64,
}

/// Bins to leave out: closer than `reach` to `bin`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hole {
    pub bin: i64,
    pub reach: i64,
}

impl Hole {
    pub fn covers(&self, i: i64) -> bool {
        (i - self.bin).abs() < self.reach
    }
}

impl Spectrum {
    pub fn new(audio: &[f32], sample_rate: f64, from: usize, to: usize) -> Spectrum {
        let len = to - from;
        let size = (len.next_power_of_two() * 2).min(1 << 18);
        let mut power = power_spectrum(&windowed(audio, from, len), size);
        power.iter_mut().for_each(|p| *p += 1e-30);
        Spectrum {
            power,
            bin: sample_rate / size as f64,
            noise: RefCell::default(),
        }
    }

    pub fn at(&self, i: i64) -> f64 {
        self.power[i as usize]
    }

    fn last(&self) -> i64 {
        self.power.len() as i64 - 1
    }

    /// Middle power of a band about 60 Hz wide around a bin.
    pub fn noise(&self, i: i64) -> f64 {
        let block = i >> 4;
        *self.noise.borrow_mut().entry(block).or_insert_with(|| {
            let half = (crate::math::round(30.0 / self.bin) as i64).max(16);
            let centre = block * 16 + 8;
            let (a, b) = ((centre - half).max(1), (centre + half).min(self.last()));
            let step = ((b - a) / 160).max(1) as usize;
            upper_median((a..=b).step_by(step).map(|i| self.at(i)).collect()).unwrap_or(1e-30)
        })
    }

    pub fn is_peak(&self, i: i64) -> bool {
        self.at(i) > self.at(i - 1) && self.at(i) >= self.at(i + 1)
    }

    pub fn peak(&self, i: i64) -> Peak {
        let offset = peak_offset(self.at(i - 1), self.at(i), self.at(i + 1));
        Peak {
            frequency: (i as f64 + offset) * self.bin,
            bin: i,
            level: db(self.at(i)),
            snr: db(self.at(i) / self.noise(i)),
        }
    }

    /// Bins of a band in Hz, clear of the ends.
    pub fn band(&self, low: f64, high: f64) -> std::ops::RangeInclusive<i64> {
        let first = ((low / self.bin).floor() as i64).max(2);
        first..=((high / self.bin).ceil() as i64).min(self.last() - 2)
    }

    /// Peaks of a band outside the holes, no more than 25 dB below its strongest.
    pub fn peaks(&self, low: f64, high: f64, holes: &[Hole]) -> Vec<Peak> {
        let is_open = |i: &i64| !holes.iter().any(|hole| hole.covers(*i));
        let top = self
            .band(low, high)
            .filter(is_open)
            .map(|i| self.at(i))
            .fold(0.0, f64::max);
        let bar = top * 10f64.powf(-BELOW_TOP / 10.0);
        self.band(low, high)
            .filter(|i| self.is_peak(*i) && self.at(*i) >= bar && is_open(i))
            .map(|i| self.peak(i))
            .collect()
    }

    /// The clear peak of a band nearest to a frequency.
    pub fn nearest(&self, low: f64, high: f64, to: f64) -> Option<Peak> {
        self.least(low, high, &[], |p| (p.frequency - to).abs())
    }

    /// The strongest clear peak of a band.
    pub fn strongest(&self, low: f64, high: f64, holes: &[Hole]) -> Option<Peak> {
        self.least(low, high, holes, |p| -self.at(p.bin))
    }

    fn least(
        &self,
        low: f64,
        high: f64,
        holes: &[Hole],
        cost: impl Fn(&Peak) -> f64,
    ) -> Option<Peak> {
        let clear = self
            .peaks(low, high, holes)
            .into_iter()
            .filter(|p| !(p.snr < CLEAR));
        clear.min_by(|a, b| cost(a).total_cmp(&cost(b)))
    }

    /// The strongest bin within `reach` Hz of a frequency, peak or not.
    pub fn level(&self, frequency: f64, reach: f64) -> Peak {
        let first = (((frequency - reach) / self.bin).floor() as i64).max(1);
        let last = (((frequency + reach) / self.bin).ceil() as i64).min(self.last());
        let (mut top, mut bin) = (0.0, first);
        for i in first..=last {
            if self.at(i) > top {
                (top, bin) = (self.at(i), i);
            }
        }
        Peak {
            frequency: bin as f64 * self.bin,
            bin,
            level: db(top),
            snr: db(top / if first <= last { self.noise(bin) } else { 1.0 }),
        }
    }
}
