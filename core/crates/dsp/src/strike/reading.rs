//! Reads an accepted strike: its precise pitch, and how steady its unison is.

use super::StrikeOptions;
use super::judge::strongest;
use super::salience::{KeyScore, Slot};
use super::spectra::Spectra;
use crate::beats::beating;
use crate::key::{CentsReference, Key, partial_ratio};
use crate::math::{cents, samples};
use crate::onset::SegmentInfo;
use crate::spectrum::Workspace;
use crate::strings::Strings;
use crate::together::read_sound;
use crate::tone::{Peak, SlopeReader, SlopeReading, find_peak};

/// Seconds after the onset where the pitch reading starts (it skips the hammer) and where everything stops.
const READ_FROM: f64 = 0.1;
const READ_TO: f64 = 2.6;
/// Seconds the reading keeps clear of the next strong onset.
const CLEAR: f64 = 0.02;

/// Pitch and unison of one accepted strike.
#[derive(Clone, Debug, PartialEq)]
pub struct StrikeReading {
    /// The key struck.
    pub key: Key,
    /// Its target in Hz.
    pub target: f64,
    /// Nominal fundamental in Hz, worked out from the partial read.
    pub frequency: f64,
    /// The partial read, and its frequency in Hz.
    pub partial: usize,
    /// Frequency of that partial in Hz.
    pub partial_frequency: f64,
    /// Offset from the target.
    pub cents: f64,
    /// Standard deviation of `cents`, when the strike was long enough to tell.
    pub sigma: Option<f64>,
    /// Frequency of that partial read alone, in Hz. The others leave out the swing that beating strings give it.
    pub alone: f64,
    /// Whether its strings are at different pitches.
    pub strings: Strings,
    /// Steadiness of the unison.
    pub unison: Unison,
    /// Seconds of sound after the onset.
    pub seconds: f64,
}

impl StrikeReading {
    /// How far the key is from being done, in cents: its offset plus a share of the beat depth.
    pub fn score(&self) -> f64 {
        self.cents.abs() + 1.5 * self.unison.depth
    }
}

/// Beating of the strings of one key, from its strongest partials.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Unison {
    /// Middle beat depth of the partials read, peak to peak in dB.
    pub depth: f64,
    /// Beats per second when one steady beat stands out, else 0.
    pub rate: f64,
    /// The partial that beat was heard on, 0 for none.
    pub partial: usize,
    /// Share of that partial's wobble that is the beat.
    pub share: f64,
    /// Spread of the strings in cents that the beat amounts to, 0 when none stands out.
    pub spread_cents: f64,
    /// Seconds listened to.
    pub seconds: f64,
}

impl Unison {
    /// Too little beating to hear.
    pub fn is_clean(&self) -> bool {
        self.depth < 1.5
    }
}

pub(super) fn read(
    work: &mut Workspace,
    slopes: &mut SlopeReader,
    x: &[f32],
    spectra: &Spectra,
    info: &SegmentInfo,
    options: &StrikeOptions,
    score: &KeyScore,
) -> StrikeReading {
    let (sr, on, len) = (spectra.sample_rate, spectra.onset, x.len() as i64);
    let (key, target) = (score.key, score.target);
    let after = |seconds: f64| on + samples(seconds, sr);

    let from = after(0.04);
    let segment_len = (spectra.available - samples(0.04, sr))
        .min(samples(if target > 1000.0 { 0.35 } else { 0.9 }, sr));
    let segment = work.windowed(x, from, segment_len.max(2048) as usize);

    // read the key's own partial; when it is weak, the strongest of the first four instead
    let b = options.tuning.inharmonicity_or_typical(key);
    let ratio = |k: usize| partial_ratio(k as f64, b);
    let own = key.read_partial();
    let mut k = own;
    if score
        .slots
        .iter()
        .find(|s| s.k == k)
        .is_none_or(|s| s.snr < 12.0)
    {
        k = strongest(score.slots.iter().filter(|s| s.k <= 4)).map_or(k, |s| s.k);
    }

    // The reading is the partial's power-weighted frequency up to the end of the strike, so a beating unison reads the
    // same whatever its phase. The same partial is read on every strike of a key: a switch moves the reading by the
    // error of the assumed inharmonicity, so another one is used only when the key's own is 30 dB down.
    let stop = info
        .beat_end
        .map_or(len, |end| end as i64 - samples(CLEAR, sr));
    let read_from = after(READ_FROM).min(len);
    let read_to = len.min(stop).min(after(READ_TO)).max(read_from);
    let sound = &x[read_from as usize..read_to as usize];
    let mut slope = |k: usize| -> Option<SlopeReading> {
        let peak = find_peak(&segment, sr, target * ratio(k), 45.0);
        slopes
            .read(sound, sr, peak.frequency, target)
            .filter(|r| cents(r.frequency, peak.frequency).abs() < 30.0)
    };
    let mut reading = slope(k);
    if k != own
        && let Some(first) = slope(own)
        && reading.is_none_or(|r| first.weight > r.weight * 1e-3)
    {
        k = own;
        reading = Some(first);
    }

    let (partial_frequency, sigma) = match reading {
        Some(r) => (r.frequency, Some(r.sigma())),
        None => {
            // too short for the precise reading: the plain peak, and how far it moves between two halves
            let Peak { frequency, .. } = find_peak(&segment, sr, target * ratio(k), 45.0);
            let half = segment_len.div_euclid(2).max(1024);
            let sigma = (from + 2 * half <= len).then(|| {
                let [first, second] = [from, from + half].map(|at| {
                    find_peak(&work.windowed(x, at, half as usize), sr, frequency, 30.0).frequency
                });
                (cents(first, second).abs() / 4.0).hypot(0.05)
            });
            (frequency, sigma)
        }
    };
    let alone = partial_frequency;
    let before = &x[..(on - samples(CLEAR, sr)).max(0) as usize];
    let (partial_frequency, sigma, strings) = read_sound(before, sound, sr, k, alone, b)
        .filter(|(all, _)| cents(all.frequency, alone).abs() < 30.0)
        .map_or((alone, sigma, Strings::default()), |(all, strings)| {
            (all.frequency, Some(all.sigma), strings)
        });
    let frequency = partial_frequency / ratio(k);
    let offset = match options.tuning.reference {
        CentsReference::NominalFundamental => cents(frequency, target),
        CentsReference::ReportedPartial => {
            let reported = key.reported_partial();
            cents(
                partial_frequency * ratio(reported) / ratio(k),
                reported as f64 * target,
            )
        }
    };

    // the unison, on the three strongest partials
    let beats_from = after(0.07);
    let beats_to = stop.min(after(READ_TO));
    let mut clear: Vec<&Slot> = score
        .slots
        .iter()
        .filter(|s| (s.bin as f64) * spectra.bin_hz < 4500.0)
        .collect();
    clear.sort_by(|a, b| b.snr.total_cmp(&a.snr));
    clear.truncate(3);
    let mut unison = Unison {
        seconds: (beats_to - beats_from).max(0) as f64 / sr,
        ..Unison::default()
    };
    if let Some(first) = clear.first() {
        let frequencies: [f64; 3] =
            std::array::from_fn(|i| clear.get(i).unwrap_or(first).bin as f64 * spectra.bin_hz)
                .map(|f| find_peak(&segment, sr, f, 20.0).frequency);
        if let Some(beats) = beating(work, x, sr, frequencies, beats_from, beats_to) {
            let beats = &beats[..clear.len()];
            let mut depths: Vec<f64> = beats.iter().map(|b| b.depth).collect();
            unison.depth = crate::math::upper_median(&mut depths).unwrap_or(0.0);
            let (slot, top) = clear
                .iter()
                .zip(beats)
                .reduce(|a, b| {
                    if b.1.share * b.1.depth > a.1.share * a.1.depth {
                        b
                    } else {
                        a
                    }
                })
                .expect("at least one partial");
            if top.share > 0.3 && top.depth > 1.2 {
                unison.rate = top.rate;
                unison.partial = slot.k;
                unison.share = top.share;
                unison.spread_cents = cents(frequency + top.rate / slot.k as f64, frequency);
            }
        }
    }

    StrikeReading {
        key,
        target,
        frequency,
        partial: k,
        partial_frequency,
        cents: offset,
        sigma,
        alone,
        strings,
        unison,
        seconds: spectra.available as f64 / sr,
    }
}
