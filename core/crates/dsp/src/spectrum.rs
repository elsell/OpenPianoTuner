//! Windows and power spectra, with every table computed once.

use std::f64::consts::PI;

/// Power spectrum of a real signal of a fixed power-of-two length, through one complex transform of half that length.
#[derive(Clone, Debug)]
pub(crate) struct RealFft {
    /// Half the signal length: the size of the complex transform and the number of bins returned.
    half: usize,
    swaps: Vec<(u32, u32)>,
    /// Twiddles of each butterfly stage, one stage after another.
    stage_re: Vec<f64>,
    stage_im: Vec<f64>,
    /// Twiddles that untangle the two interleaved halves.
    split: Vec<(f64, f64)>,
    re: Vec<f64>,
    im: Vec<f64>,
}

impl RealFft {
    pub fn new(len: usize) -> RealFft {
        assert!(len.is_power_of_two() && len >= 4);
        let half = len / 2;
        let bits = half.trailing_zeros();
        let swaps = (0..half as u32)
            .map(|i| (i, i.reverse_bits() >> (32 - bits)))
            .filter(|(i, j)| i < j)
            .collect();
        let (mut stage_re, mut stage_im) = (Vec::with_capacity(half), Vec::with_capacity(half));
        let mut wing = 1;
        while wing < half {
            for j in 0..wing {
                let a = -PI * j as f64 / wing as f64;
                stage_re.push(a.cos());
                stage_im.push(a.sin());
            }
            wing *= 2;
        }
        let split = (0..half)
            .map(|k| -2.0 * PI * k as f64 / len as f64)
            .map(|a| (a.cos(), a.sin()))
            .collect();
        RealFft {
            half,
            swaps,
            stage_re,
            stage_im,
            split,
            re: vec![0.0; half],
            im: vec![0.0; half],
        }
    }

    pub fn len(&self) -> usize {
        2 * self.half
    }

    /// Writes the power of bins `0..len/2` of `signal` (missing samples count as zero) into `power`.
    pub fn power(&mut self, signal: impl Iterator<Item = f64>, power: &mut Vec<f64>) {
        let mut signal = signal.chain(std::iter::repeat(0.0));
        for (re, im) in self.re.iter_mut().zip(&mut self.im) {
            *re = signal.next().unwrap_or(0.0);
            *im = signal.next().unwrap_or(0.0);
        }
        self.transform();
        let (re, im, n) = (&self.re, &self.im, self.half);
        power.clear();
        power.extend(self.split.iter().enumerate().map(|(k, &(c, s))| {
            let m = (n - k) % n;
            let (even_re, even_im) = (0.5 * (re[k] + re[m]), 0.5 * (im[k] - im[m]));
            let (odd_re, odd_im) = (0.5 * (im[k] + im[m]), 0.5 * (re[m] - re[k]));
            let r = even_re + (odd_re * c - odd_im * s);
            let i = even_im + (odd_re * s + odd_im * c);
            r * r + i * i
        }));
    }

    fn transform(&mut self) {
        for &(i, j) in &self.swaps {
            self.re.swap(i as usize, j as usize);
            self.im.swap(i as usize, j as usize);
        }
        let mut wing = 1;
        while wing < self.half {
            let (cos, sin) = (
                &self.stage_re[wing - 1..2 * wing - 1],
                &self.stage_im[wing - 1..2 * wing - 1],
            );
            for (re, im) in self
                .re
                .chunks_exact_mut(2 * wing)
                .zip(self.im.chunks_exact_mut(2 * wing))
            {
                let (re_a, re_b) = re.split_at_mut(wing);
                let (im_a, im_b) = im.split_at_mut(wing);
                for ((((ra, rb), ia), ib), (c, s)) in re_a
                    .iter_mut()
                    .zip(re_b)
                    .zip(im_a)
                    .zip(im_b)
                    .zip(cos.iter().zip(sin))
                {
                    let tr = *rb * c - *ib * s;
                    let ti = *rb * s + *ib * c;
                    *rb = *ra - tr;
                    *ib = *ia - ti;
                    *ra += tr;
                    *ia += ti;
                }
            }
            wing *= 2;
        }
    }
}

/// Hann windows by length. Holds the few most recently used ones.
#[derive(Clone, Debug, Default)]
struct WindowCache {
    windows: Vec<Vec<f64>>,
}

impl WindowCache {
    const KEEP: usize = 12;

    fn get(&mut self, len: usize) -> &[f64] {
        match self.windows.iter().position(|w| w.len() == len) {
            Some(i) => self.windows[..=i].rotate_right(1),
            None => {
                self.windows.truncate(Self::KEEP - 1);
                self.windows.insert(0, hann(len));
            }
        }
        &self.windows[0]
    }
}

/// Symmetric Hann window (zero at both ends).
pub(crate) fn hann(len: usize) -> Vec<f64> {
    (0..len)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (len as f64 - 1.0)).cos())
        .collect()
}

/// Tables shared by everything that looks at a stretch of sound.
#[derive(Clone, Debug, Default)]
pub(crate) struct Workspace {
    windows: WindowCache,
    ffts: Vec<RealFft>,
    segment: Vec<f64>,
}

impl Workspace {
    /// Copies `len` samples from `from` on (zero outside the sound) into `out`, Hann windowed.
    pub fn windowed_into(&mut self, x: &[f32], from: i64, len: usize, out: &mut Vec<f64>) {
        let lead = (-from).clamp(0, len as i64) as usize;
        let sound = x.get(from.max(0) as usize..).unwrap_or(&[]);
        out.clear();
        out.resize(lead, 0.0);
        out.extend(
            sound
                .iter()
                .zip(&self.windows.get(len)[lead..])
                .map(|(&v, w)| f64::from(v) * w),
        );
        out.resize(len, 0.0);
    }

    /// Like [`Self::windowed_into`], in a new buffer.
    pub fn windowed(&mut self, x: &[f32], from: i64, len: usize) -> Vec<f64> {
        let mut out = Vec::with_capacity(len);
        self.windowed_into(x, from, len, &mut out);
        out
    }

    /// Power spectrum of `len` Hann-windowed samples from `from` on, zero padded to `size`.
    pub fn spectrum(&mut self, x: &[f32], from: i64, len: usize, size: usize) -> Vec<f64> {
        let mut segment = std::mem::take(&mut self.segment);
        self.windowed_into(x, from, len, &mut segment);
        let i = self
            .ffts
            .iter()
            .position(|f| f.len() == size)
            .unwrap_or_else(|| {
                self.ffts.push(RealFft::new(size));
                self.ffts.len() - 1
            });
        let mut power = Vec::with_capacity(size / 2);
        self.ffts[i].power(segment.iter().copied(), &mut power);
        self.segment = segment;
        power
    }
}
