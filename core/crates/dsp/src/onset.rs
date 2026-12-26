//! Finds the moments where a new sound starts and cuts out the sound around each one.

use crate::math::{samples, upper_median};
use crate::spectrum::{RealFft, hann};

/// Seconds of sound kept before each onset (the "before" picture of the room).
const PRE_ROLL: f64 = 0.3;
/// A strike cut short by the next one is still given at least this long.
const SHORTEST_STRIKE: f64 = 0.75;
/// Summed narrow-band rise (dB) an onset needs, and how far it must stand above the recent median.
const FLUX_BAR: f64 = 6.0;
const FLUX_OVER_MEDIAN: f64 = 2.0;
/// How many times its usual wobble a band must rise by before the rise counts.
const WOBBLE_ALLOWANCE: f64 = 1.5;
/// Onset flux that ends the previous strike early. Room noise stays under 16 in 99 % of cases.
pub(crate) const STRONG_FLUX: f64 = 20.0;

/// The last six seconds of sound, addressed by absolute sample index since the start of the stream.
#[derive(Clone, Debug)]
pub struct SampleRing {
    ring: Vec<f32>,
    position: i64,
}

impl SampleRing {
    fn new(capacity: usize) -> SampleRing {
        SampleRing {
            ring: vec![0.0; capacity],
            position: 0,
        }
    }

    /// Samples taken in since the start.
    pub fn position(&self) -> i64 {
        self.position
    }

    fn push(&mut self, mut chunk: &[f32]) {
        while !chunk.is_empty() {
            let at = (self.position % self.ring.len() as i64) as usize;
            let (now, later) = chunk.split_at(chunk.len().min(self.ring.len() - at));
            self.ring[at..at + now.len()].copy_from_slice(now);
            self.position += now.len() as i64;
            chunk = later;
        }
    }

    /// Copies samples `from..to` into `out`; samples no longer or not yet held read as zero.
    pub fn copy_into(&self, from: i64, to: i64, out: &mut Vec<f32>) {
        let len = self.ring.len() as i64;
        let to = to.max(from);
        let first = from.max(0).max(self.position - len + 1).min(to);
        let last = to.min(self.position).max(first);
        out.clear();
        out.resize((first - from) as usize, 0.0);
        let mut at = first;
        while at < last {
            let i = (at % len) as usize;
            let n = (last - at).min(len - i as i64);
            out.extend_from_slice(&self.ring[i..i + n as usize]);
            at += n;
        }
        out.resize((to - from) as usize, 0.0);
    }

    /// Samples `from..to` in a new buffer.
    pub fn get(&self, from: i64, to: i64) -> Vec<f32> {
        let mut out = Vec::with_capacity((to - from).max(0) as usize);
        self.copy_into(from, to, &mut out);
        out
    }
}

/// The start of a new sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Onset {
    /// Absolute sample index where it starts, roughly.
    pub at: i64,
    /// How abruptly: summed narrow-band rise in dB.
    pub flux: f64,
}

impl Onset {
    /// Strong enough to end the strike before it; weaker ones are often room noise.
    pub fn is_strong(&self) -> bool {
        self.flux >= STRONG_FLUX
    }
}

/// Which look at a strike a segment is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// A first look while the note still rings.
    Early,
    /// The whole strike.
    Final,
}

/// What is known about a strike segment before it is analysed. Offsets count samples from the start of the segment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentInfo {
    /// First look or whole strike.
    pub stage: Stage,
    /// Absolute sample index of the onset.
    pub onset: i64,
    /// Where the onset is in the segment.
    pub pre_roll: usize,
    /// Where the next onset of any strength is, if inside the segment.
    pub next_onset: Option<usize>,
    /// Where the next strong onset is, if inside the segment: the unison is not timed past it.
    pub beat_end: Option<usize>,
    /// Flux of the onset.
    pub flux: f64,
    /// Other onsets in the second before this one.
    pub busy: usize,
}

/// A strike-like sound cut out of the stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    /// Where the onset and its neighbours are.
    pub info: SegmentInfo,
    /// The sound, from 0.3 s before the onset.
    pub audio: Vec<f32>,
}

/// Something the onset detector noticed.
#[derive(Clone, Debug, PartialEq)]
pub enum OnsetEvent {
    /// One 10 ms frame of the onset function and the bar it had to clear: for the debug view.
    Frame {
        /// Summed narrow-band rise in dB.
        flux: f64,
        /// The bar.
        threshold: f64,
    },
    /// A sound started.
    Onset(Onset),
    /// Enough of a sound has been heard to judge it.
    Segment(Segment),
}

#[derive(Clone, Copy, Debug)]
struct Pending {
    onset: Onset,
    busy: usize,
    looked_early: bool,
}

/// Finds onsets in a stream and hands each one over with the sound before and after it.
///
/// Every 10 ms it measures about one band per semitone from 50 Hz to 8 kHz and sums how far each rose beyond its own
/// usual wobble, so a soft note is seen inside steady noise.
#[derive(Clone, Debug)]
pub struct OnsetDetector {
    sample_rate: f64,
    /// Seconds after the onset where the early look is sent; `None` for no early look.
    pub first_look: Option<f64>,
    /// Seconds after the onset that a whole strike runs.
    pub strike_seconds: f64,
    ring: SampleRing,
    hop: usize,
    since_frame: usize,
    fft: RealFft,
    window: Vec<f64>,
    /// FFT bins of each band.
    bands: Vec<std::ops::Range<usize>>,
    /// Usual frame-to-frame wobble of each band in dB.
    wobble: Vec<f64>,
    /// Band levels of the last three frames, newest first, and one spare.
    levels: [Vec<f64>; 4],
    frames_seen: usize,
    fluxes: std::collections::VecDeque<f64>,
    /// The onset being located: its strongest frame so far and how many frames were compared.
    rising: Option<(Onset, u32)>,
    last_onset: i64,
    recent: Vec<i64>,
    pending: Vec<Pending>,
    scratch: Scratch,
}

#[derive(Clone, Debug, Default)]
struct Scratch {
    frame: Vec<f32>,
    power: Vec<f64>,
    sorted: Vec<f64>,
}

impl OnsetDetector {
    /// A detector for a stream of this sample rate. Judges strikes 2.6 s after the onset with no early look.
    pub fn new(sample_rate: f64) -> OnsetDetector {
        let mut size = 1024;
        while (size as f64) < sample_rate * 0.04 {
            size *= 2; // about 43 ms: fine enough to see one partial rise inside steady noise
        }
        let bin_hz = sample_rate / size as f64;
        let semitone = (1.0f64 / 12.0).exp2();
        let mut bands: Vec<std::ops::Range<usize>> = Vec::new();
        let mut f = 50.0;
        while f < (sample_rate / 2.0 - bin_hz).min(8000.0) {
            let a = (f / bin_hz).floor() as usize;
            let b = ((f * semitone / bin_hz).floor() as usize).max(a + 1);
            if bands.last().is_none_or(|last| a >= last.end) {
                bands.push(a..b);
            }
            f *= semitone;
        }
        OnsetDetector {
            sample_rate,
            first_look: None,
            strike_seconds: 2.6,
            ring: SampleRing::new(samples(6.0, sample_rate) as usize),
            hop: samples(0.01, sample_rate) as usize,
            since_frame: 0,
            fft: RealFft::new(size),
            window: hann(size),
            wobble: vec![3.0; bands.len()],
            levels: std::array::from_fn(|_| vec![0.0; bands.len()]),
            bands,
            frames_seen: 0,
            fluxes: std::collections::VecDeque::with_capacity(101),
            rising: None,
            last_onset: -1_000_000_000,
            recent: Vec::new(),
            pending: Vec::new(),
            scratch: Scratch::default(),
        }
    }

    /// The sound kept for looking back.
    pub fn ring(&self) -> &SampleRing {
        &self.ring
    }

    /// Takes in samples and reports what they showed, in order.
    pub fn push(&mut self, mut chunk: &[f32], emit: &mut dyn FnMut(OnsetEvent)) {
        while !chunk.is_empty() {
            let (now, later) = chunk.split_at(chunk.len().min(self.hop - self.since_frame));
            self.ring.push(now);
            self.since_frame += now.len();
            if self.since_frame == self.hop {
                self.since_frame = 0;
                self.frame(emit);
            }
            chunk = later;
        }
    }

    /// Ends the stream: hands over what is still waiting.
    pub fn flush(&mut self, emit: &mut dyn FnMut(OnsetEvent)) {
        if let Some((onset, _)) = self.rising.take() {
            self.commit(onset, emit);
        }
        self.release(true, emit);
    }

    fn frame(&mut self, emit: &mut dyn FnMut(OnsetEvent)) {
        let size = self.fft.len() as i64;
        let now = self.ring.position();
        self.ring
            .copy_into(now - size, now, &mut self.scratch.frame);
        let windowed = self
            .scratch
            .frame
            .iter()
            .zip(&self.window)
            .map(|(&v, w)| f64::from(v) * w);
        self.fft.power(windowed, &mut self.scratch.power);

        let [first, second, third, spare] = &mut self.levels;
        for (level, band) in spare.iter_mut().zip(&self.bands) {
            let sum = self.scratch.power[band.clone()]
                .iter()
                .fold(1e-14, |s, p| s + p);
            *level = 10.0 * (sum / band.len() as f64).log10();
        }
        // each band's rise over its last three frames, beyond what its own noise usually does
        let mut flux = 0.0;
        if self.frames_seen >= 3 {
            for (b, wobble) in self.wobble.iter_mut().enumerate() {
                let level = spare[b];
                let before = first[b].max(second[b]).max(third[b]);
                flux += (level - before - WOBBLE_ALLOWANCE * *wobble - 1.0).max(0.0);
                *wobble += 0.03 * ((level - first[b]).abs().min(15.0) - *wobble);
            }
        }
        self.levels.rotate_right(1);
        self.frames_seen += 1;

        self.scratch.sorted.clear();
        self.scratch.sorted.extend(&self.fluxes);
        let median = upper_median(&mut self.scratch.sorted).unwrap_or(0.0);
        self.fluxes.push_back(flux);
        if self.fluxes.len() > 100 {
            self.fluxes.pop_front();
        }
        let threshold = FLUX_BAR.max(FLUX_OVER_MEDIAN * median);
        emit(OnsetEvent::Frame { flux, threshold });

        let at = now - size / 2; // where the new sound starts, roughly
        if let Some((onset, frames)) = &mut self.rising {
            // the strongest frame within 40 ms of the first crossing
            if flux > onset.flux {
                *onset = Onset { at, flux };
            }
            *frames += 1;
            if *frames >= 4 {
                let onset = *onset;
                self.rising = None;
                self.commit(onset, emit);
            }
        } else if flux > threshold
            && (at - self.last_onset) as f64 > 0.06 * self.sample_rate
            && self.fluxes.len() > 3
        {
            self.rising = Some((Onset { at, flux }, 0));
        }
        self.release(false, emit);
    }

    fn commit(&mut self, onset: Onset, emit: &mut dyn FnMut(OnsetEvent)) {
        self.last_onset = onset.at;
        self.recent
            .retain(|&t| ((onset.at - t) as f64) < self.sample_rate);
        self.pending.push(Pending {
            onset,
            busy: self.recent.len(),
            looked_early: false,
        });
        self.recent.push(onset.at);
        emit(OnsetEvent::Onset(onset));
    }

    /// Hands over every onset that has been heard for long enough. A strike runs its full length, or up to the next
    /// strong onset; weak ones never cut a ringing note short.
    fn release(&mut self, ending: bool, emit: &mut dyn FnMut(OnsetEvent)) {
        let sr = self.sample_rate;
        let now = self.ring.position();
        let pre = samples(PRE_ROLL, sr);
        let mut i = 0;
        while i < self.pending.len() {
            let Pending {
                onset,
                busy,
                looked_early,
            } = self.pending[i];
            let next = self.pending.get(i + 1).map(|p| p.onset.at);
            let next_strong = self.pending[i + 1..]
                .iter()
                .find(|p| p.onset.is_strong())
                .map(|p| p.onset.at);
            let shortest = onset.at + samples(SHORTEST_STRIKE, sr);
            let longest = onset.at + samples(self.strike_seconds, sr);
            let info = |stage, stop: i64| {
                let within = |at: Option<i64>| {
                    at.filter(|&at| at < stop)
                        .map(|at| (at - onset.at + pre) as usize)
                };
                SegmentInfo {
                    stage,
                    onset: onset.at,
                    pre_roll: pre as usize,
                    next_onset: within(next),
                    beat_end: within(next_strong),
                    flux: onset.flux,
                    busy,
                }
            };
            let end = match next_strong.map(|at| at.max(shortest)) {
                _ if now >= longest => Some(longest),
                Some(cut) if now >= cut => Some(cut),
                _ if ending => Some(now),
                _ => None,
            };
            if let Some(end) = end {
                self.pending.remove(i);
                let audio = self.ring.get(onset.at - pre, end.min(now));
                if (audio.len() as i64 - pre) as f64 >= 0.3 * sr {
                    emit(OnsetEvent::Segment(Segment {
                        info: info(Stage::Final, end),
                        audio,
                    }));
                }
                continue;
            }
            if let Some(look) = self
                .first_look
                .filter(|_| !looked_early)
                .map(|s| onset.at + samples(s, sr))
                && now >= look
            {
                self.pending[i].looked_early = true;
                emit(OnsetEvent::Segment(Segment {
                    info: info(Stage::Early, look),
                    audio: self.ring.get(onset.at - pre, look),
                }));
            }
            i += 1;
        }
    }
}
