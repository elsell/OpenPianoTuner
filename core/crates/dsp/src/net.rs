//! The neural strike detector: a picture of the strike in, how likely each key was struck out.

use crate::bytes::Bytes;
use crate::key::{Key, partial_ratio, typical_inharmonicity};
use crate::math::{round, samples};
use crate::spectrum::Workspace;
use crate::strike::Bars;

/// Frequency bands of the picture (3 per semitone) and moments in time.
const BANDS: usize = 300;
const MOMENTS: usize = 15;
/// Where the long (0.34 s) and short (85 ms) windows start, in seconds from the onset.
const LONG_AT: [f64; 4] = [-0.36, 0.03, 0.28, 0.6];
const SHORT_AT: [f64; 11] = [
    -0.18, -0.095, -0.03, 0.02, 0.06, 0.12, 0.2, 0.32, 0.47, 0.65, 0.85,
];
/// Related keys whose features each key also sees.
const RELATED: [i32; 8] = [-24, -19, -12, -1, 1, 12, 19, 24];
/// Empty bands either side of the picture for the convolutions to run into.
const PAD: usize = 4;
const KEYS: usize = 88;

/// A picture of one strike: 300 bands at 15 moments, each byte a level in thirds of a dB below the loudest.
pub(crate) struct Picture(Vec<u8>);

impl Picture {
    /// Draws the picture. `a4` moves the bands with the reference pitch, so the net always sees A4 where it learned it.
    pub fn new(work: &mut Workspace, x: &[f32], sample_rate: f64, onset: i64, a4: f64) -> Picture {
        let mut levels = vec![-200f32; MOMENTS * BANDS];
        let mut top = -200f64;
        let windows = LONG_AT
            .map(|at| (at, 16384.0))
            .into_iter()
            .chain(SHORT_AT.map(|at| (at, 4096.0)));
        for ((at, len48), column) in windows.zip(levels.as_chunks_mut::<BANDS>().0) {
            // the same length in time at any sample rate
            let len = round(len48 * sample_rate / 48000.0) as usize;
            let from = onset + samples(at, sample_rate);
            if from + len as i64 > x.len() as i64 + samples(0.01, sample_rate) {
                continue;
            }
            let size = len.next_power_of_two();
            let spectrum = work.spectrum(x, from, len, size);
            let bin_hz = sample_rate / size as f64;
            let gain = 20.0 * (len as f64 / (4096.0 * sample_rate / 48000.0)).log10();
            for (j, level) in column.iter_mut().enumerate() {
                let f = 27.5 * (a4 / 440.0) * ((j as f64 - 2.0) / 36.0).exp2() / bin_hz;
                let (first, last) = ((f * 0.9905).ceil() as usize, (f * 1.0097).floor() as usize);
                let bin = |i: usize| spectrum.get(i).copied().unwrap_or(0.0);
                let power = if last > first {
                    (first..=last).map(bin).fold(0.0, f64::max)
                } else {
                    let (i, t) = (f.floor(), f - f.floor());
                    ((1.0 - t) * (bin(i as usize) + 1e-30).ln()
                        + t * (bin(i as usize + 1) + 1e-30).ln())
                    .exp()
                };
                let db = 10.0 * (power + 1e-30).log10() - gain;
                *level = db as f32;
                top = top.max(db);
            }
        }
        let byte = |level: f32| {
            if level <= -199.0 {
                0
            } else {
                round(255.0 + (f64::from(level) - top) * 3.0).clamp(1.0, 255.0) as u8
            }
        };
        Picture(levels.into_iter().map(byte).collect())
    }
}

/// A matrix with a bias per row.
#[derive(Clone, Debug)]
struct Layer {
    rows: usize,
    columns: usize,
    /// Bands a convolution looks at; 1 for a plain layer.
    width: usize,
    weights: Vec<f32>,
    bias: Vec<f32>,
}

impl Layer {
    fn read(bytes: &mut Bytes) -> Layer {
        let (rows, inputs, width) = (bytes.u16(), bytes.u16(), bytes.u8());
        let columns = inputs * width;
        let scales: Vec<f64> = (0..rows).map(|_| bytes.f64()).collect();
        let packed = bytes.take(rows * columns);
        let weights = packed
            .chunks_exact(columns)
            .zip(&scales)
            .flat_map(|(row, scale)| {
                row.iter()
                    .map(move |&w| (f64::from(w as i8) * scale) as f32)
            })
            .collect();
        let bias = (0..rows).map(|_| bytes.f32()).collect();
        Layer {
            rows,
            columns,
            width,
            weights,
            bias,
        }
    }

    /// `out = bias + weights * x`, with negative results set to zero when `rectify` is set.
    ///
    /// Sixteen running sums, added up in the order of the prototype's kernel so that the bits come out the same.
    fn apply(&self, x: &[f32], out: &mut [f32], rectify: bool) {
        let x = &x[..self.columns];
        for ((row, bias), out) in self
            .weights
            .chunks_exact(self.columns)
            .zip(&self.bias)
            .zip(out)
        {
            let mut sums = [0f32; 16];
            let ((w16, w), (x16, x)) = (row.as_chunks::<16>(), x.as_chunks::<16>());
            let ((w4, w), (x4, x)) = (w.as_chunks::<4>(), x.as_chunks::<4>());
            let tail = w.iter().zip(x);
            for (w, x) in w16.iter().zip(x16) {
                for i in 0..16 {
                    sums[i] += w[i] * x[i];
                }
            }
            for (w, x) in w4.iter().zip(x4) {
                for i in 0..4 {
                    sums[i] += w[i] * x[i];
                }
            }
            let lane = |i: usize| (sums[i] + sums[4 + i]) + (sums[8 + i] + sums[12 + i]);
            let sum = tail.fold(
                bias + ((lane(0) + lane(1)) + (lane(2) + lane(3))),
                |s, (w, x)| s + w * x,
            );
            *out = if rectify && sum < 0.0 { 0.0 } else { sum };
        }
    }
}

/// One trained net. Two convolutions along the frequency axis, then the same layers for each key on the bands of its
/// partials, then a look at the related keys, and one output more for "no strike".
#[derive(Clone, Debug)]
struct Net {
    conv: [Layer; 2],
    key: Layer,
    summary: Layer,
    context: Layer,
    out: Layer,
    none: [Layer; 2],
}

/// Buffers for one pass.
#[derive(Clone, Debug, Default)]
struct Buffers {
    picture: Vec<f32>,
    first: Vec<f32>,
    second: Vec<f32>,
    input: Vec<f32>,
    keys: Vec<f32>,
    summaries: Vec<f32>,
    context: Vec<f32>,
}

/// The shipped nets and the bars that go with them.
#[derive(Clone, Debug)]
pub(crate) struct StrikeNet {
    name: String,
    bars: Bars,
    /// Weight of the trees in the vote.
    tree_weight: f64,
    nets: Vec<Net>,
    /// Band of each harmonic of each key, `None` outside the picture.
    harmonics: Vec<Vec<Option<usize>>>,
    buffers: Buffers,
}

impl StrikeNet {
    /// Unpacks the model that ships with the crate.
    pub fn embedded() -> StrikeNet {
        let mut bytes = Bytes(include_bytes!("../models/strike_net.bin"));
        assert_eq!(bytes.take(4), b"OTN1");
        let len = bytes.u8();
        let name = String::from_utf8_lossy(bytes.take(len)).into_owned();
        let (new_key, same_key, pending, locked) =
            (bytes.f64(), bytes.f64(), bytes.f64(), bytes.f64());
        let tree_weight = bytes.f64();
        let harmonics: Vec<f64> = (0..bytes.u8()).map(|_| bytes.f64()).collect();
        let layer = Layer::read;
        let nets = (0..bytes.u8())
            .map(|_| {
                let conv = [layer(&mut bytes), layer(&mut bytes)];
                let [key, summary, context, out] = std::array::from_fn(|_| layer(&mut bytes));
                Net {
                    conv,
                    key,
                    summary,
                    context,
                    out,
                    none: [layer(&mut bytes), layer(&mut bytes)],
                }
            })
            .collect();
        let harmonics = Key::all()
            .map(|key| {
                let n = f64::from(key.number());
                let band = |h: &f64| {
                    round(
                        2.0 + 3.0 * (n - 1.0)
                            + 36.0 * partial_ratio(*h, typical_inharmonicity(n)).log2(),
                    )
                };
                harmonics
                    .iter()
                    .map(|h| {
                        Some(band(h))
                            .filter(|b| (0.0..BANDS as f64).contains(b))
                            .map(|b| b as usize)
                    })
                    .collect()
            })
            .collect();
        StrikeNet {
            name,
            bars: Bars {
                new_key,
                same_key,
                pending,
                locked,
            },
            tree_weight,
            nets,
            harmonics,
            buffers: Buffers::default(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn bars(&self) -> Bars {
        self.bars
    }

    /// How likely no strike `[0]` and a strike on each key `[1..=88]`, after a vote with the trees' answers.
    /// `available` and `next` are seconds after the onset: how much was heard, and where the next onset was.
    pub fn probabilities(
        &mut self,
        picture: &Picture,
        flux: f64,
        busy: usize,
        available: f64,
        next: Option<f64>,
        trees: &[(Key, f64)],
    ) -> [f32; 89] {
        let facts = [
            flux.ln_1p() / 3.0 - 1.0,
            busy.min(8) as f64 / 4.0,
            available.min(1.3),
            next.filter(|&n| n > 0.0).map_or(1.0, |n| n.min(1.0)),
        ]
        .map(|v| v as f32);
        let input = &mut self.buffers.picture;
        input.clear();
        input.resize((BANDS + 2 * PAD) * MOMENTS, 0.0);
        for (c, column) in picture.0.as_chunks::<BANDS>().0.iter().enumerate() {
            for (j, &level) in column.iter().enumerate() {
                input[(PAD + j) * MOMENTS + c] =
                    ((f64::from(level) - 255.0) / 60.0).max(-4.25) as f32;
            }
        }
        let answers: Vec<[f64; 89]> = self
            .nets
            .iter()
            .map(|net| net.run(&self.harmonics, facts, &mut self.buffers))
            .collect();

        let mut votes = [1e-3; 89];
        for (key, p) in trees {
            votes[key.number() as usize] = p.clamp(1e-3, 1.0);
        }
        let most = votes.iter().copied().fold(1e-3, f64::max);
        votes[0] = (1.0 - most).clamp(1e-3, 1.0);
        let mut combined: [f32; 89] = std::array::from_fn(|i| {
            let nets =
                answers.iter().fold(0.0, |s, p| s + (p[i] + 1e-6).ln()) / answers.len() as f64;
            ((1.0 - self.tree_weight) * nets + self.tree_weight * (votes[i] + 1e-6).ln()).exp()
                as f32
        });
        let total = combined.iter().fold(0.0, |s, &p| s + f64::from(p));
        for p in &mut combined {
            *p = (f64::from(*p) / total) as f32;
        }
        combined
    }
}

impl Net {
    fn run(
        &self,
        harmonics: &[Vec<Option<usize>>],
        facts: [f32; 4],
        buffers: &mut Buffers,
    ) -> [f64; 89] {
        let Buffers {
            picture,
            first,
            second,
            input,
            keys,
            summaries,
            context,
        } = buffers;
        let channels = [self.conv[0].rows, self.conv[1].rows];
        first.clear();
        first.resize((BANDS + 2 * PAD) * channels[0], 0.0);
        second.resize(BANDS * channels[1], 0.0);
        for (j, out) in first[PAD * channels[0]..]
            .chunks_exact_mut(channels[0])
            .take(BANDS)
            .enumerate()
        {
            self.conv[0].apply(
                &picture[(PAD + j - self.conv[0].width / 2) * MOMENTS..],
                out,
                true,
            );
        }
        for (j, out) in second.chunks_exact_mut(channels[1]).enumerate() {
            self.conv[1].apply(
                &first[(PAD + j - self.conv[1].width / 2) * channels[0]..],
                out,
                true,
            );
        }

        let (width, summary) = (self.key.rows, self.summary.rows);
        keys.resize(KEYS * width, 0.0);
        summaries.resize(KEYS * summary, 0.0);
        for (n, ((bands, out), short)) in harmonics
            .iter()
            .zip(keys.chunks_exact_mut(width))
            .zip(summaries.chunks_exact_mut(summary))
            .enumerate()
        {
            input.clear();
            for band in bands {
                match band {
                    Some(b) => {
                        input.extend_from_slice(&second[b * channels[1]..(b + 1) * channels[1]])
                    }
                    None => input.resize(input.len() + channels[1], 0.0),
                }
            }
            let u = (n as f64 + 1.0 - 44.5) / 44.0;
            input.extend([u, u * u, (3.0 * u).sin(), (3.0 * u).cos()].map(|v| v as f32));
            input.extend(facts);
            self.key.apply(input, out, true);
            self.summary.apply(out, short, true);
        }

        let size = self.context.rows;
        context.resize(size, 0.0);
        let (mut mean, mut top) = (vec![0f64; size], vec![-1e9f64; size]);
        let mut scores = [0f64; 89];
        let mut single = [0f32];
        for n in 0..KEYS {
            input.clear();
            input.extend_from_slice(&keys[n * width..(n + 1) * width]);
            for related in RELATED {
                match usize::try_from(n as i32 + related) {
                    Ok(k) if k < KEYS => {
                        input.extend_from_slice(&summaries[k * summary..(k + 1) * summary])
                    }
                    _ => input.resize(input.len() + summary, 0.0),
                }
            }
            self.context.apply(input, context, true);
            for ((mean, top), &v) in mean.iter_mut().zip(&mut top).zip(context.iter()) {
                *mean += f64::from(v) / 88.0;
                *top = top.max(f64::from(v));
            }
            self.out.apply(context, &mut single, false);
            scores[n + 1] = f64::from(single[0]);
        }
        input.clear();
        input.extend(mean.iter().chain(&top).map(|&v| v as f32));
        input.extend(facts);
        let mut hidden = vec![0f32; self.none[0].rows];
        self.none[0].apply(input, &mut hidden, true);
        self.none[1].apply(&hidden, &mut single, false);
        scores[0] = f64::from(single[0]);

        // softmax
        let most = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let odds = scores.map(|s| (s - most).exp());
        let sum: f64 = odds.iter().sum();
        odds.map(|p| p / sum)
    }
}
