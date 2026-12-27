//! Two keys an octave apart, struck together: hearing that it is an octave, and how wide it is.
//!
//! 1. The lower note is read from its odd partials, where the upper note has nothing.
//! 2. The upper note's partials drift flat of the lower's even ones, because the upper string is less than four times as stiff.
//!    A few partials up, the two show as separate peaks. A second stiff-string series there is what gives an octave away.
//! 3. The width comes from the two fits, and the beats of each pair from the fits or, where at least two beats fit in the sound,
//!    timed directly.

mod judge;
mod series;
mod spectrum;
mod stumps;

use std::f64::consts::LN_2;

use openpianotuner_dsp::Key;

use crate::curve::Curve;
use crate::keyboard::KeyboardModel;
use crate::math::{PerKey, beating, cents, round, upper_median};
use judge::{BAR, Features};
use series::{Lower, Upper};
use spectrum::Spectrum;

/// A sound that may be an octave.
#[derive(Clone, Copy, Debug)]
pub struct Sound<'a> {
    /// The samples.
    pub audio: &'a [f32],
    /// Samples a second.
    pub sample_rate: f64,
    /// Sample where the strike starts.
    pub onset: usize,
    /// Sample where the next strike starts.
    pub end: Option<usize>,
    /// The key the engine heard: the lower one, or in the bass sometimes the upper.
    pub heard: Key,
    /// The fundamental the engine read for it, in Hz.
    pub frequency: f64,
}

/// The partials of an octave that nearly meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OctaveType {
    /// 2:1.
    TwoOne,
    /// 4:2.
    FourTwo,
    /// 6:3.
    SixThree,
}

impl OctaveType {
    /// Every type, lowest partials first.
    pub const ALL: [OctaveType; 3] = [
        OctaveType::TwoOne,
        OctaveType::FourTwo,
        OctaveType::SixThree,
    ];

    /// As tuners write it: `2:1`.
    pub fn name(self) -> &'static str {
        match self {
            OctaveType::TwoOne => "2:1",
            OctaveType::FourTwo => "4:2",
            OctaveType::SixThree => "6:3",
        }
    }

    /// Partial of the upper key; the lower key's is twice that.
    fn upper(self) -> f64 {
        match self {
            OctaveType::TwoOne => 1.0,
            OctaveType::FourTwo => 2.0,
            OctaveType::SixThree => 3.0,
        }
    }
}

/// How one pair of partials stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairReading {
    /// Which pair.
    pub pair: OctaveType,
    /// The lower key's partial in Hz.
    pub lower_frequency: f64,
    /// The upper key's partial in Hz.
    pub upper_frequency: f64,
    /// Beats a second, negative when narrow.
    pub beats: f64,
    /// Standard error of `beats`.
    pub sigma: f64,
    /// The beats were timed, not worked out from the two pitches.
    pub is_timed: bool,
}

/// What a pair of partials sounds like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// No beat to speak of.
    Still,
    /// Wide by this many beats a second.
    Wide {
        /// Always positive.
        beats: f64,
    },
    /// Narrow by this many beats a second.
    Narrow {
        /// Always positive.
        beats: f64,
    },
}

/// An octave that was heard.
#[derive(Clone, Debug, PartialEq)]
pub struct OctaveReading {
    /// The lower key.
    pub lower: Key,
    /// The upper key.
    pub upper: Key,
    /// Width between the first partials, in cents past 1200.
    pub width: f64,
    /// Standard error of `width`.
    pub width_sigma: f64,
    /// The pairs of partials low enough to hear.
    pub pairs: Vec<PairReading>,
    /// How sure it is that this was an octave, 0 to 1.
    pub confidence: f64,
    /// Inharmonicity of the lower key as heard here.
    pub lower_inharmonicity: f64,
    /// Inharmonicity of the upper key as heard here.
    pub upper_inharmonicity: f64,
    /// Odd partials of the lower key it rests on.
    pub lower_partials: usize,
    /// Partials of the upper key it rests on.
    pub upper_partials: usize,
    /// Seconds of sound.
    pub seconds: f64,
}

/// Share of a boost (dB) that a key struck by itself shows now and then, and one that only an octave gives.
const NO_BOOST: f64 = 1.0;
const CLEAR_BOOST: f64 = 5.0;
/// Confidence that a clear boost vouches for, and what it takes for a boost to be believed.
const VOUCHED: f64 = 0.9;
const LIKELY: f64 = 0.5;

/// How much louder (dB) the lower key's even partials are against its odd ones than when it was struck by itself: the upper key
/// adds to the even ones only. Both lists hold partials with their levels. `None` when too few of them can be compared.
pub fn boost(now: &[(u32, f64)], alone: &[(u32, f64)]) -> Option<f64> {
    const DEEP: f64 = 45.0;
    const HEARD: f64 = 35.0;
    let top = |list: &[(u32, f64)]| list.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let level = |list: &[(u32, f64)], k: u32| {
        let found = list.iter().find(|p| p.0 == k).map_or(-DEEP, |p| p.1 - top(list));
        found.max(-DEEP)
    };
    let louder = |from: u32| -> Vec<f64> {
        let levels = (from..=12).step_by(2).map(|k| (level(now, k), level(alone, k)));
        let heard = levels.filter(|(a, b)| *a >= -HEARD || *b >= -HEARD);
        heard.map(|(a, b)| a - b).collect()
    };
    let (mut odd, mut even) = (louder(1), louder(2));
    let middle = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.0
    };
    (odd.len() >= 2 && even.len() >= 2).then(|| middle(&mut even) - middle(&mut odd))
}

impl OctaveReading {
    /// This reading if it is an octave after all, judged by the [`boost`] over the lower key by itself as well, where that is
    /// known. A clear one vouches for an octave that was only likely, and without any a doubtful one was a single note.
    pub fn confirmed(self, boost: Option<f64>) -> Option<OctaveReading> {
        match boost {
            Some(b) if b >= CLEAR_BOOST && self.confidence >= LIKELY => Some(OctaveReading {
                confidence: self.confidence.max(VOUCHED),
                ..self
            }),
            Some(b) if b < NO_BOOST && self.confidence < VOUCHED => None,
            _ => (self.confidence >= BAR).then_some(self),
        }
    }

    /// Width at which a pair would be still, in the same cents as [`OctaveReading::width`].
    pub fn still_width(&self, pair: OctaveType) -> f64 {
        let (lower, upper, q) = (
            self.lower_inharmonicity,
            self.upper_inharmonicity,
            pair.upper(),
        );
        let nominal = ((1.0 + 4.0 * q * q * lower) / (1.0 + q * q * upper)).sqrt();
        cents(nominal * (1.0 + upper).sqrt() / (1.0 + lower).sqrt(), 1.0)
    }

    /// The pair nearest to still, then the lowest of the others.
    pub fn verdict(&self) -> Vec<(OctaveType, Verdict)> {
        let calmest = |a: &&PairReading, b: &&PairReading| a.beats.abs().total_cmp(&b.beats.abs());
        let Some(nearest) = self.pairs.iter().min_by(calmest) else {
            return Vec::new();
        };
        let next = self.pairs.iter().find(|p| p.pair != nearest.pair);
        std::iter::once(nearest)
            .chain(next)
            .map(|p| (p.pair, p.verdict()))
            .collect()
    }
}

impl PairReading {
    /// What it sounds like: anything within its own error, or a fifth of a beat, counts as still.
    pub fn verdict(&self) -> Verdict {
        let beats = self.beats.abs();
        if beats <= self.sigma.max(0.2) {
            Verdict::Still
        } else if self.beats > 0.0 {
            Verdict::Wide { beats }
        } else {
            Verdict::Narrow { beats }
        }
    }
}

/// Width a curve asks for between the first partials of a key and the one an octave up, in cents past 1200.
pub fn target_width(curve: &Curve, lower: Key) -> Option<f64> {
    let upper = Key::new(lower.number() + 12)?;
    Some(curve.first_partial[upper.index()] - curve.first_partial[lower.index()])
}

/// Highest frequency to look at, in Hz.
const HIGHEST: f64 = 9500.0;
/// The next strike comes no sooner than this many seconds; a second attack closer than that is the other key of the octave.
const TOGETHER: f64 = 0.15;

struct Candidate {
    key: Key,
    lower: Lower,
    upper: Upper,
    score: f64,
}

/// Listens for an octave; `None` when it isn't one, or the sound is shorter than 0.6 s. `inharmonicity` is that of the piano's
/// strings where known.
pub fn hear(sound: &Sound, inharmonicity: Option<&PerKey<f64>>) -> Option<OctaveReading> {
    likeliest(sound, inharmonicity).filter(|o| o.confidence >= BAR)
}

/// The octave a sound is likeliest to be, however unlikely; [`OctaveReading::confidence`] says how sure that is.
pub fn likeliest(sound: &Sound, inharmonicity: Option<&PerKey<f64>>) -> Option<OctaveReading> {
    let &Sound {
        audio,
        sample_rate,
        onset,
        ..
    } = sound;
    let after_onset = |to: usize| to as f64 - onset as f64;
    let mut stop = sound.end.unwrap_or(audio.len()).min(audio.len());
    if after_onset(sound.end.unwrap_or(audio.len())) < TOGETHER * sample_rate {
        stop = audio.len();
    }
    if after_onset(stop) < 0.6 * sample_rate {
        return None;
    }
    let from = onset + round(0.08 * sample_rate) as usize;
    let spectrum = Spectrum::new(
        audio,
        sample_rate,
        from,
        stop.min(from + round(sample_rate) as usize),
    );
    let highest = (0.45 * sample_rate).min(HIGHEST);
    let typical = KeyboardModel::default();
    let usual_b = |key: Key| {
        let known = inharmonicity.map(|b| b[key.index()]).filter(|b| *b > 0.0);
        known.unwrap_or_else(|| typical.inharmonicity(key))
    };

    let mut best: Option<Candidate> = None;
    for is_down in [false, true] {
        let number = sound.heard.number() - if is_down { 12 } else { 0 };
        let (Some(key), Some(above)) = (Key::new(number), Key::new(number + 12)) else {
            continue;
        };
        let guess = sound.frequency / if is_down { 2.0 } else { 1.0 } / (1.0 + usual_b(key)).sqrt();
        let Some(lower) = Lower::find(&spectrum, guess, usual_b(key), highest) else {
            continue;
        };
        if lower.odd_level < -30.0 {
            continue;
        }
        let peaks = lower.peaks_beside(&spectrum, highest);
        let upper = Upper::find(&spectrum, &lower.fit, &peaks);
        // the same search on every peak mirrored about its lower partial: a real upper note leaves no series there
        let mirrored: Vec<_> = peaks
            .iter()
            .map(|p| series::Beside {
                frequency: 2.0 * p.lower - p.frequency,
                ..*p
            })
            .collect();
        let mirrored = Upper::find(&spectrum, &lower.fit, &mirrored);
        let kinds = peaks.chunk_by(|p, q| p.k == q.k).count();
        let features = features(
            &spectrum,
            &lower,
            &upper,
            &mirrored,
            kinds,
            usual_b(above),
            highest,
        );
        // the key two octaves up also makes a series, of even partials only
        let is_double = upper.used >= 3 && upper.partials.iter().all(|p| p.k % 2.0 == 0.0);
        let score = if is_double {
            0.0
        } else {
            Features {
                key: f64::from(number),
                is_down,
                ..features
            }
            .score()
        };
        if best.as_ref().is_none_or(|b| score > b.score) {
            best = Some(Candidate {
                key,
                lower,
                upper,
                score,
            });
        }
    }

    let best = best?;
    let (lower, upper) = (&best.lower.fit, best.upper.fit.as_ref()?);
    let ((l1, l1_error), (u1, u1_error)) =
        (lower.partial_with_error(1.0), upper.partial_with_error(1.0));
    let mut pairs = Vec::new();
    for pair in OctaveType::ALL {
        let q = pair.upper();
        let (low, low_error) = lower.partial_with_error(2.0 * q);
        let (high, high_error) = upper.partial_with_error(q);
        if low > highest {
            break;
        }
        let mut reading = PairReading {
            pair,
            lower_frequency: low,
            upper_frequency: high,
            beats: high - low,
            sigma: (low_error * low_error + high_error * high_error).sqrt(),
            is_timed: false,
        };
        let start = onset + round(0.05 * sample_rate) as usize;
        let timed = beating(audio, sample_rate, low, start, stop).filter(|b| {
            b.rate > 0.0
                && b.rate >= 2.0 / b.seconds
                && b.share >= 0.3
                && b.depth >= 3.0
                && (b.rate - reading.beats.abs()).abs() < (3.0 * reading.sigma).max(0.6)
        });
        if let Some(timed) = timed {
            // the envelope gives the rate, the pitches its sign
            reading.beats = if reading.beats < 0.0 {
                -timed.rate
            } else {
                timed.rate
            };
            reading.sigma = reading.sigma.min((timed.rate * 0.05).max(0.05));
            reading.is_timed = true;
        }
        pairs.push(reading);
    }
    let relative = f64::hypot(u1_error / u1, l1_error / l1);
    Some(OctaveReading {
        lower: best.key,
        upper: Key::new(best.key.number() + 12)?,
        width: cents(u1, 2.0 * l1),
        width_sigma: 1200.0 / LN_2 * relative,
        pairs,
        confidence: best.score,
        lower_inharmonicity: lower.b,
        upper_inharmonicity: upper.b,
        lower_partials: best.lower.odd.len(),
        upper_partials: best.upper.used,
        seconds: after_onset(stop) / sample_rate,
    })
}

fn features(
    s: &Spectrum,
    lower: &Lower,
    upper: &Upper,
    mirrored: &Upper,
    kinds: usize,
    usual_b: f64,
    highest: f64,
) -> Features {
    let odd = &lower.odd;
    let level_of = |k: f64| odd.iter().find(|(j, _)| *j == k).map(|(_, p)| p.level);
    let boosts = (2..=24).step_by(2).map(f64::from).filter_map(|k| {
        let (below, above) = (level_of(k - 1.0)?, level_of(k + 1.0)?);
        let f = lower.fit.partial(k);
        Some(s.level(f, (f * 0.0012).max(2.0 * s.bin)).level - 0.5 * (below + above))
    });
    let boost = upper_median(boosts.collect()).unwrap_or(0.0);
    let mean = |value: fn(&series::Beside) -> f64, none: f64| {
        let n = upper.partials.len();
        if n == 0 {
            none
        } else {
            upper.partials.iter().map(value).sum::<f64>() / n as f64
        }
    };
    let fit = upper.fit.as_ref();
    let (side, side_of) = lower.odd_sides(s, &upper.partials, highest);
    let last_odd = odd.last().map_or(1.0, |(k, _)| *k);
    Features {
        used: upper.used as f64,
        mirrored: mirrored.used as f64,
        boost,
        upper_snr: mean(|p| p.snr, 0.0),
        upper_level: mean(|p| p.level, -40.0),
        width: fit.map_or(0.0, |u| {
            cents(u.partial(1.0), 2.0 * lower.fit.partial(1.0))
                .abs()
                .min(40.0)
        }),
        stiffness_usual: fit.map_or(-3.0, |u| (u.b.max(1e-7) / usual_b).ln().clamp(-4.0, 4.0)),
        stiffness_lower: fit.map_or(-3.0, |u| {
            (u.b.max(1e-9) / lower.fit.b).ln().clamp(-3.0, 3.0)
        }),
        scatter: fit.map_or(10.0, |u| u.scale.min(10.0)),
        odd: odd.len() as f64,
        odd_snr: odd.iter().map(|(_, p)| p.snr).sum::<f64>() / odd.len() as f64,
        odd_level: lower.odd_level.max(-60.0),
        odd_share: odd.len() as f64 / ((last_odd + 1.0) / 2.0),
        odd_first: odd.first().map_or(9.0, |(k, _)| k.min(9.0)),
        is_down: false,
        string_spread: lower.string_spread,
        places: lower.count_places(s, highest) as f64,
        peaks: kinds as f64,
        key: 0.0,
        side: side as f64,
        side_of: side_of as f64,
    }
}
