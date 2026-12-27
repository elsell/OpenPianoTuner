//! Follows one key while its pin is turned.
//!
//! The tech strikes one key again and again while turning its pin and wants the number to move with the pin, without
//! waiting for the strike check. For the followed key only:
//! 1. An onset whose spectrum holds the key's partials (the measured one clearly up and rising, a second one too, and no
//!    lower note whose harmonic lands on it) is read a quarter second after the onset.
//! 2. It is read again at one second.
//! 3. While the note rings, every block of sound moves the reading on. A sound that is not the key never moves it, and
//!    neither does one that is: only a strike starts the number moving ([`crate::struck`]), and when its ring is over, or
//!    another sound comes in louder over it, the number stands until the next strike.
//!
//! Every reading is of all the string's partials together ([`crate::together`]), so that strings beating against each
//! other don't move the number and a pin does.
//!
//! Readings are in the same cents as the logged strike the follower was set with.

use std::collections::VecDeque;

use crate::key::{Key, partial_ratio, typical_inharmonicity};
use crate::math::{cents, samples};
use crate::onset::{Onset, SampleRing};
use crate::spectrum::Workspace;
use crate::strike::StrikeReading;
use crate::struck::{self, BEFORE, Struck};
use crate::together::{AT_ODDS, Common, FIND_IN, Together};
use crate::tone::{Peak, find_peak, frame_seconds, power_at, powers_at};
use crate::detector::BLOCK;

/// Seconds after the onset before reading (hammer).
const READ_FROM: f64 = 0.1;
/// Seconds of sound the first reading needs; more in the low bass.
const FAST_DATA: f64 = 0.15;
/// Seconds after the onset for the refined reading.
const REFINE_AT: f64 = 1.0;
/// The key is taken as let go when its partial falls this many dB within this time, and as still down when it comes
/// back to within `DAMPER_BACK` dB (a beat null).
const DAMPER_DROP: f64 = 9.0;
const DAMPER_WITHIN: f64 = 0.15;
const DAMPER_BACK: f64 = 4.0;
/// Seconds after any onset with no live update.
const FREEZE: f64 = 0.1;
/// A weak onset this soon after a read strike is part of it.
const MERGE: f64 = 0.4;
/// Cents the number may be off a strike that was just judged before it is read again.
const ASTRAY: f64 = 4.0;
/// Strike readings less sure than this (cents) are not shown.
pub(crate) const ROUGH: f64 = 3.0;
/// The gate: SNR of the measured partial, rise of the key's partials, SNR and rise of a second (odd) one, all in dB.
const GATE_SNR: f64 = 15.0;
const GATE_RISE: f64 = 2.0;
const COMPANION_SNR: f64 = 10.0;
const ODD_RISE: f64 = 1.5;
/// The veto: a lower note's partial this clear, rising this much, and within this many dB of the followed one.
const LOWER_SNR: f64 = 12.0;
const LOWER_RISE: f64 = 6.0;
const LOWER_WITHIN: f64 = 20.0;
/// Cents the partial may have moved since the last reading.
pub(crate) const MAX_MOVE: f64 = 25.0;
/// The live track needs this SNR, and holds this far below the loudest level since the strike.
const LIVE_SNR: f64 = 12.0;
const LIVE_DROP: f64 = 36.0;
/// Seconds that the key stays up, or too little of the ring is left, before the ring is over.
const OVER_AFTER: f64 = 0.6;
/// Seconds the number goes back when another sound came in.
const TAKE_BACK: f64 = 0.25;
/// After another sound the number goes on only from where it was, within this many cents over this many seconds.
const RESUMES_WITHIN: f64 = 3.0;
const RESUMED_AFTER: f64 = 0.6;
/// Seconds after the onset by which a sound must have shown that it was struck.
const STRUCK_WITHIN: f64 = 0.7;
/// Seconds more that are only listened to when that sound was struck but wasn't taken for the key.
const HUSHED_FOR: f64 = 0.35;
/// Seconds of another sound after which the number stands until the next strike.
const DISTURBED_LONG: f64 = 1.2;
/// Rise at the partial just after a foreign onset that makes the live window restart, and seconds until it may.
const DISTURBED_RISE: f64 = 1.5;
const DISTURBED_FOR: f64 = 0.3;

/// The key to follow, as a logged strike read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowTarget {
    /// The key.
    pub key: Key,
    /// The partial its strikes are read on.
    pub partial: usize,
    /// Frequency of that partial in Hz, and the cents shown for it.
    pub partial_frequency: f64,
    /// Cents of the logged strike.
    pub cents: f64,
    /// Measured inharmonicity, if known.
    pub inharmonicity: Option<f64>,
    /// Onset of the logged strike (absolute sample) if it may still be ringing.
    pub onset: Option<i64>,
}

impl FollowTarget {
    /// Follows the key of a strike that was just read.
    pub fn from_reading(
        reading: &StrikeReading,
        inharmonicity: Option<f64>,
        onset: i64,
    ) -> FollowTarget {
        FollowTarget {
            key: reading.key,
            partial: reading.partial,
            partial_frequency: reading.partial_frequency,
            cents: reading.cents,
            inharmonicity,
            onset: Some(onset),
        }
    }
}

/// A strike of the followed key, read without waiting for the strike check.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowStrike {
    /// Onset of the strike, absolute sample.
    pub onset: i64,
    /// Offset from the target.
    pub cents: f64,
    /// Standard deviation of `cents`.
    pub sigma: f64,
    /// Frequency of the partial in Hz.
    pub frequency: f64,
    /// How far the partials disagree, in cents.
    pub apart: f64,
    /// Seconds from the onset to this reading.
    pub latency: f64,
}

/// The number while the note rings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowLive {
    /// Absolute sample of this value.
    pub at: i64,
    /// The tracked offset from the target: what to show.
    pub cents: f64,
    /// Standard deviation of `cents`.
    pub sigma: f64,
    /// How far the partials disagree, in cents.
    pub apart: f64,
    /// Height of the partials above the sound between them in dB.
    pub snr: f64,
    /// Frequency of the partial in Hz.
    pub frequency: f64,
    /// Partials read.
    pub partials: usize,
}

/// Why the number went back to an earlier value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepBack {
    /// A new sound had already leaked into the last values.
    NewSound,
    /// The key was let go and the damper pulled the last values.
    Released,
}

/// Why an onset was not taken for the followed key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotFollowed {
    /// The measured partial is not clear enough (dB).
    WeakPartial(f64),
    /// The key's partials did not rise (dB).
    NotRising(f64),
    /// Its odd partials did not rise: perhaps a note an octave up.
    OddPartialsMissing,
    /// No second partial of the key.
    NoSecondPartial,
    /// A lower note has a partial there (Hz).
    LowerNote(f64),
    /// It holds or wavers like a voice.
    NotStruck,
}

/// What following a key produced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowEvent {
    /// First reading of a strike.
    Fast(FollowStrike),
    /// Better reading of the same strike.
    Refined(FollowStrike),
    /// A strike whose partials disagree too much to show a reading.
    Rough(FollowStrike),
    /// The number while the note rings.
    Live(FollowLive),
    /// The number goes back to `cents` and holds.
    Back {
        /// The value to show.
        cents: f64,
        /// Why.
        cause: StepBack,
    },
    /// Another sound.
    Skipped {
        /// Its onset, absolute sample.
        onset: i64,
        /// What gave it away.
        why: NotFollowed,
    },
}

#[derive(Clone, Copy, Debug)]
struct Followed {
    key: Key,
    partial: usize,
    /// Frequency of the partial when the key was set.
    set_frequency: f64,
    inharmonicity: f64,
    fundamental: f64,
    /// The reference: this frequency reads as these cents.
    reference: f64,
    reference_cents: f64,
}

#[derive(Clone, Copy, Debug)]
struct Heard {
    at: i64,
    strong: bool,
    done: bool,
    /// The next strong onset ends this one.
    cut: Option<i64>,
    /// The check for a disturbance at the partial was made; it found one; the live track waits for the gate.
    checked: bool,
    disturbed: bool,
    holds: bool,
    gated: bool,
    matched: bool,
}

/// Follows one key through the stream of an onset detector.
#[derive(Clone, Debug)]
pub struct Follower {
    sample_rate: f64,
    followed: Option<Followed>,
    /// Tracked frequency of the partial.
    frequency: f64,
    /// The number shown.
    value: Option<f64>,
    /// The live window never reaches back past this sample.
    window_start: Option<i64>,
    /// The string's partials, once found.
    together: Option<Together>,
    last_onset: Option<i64>,
    last_strong: Option<i64>,
    onsets: Vec<Heard>,
    /// Onset of the last strike that was read.
    strike: Option<i64>,
    /// Recent live values.
    history: VecDeque<(i64, f64)>,
    /// Loudest live level since the strike.
    peak_level: f64,
    /// Short-window levels of the last 0.35 s.
    levels: VecDeque<(i64, f64)>,
    /// Level before the damper fell.
    damped: Option<f64>,
    /// The number before it waited for another sound to go, until it has gone on from there.
    resumes_at: Option<f64>,
    /// When that other sound was last heard.
    resumed: i64,
    /// Until here the number stands, though the string is listened to.
    hushed: i64,
    /// Since when there is nothing to read.
    faint: Option<i64>,
    work: Workspace,
    sound: Vec<f32>,
    heard: Vec<f32>,
    segment: Vec<f64>,
}

/// Level of one frequency in a windowed segment, in dB per sample.
fn level(segment: &[f64], sample_rate: f64, frequency: f64) -> f64 {
    level_of(power_at(segment, sample_rate, frequency), segment.len())
}

fn level_of(power: f64, len: usize) -> f64 {
    10.0 * (power + 1e-30).log10() - 20.0 * (len as f64).log10()
}

impl Follower {
    /// A follower for a stream of this sample rate, following nothing yet.
    pub fn new(sample_rate: f64) -> Follower {
        Follower {
            sample_rate,
            followed: None,
            frequency: 0.0,
            value: None,
            window_start: None,
            together: None,
            last_onset: None,
            last_strong: None,
            onsets: Vec::new(),
            strike: None,
            history: VecDeque::new(),
            peak_level: f64::NEG_INFINITY,
            levels: VecDeque::new(),
            damped: None,
            resumes_at: None,
            resumed: 0,
            hushed: 0,
            faint: None,
            work: Workspace::default(),
            sound: Vec::new(),
            heard: Vec::new(),
            segment: Vec::new(),
        }
    }

    /// The key followed and the partial it is read on.
    pub fn following(&self) -> Option<(Key, usize)> {
        self.followed.map(|t| (t.key, t.partial))
    }

    /// Follows a key from now on. `ring` is the detector's.
    pub fn follow(&mut self, target: FollowTarget, ring: &SampleRing) {
        let same = self.following() == Some((target.key, target.partial));
        let inharmonicity = target
            .inharmonicity
            .unwrap_or_else(|| typical_inharmonicity(f64::from(target.key.number())));
        self.followed = Some(Followed {
            key: target.key,
            partial: target.partial,
            set_frequency: target.partial_frequency,
            inharmonicity,
            fundamental: target.partial_frequency
                / partial_ratio(target.partial as f64, inharmonicity),
            reference: target.partial_frequency,
            reference_cents: target.cents,
        });
        if !same {
            self.frequency = target.partial_frequency;
            self.value = None;
            self.window_start = None;
            self.together = None;
            self.strike = None;
        }
        if let Some(onset) = target.onset
            && self.window_start.is_none_or(|start| start < onset)
        {
            // the strike that set the key is still ringing
            let t = self.followed.expect("just set");
            self.go_on_from(&t, ring, onset, target.partial_frequency);
        }
    }

    /// Takes a newer logged reading of the same partial as the reference, with no jump. When the number has gone astray from
    /// that strike, it is read again from the strike's onset.
    pub fn set_reference(
        &mut self,
        partial_frequency: f64,
        cents_read: f64,
        onset: i64,
        ring: &SampleRing,
    ) {
        let Some(t) = &mut self.followed else { return };
        t.reference = partial_frequency;
        t.reference_cents = cents_read;
        let t = *t;
        let newer = self.strike.is_some_and(|at| at > onset + samples(DISTURBED_FOR / 3.0, self.sample_rate));
        let unread = self.window_start.is_none() || self.strike.is_none_or(|at| at < onset);
        if !newer && (unread || cents(self.frequency, partial_frequency).abs() > ASTRAY) {
            self.together = None;
            self.go_on_from(&t, ring, onset, partial_frequency);
        }
    }

    /// Goes on from a strike that was judged while it rings.
    fn go_on_from(&mut self, t: &Followed, ring: &SampleRing, onset: i64, frequency: f64) {
        self.window_start = Some(onset + samples(READ_FROM, self.sample_rate));
        (self.strike, self.faint, self.resumes_at, self.hushed) = (Some(onset), None, None, 0);
        self.peak_level = f64::NEG_INFINITY;
        self.frequency = frequency;
        self.value = Some(t.reference_cents + cents(frequency, t.reference));
        let cut = self.last_strong.filter(|at| *at > onset).unwrap_or(i64::MAX);
        let read = self.read_strike(t, ring, onset, ring.position().min(cut), frequency);
        if let Some(read) = read.filter(|r| cents(r.frequency, frequency).abs() <= MAX_MOVE) {
            self.frequency = read.frequency;
        }
    }

    /// Stops following.
    pub fn release(&mut self) {
        self.followed = None;
        self.value = None;
        self.strike = None;
        self.onsets.clear();
    }

    fn samples(&self, seconds: f64) -> i64 {
        samples(seconds, self.sample_rate)
    }

    /// Frequency of the followed key's partial `j`, scaled by the tracked pitch.
    fn partial(&self, t: &Followed, j: usize) -> f64 {
        t.fundamental
            * partial_ratio(j as f64, t.inharmonicity)
            * (self.frequency / t.set_frequency)
    }

    /// Level between the partials around `f`: the mean of the two quietest of four places.
    fn floor(&self, t: &Followed, segment: &[f64], f: f64) -> f64 {
        let places = [-0.4, -0.6, 0.4, 0.6].map(|d| f + d * t.fundamental);
        let powers = powers_at(segment, self.sample_rate, places);
        let mut levels: [f64; 4] = std::array::from_fn(|i| {
            if places[i] > 20.0 {
                level_of(powers[i], segment.len())
            } else {
                f64::INFINITY
            }
        });
        levels.sort_by(f64::total_cmp);
        match levels {
            [f64::INFINITY, ..] => -200.0,
            [a, f64::INFINITY, ..] => a,
            [a, b, ..] => (a + b) / 2.0,
        }
    }

    /// Tells the follower that the detector found an onset.
    pub fn onset(&mut self, onset: Onset, emit: &mut dyn FnMut(FollowEvent)) {
        if self.followed.is_none() {
            return;
        }
        let strong = onset.is_strong();
        self.last_onset = Some(onset.at);
        if strong {
            self.last_strong = Some(onset.at);
            self.damped = None; // the key is down again
            self.levels.clear();
        }
        // The detector reports an onset a little after it starts, and values read since then took in the new sound: the
        // number goes back to what it was just before.
        if self.history.back().is_some_and(|h| h.0 > onset.at) {
            while self.history.back().is_some_and(|h| h.0 > onset.at) {
                self.history.pop_back();
            }
            if let (Some(&(_, before)), Some(value)) = (self.history.back(), self.value)
                && before != value
            {
                self.value = Some(before);
                emit(FollowEvent::Back {
                    cents: before,
                    cause: StepBack::NewSound,
                });
            }
        }
        if strong {
            for heard in self.onsets.iter_mut().filter(|o| !o.done) {
                heard.cut = Some(onset.at);
            }
        }
        self.onsets.push(Heard {
            at: onset.at,
            strong,
            done: false,
            cut: None,
            checked: false,
            disturbed: false,
            holds: false,
            gated: false,
            matched: false,
        });
        if self.onsets.len() > 8 {
            self.onsets.remove(0);
        }
    }

    /// Does the sound that started at `onset` carry the followed key?
    fn gate(
        &mut self,
        t: &Followed,
        ring: &SampleRing,
        onset: i64,
        now: i64,
    ) -> Result<Peak, NotFollowed> {
        let sr = self.sample_rate;
        let after = ring.get(onset + self.samples(READ_FROM), now);
        let before = ring.get(onset - self.samples(0.3), onset - self.samples(0.02));
        let after = self.work.windowed(&after, 0, after.len());
        let before = self.work.windowed(&before, 0, before.len());
        let peak = find_peak(&after, sr, self.frequency, MAX_MOVE);
        let peak_level = level(&after, sr, peak.frequency);
        let snr = peak_level - self.floor(t, &after, peak.frequency);
        // at the edge of the search it is another sound's skirt, not a peak
        let edge = cents(peak.frequency, self.frequency).abs() > MAX_MOVE - 1.0;
        if edge || !(snr >= GATE_SNR) {
            return Err(NotFollowed::WeakPartial(snr));
        }

        // A strike raises the key's partials together. One alone can fall while the strings beat, so the sum counts.
        let highest = (0.45 * sr).min(6000.0);
        let power = |level: f64| 10f64.powf(level / 10.0);
        let (mut sum_after, mut sum_before, mut odd_after, mut odd_before) = (0.0, 0.0, 0.0, 0.0);
        let mut companion = false;
        for j in 1..=8 {
            let own = j == t.partial;
            let f = if own {
                peak.frequency
            } else {
                self.partial(t, j)
            };
            if f > highest || f < 25.0 {
                continue;
            }
            let found = if own {
                peak
            } else {
                find_peak(&after, sr, f, 30.0)
            };
            let (l_after, l_before) = (
                level(&after, sr, found.frequency),
                level(&before, sr, found.frequency),
            );
            let snr = l_after - self.floor(t, &after, found.frequency);
            if snr < 6.0 {
                continue;
            }
            sum_after += power(l_after);
            sum_before += power(l_before);
            companion |= !own && snr >= COMPANION_SNR;
            if j % 2 == 1 {
                odd_after += power(l_after);
                odd_before += power(l_before);
            }
        }
        let rise = 10.0 * (sum_after / (sum_before + 1e-30)).log10();
        if !(rise >= GATE_RISE) {
            return Err(NotFollowed::NotRising(rise));
        }
        if t.partial.is_multiple_of(2)
            && !(odd_after > 0.0 && 10.0 * (odd_after / (odd_before + 1e-30)).log10() >= ODD_RISE)
        {
            return Err(NotFollowed::OddPartialsMissing);
        }
        let out_of_range = self.partial(t, if t.partial == 1 { 2 } else { 1 }) > highest;
        if !companion && !out_of_range {
            return Err(NotFollowed::NoSecondPartial);
        }

        // a lower note whose 2nd or 3rd harmonic falls on the followed key
        for m in [2, 3] {
            for j in (1..m * t.partial).filter(|j| j % m != 0) {
                let f = self.frequency * j as f64 / (m * t.partial) as f64;
                if f < 40.0 {
                    continue;
                }
                let too_close = (8.0 * sr / after.len() as f64).max(0.15 * t.fundamental);
                if (1..t.partial + 2).any(|i| (f - self.partial(t, i)).abs() < too_close) {
                    continue;
                }
                let found = find_peak(&after, sr, f, 40.0);
                if cents(found.frequency, f).abs() > 36.0 {
                    continue; // the search ran to its edge: a neighbour's skirt, not a peak
                }
                let l = level(&after, sr, found.frequency);
                let snr = l - self.floor(t, &after, found.frequency);
                if snr >= LOWER_SNR
                    && l - level(&before, sr, found.frequency) >= LOWER_RISE
                    && l >= peak_level - LOWER_WITHIN
                {
                    return Err(NotFollowed::LowerNote(found.frequency));
                }
            }
        }
        Ok(peak)
    }

    /// Reads a strike from its onset up to `to`, its measured partial seen near `frequency`.
    fn read_strike(
        &mut self,
        t: &Followed,
        ring: &SampleRing,
        onset: i64,
        to: i64,
        frequency: f64,
    ) -> Option<Common> {
        let from = onset + self.samples(READ_FROM);
        // the string found before, unless this strike shows more of its partials
        ring.copy_into(from, to.min(from + self.samples(FIND_IN)), &mut self.sound);
        let known = self.together.take();
        let mut together = match known {
            Some(known) if known.is_full() => known,
            known => {
                let found = Together::find(
                    &self.sound,
                    self.sample_rate,
                    t.partial,
                    frequency,
                    t.inharmonicity,
                );
                match known {
                    Some(known) if known.count() >= found.count() => known,
                    _ if found.is_empty() => return None,
                    _ => found,
                }
            }
        };
        let before = together.clone();
        together.strike(frequency);
        let quiet = onset - self.samples(0.02);
        ring.copy_into(quiet - together.watched_len() as i64, quiet, &mut self.sound);
        ring.copy_into(from, to, &mut self.heard);
        together.begin(&self.sound, &self.heard);
        let read = together.read()?;
        let sound = read.sigma <= ROUGH && cents(read.frequency, frequency).abs() <= MAX_MOVE;
        // what made no sense teaches nothing about the string
        self.together = Some(if sound { together } else { before });
        Some(read)
    }

    /// Call after each block of sound went into the detector.
    pub fn step(&mut self, ring: &SampleRing, emit: &mut dyn FnMut(FollowEvent)) {
        let Some(t) = self.followed else { return };
        for i in 0..self.onsets.len() {
            if !self.onsets[i].done {
                self.step_onset(&t, ring, i, emit);
            }
        }
        let (now, keep) = (ring.position(), 3.0 * self.sample_rate);
        self.onsets
            .retain(|o| !o.done || ((now - o.at) as f64) < keep);
        self.step_live(&t, ring, emit);
    }

    /// Leaves out the sound that began at `onset` until it has mostly gone. One that was struck may still turn out to be the
    /// key: what rings then is read. After any other the number only goes on from where it was.
    fn wait_out(&mut self, onset: i64, struck: bool) {
        let restart = onset + self.samples(DISTURBED_FOR);
        if struck {
            self.window_start = Some(self.window_start.map_or(restart, |start| start.max(restart)));
            (self.faint, self.resumes_at, self.peak_level) = (None, None, f64::NEG_INFINITY);
            self.hushed = restart + self.samples(HUSHED_FOR);
            if let Some(together) = &mut self.together {
                together.forget_loudness();
            }
            return;
        }
        if let (Some(start), Some(value)) = (self.window_start, self.value) {
            self.window_start = Some(start.max(restart));
            self.resumes_at.get_or_insert(value);
        }
    }

    /// Reads one onset when enough of it has been heard.
    fn step_onset(
        &mut self,
        t: &Followed,
        ring: &SampleRing,
        index: usize,
        emit: &mut dyn FnMut(FollowEvent),
    ) {
        let (sr, now) = (self.sample_rate, ring.position());
        let mut o = self.onsets[index];
        // a weak onset soon after a strike that was read belongs to that strike (a bounce, the soundboard)
        if !o.strong
            && self
                .strike
                .is_some_and(|strike| o.at > strike && o.at - strike < self.samples(MERGE))
        {
            // it no longer keeps the number still either
            (self.onsets[index].done, self.onsets[index].holds) = (true, false);
            return;
        }
        let end = o.cut.map_or(i64::MAX, |cut| cut - self.samples(0.02));
        let latency = (now - o.at) as f64 / sr;
        let read_from = o.at + self.samples(READ_FROM);

        // did this sound put energy at the partial? If so the live track waits until the gate decides
        if !o.checked && now >= o.at + self.samples(FREEZE) {
            o.checked = true;
            let f = self.frequency;
            let mut level_between = |from: i64, to: i64| {
                ring.copy_into(from, to, &mut self.sound);
                self.work
                    .windowed_into(&self.sound, 0, self.sound.len(), &mut self.segment);
                level(&self.segment, sr, f)
            };
            let after = level_between(o.at, o.at + samples(0.1, sr));
            let before = level_between(o.at - samples(0.12, sr), o.at - samples(0.02, sr));
            o.disturbed = after - before >= DISTURBED_RISE;
            o.holds |= o.disturbed;
        }

        // More data in the bass (about 16 periods, up to 0.25 s): a short look at a low note lets a passing sound through.
        let data = (16.0 / t.fundamental)
            .clamp(FAST_DATA, 0.25)
            .max(1.6 * frame_seconds(t.fundamental));
        let ready = o.at + self.samples(READ_FROM + data);
        if !o.gated && now >= ready {
            if end < ready {
                (o.done, o.holds) = (true, false); // cut short by the next strike
                self.onsets[index] = o;
                return;
            }
            let mut heard = self.gate(t, ring, o.at, now.min(end));
            // it may be the key, but a string has to have been struck
            if heard.is_ok() && !self.struck(ring, o.at, now.min(end)) {
                if now <= end && now < o.at + self.samples(STRUCK_WITHIN) {
                    self.onsets[index] = o;
                    return;
                }
                heard = Err(NotFollowed::NotStruck);
            }
            (o.gated, o.holds) = (true, false);
            match heard {
                Err(why) => {
                    o.done = true;
                    if o.disturbed {
                        let struck = why != NotFollowed::NotStruck && self.struck(ring, o.at, now.min(end));
                        self.wait_out(o.at, struck);
                    }
                    self.onsets[index] = o;
                    emit(FollowEvent::Skipped { onset: o.at, why });
                    return;
                }
                Ok(peak) => {
                    let read = self.read_strike(t, ring, o.at, now.min(end), peak.frequency);
                    let near = |r: &Common| cents(r.frequency, peak.frequency).abs() <= MAX_MOVE;
                    let Some(read) = read.filter(near) else {
                        o.done = true;
                        self.onsets[index] = o;
                        return;
                    };
                    if read.sigma > ROUGH || read.apart > 2.0 * AT_ODDS {
                        o.done = true;
                        self.onsets[index] = o;
                        self.wait_out(o.at, true);
                        emit(FollowEvent::Rough(strike_reading(t, o.at, &read, latency)));
                        return;
                    }
                    (self.window_start, self.hushed) = (Some(read_from), 0);
                    (self.strike, self.faint, self.resumes_at) = (Some(o.at), None, None);
                    self.peak_level = f64::NEG_INFINITY;
                    o.matched = true;
                    self.onsets[index] = o;
                    let strike = strike_reading(t, o.at, &read, latency);
                    self.frequency = read.frequency;
                    self.value = Some(strike.cents);
                    self.history.push_back((now, strike.cents));
                    emit(FollowEvent::Fast(strike));
                }
            }
        }
        if o.matched && (now >= o.at + self.samples(REFINE_AT) || end <= now) {
            o.done = true;
            if self.window_start.is_some()
                && let Some(read) = self.together.as_ref().and_then(Together::read)
            {
                emit(FollowEvent::Refined(strike_reading(t, o.at, &read, latency)));
            }
        }
        self.onsets[index] = o;
    }

    /// Whether the sound that began at `onset` has shown by `to` that it was struck.
    fn struck(&mut self, ring: &SampleRing, onset: i64, to: i64) -> bool {
        let before = self.samples(BEFORE + 0.1);
        ring.copy_into(onset - before, to, &mut self.sound);
        struck::look(&mut self.work, &self.sound, self.sample_rate, before as usize).is_ok_and(|s| s.score() > Struck::LIKELY)
    }

    /// The number stands from here on, until the next strike.
    fn end_ring(&mut self) {
        (self.window_start, self.faint, self.resumes_at) = (None, None, None);
    }

    /// Moves the number with the ringing note.
    fn step_live(&mut self, t: &Followed, ring: &SampleRing, emit: &mut dyn FnMut(FollowEvent)) {
        let (sr, now) = (self.sample_rate, ring.position());
        if self.onsets.iter().any(|o| o.holds)
            || self
                .last_onset
                .is_some_and(|at| now < at + self.samples(FREEZE))
        {
            return;
        }
        let Some(window_start) = self.window_start else {
            return;
        }; // nothing read yet
        let Some(together) = &mut self.together else {
            return;
        };
        let need = (together.frame() + BLOCK) as i64;
        if now - need < window_start {
            return;
        }
        // the last 40 ms alone, for the damper
        ring.copy_into(now - samples(0.04, sr), now, &mut self.sound);
        self.work
            .windowed_into(&self.sound, 0, self.sound.len(), &mut self.segment);
        let short = level_of(together.power_in(&self.segment), self.segment.len());
        let up = self.damper_fell(now, short, emit);
        let over = self.samples(OVER_AFTER);
        if up {
            if now - *self.faint.get_or_insert(now) > over {
                self.end_ring();
            }
            return;
        }
        let Some(together) = &mut self.together else {
            return;
        };
        let hop = together.hop() as i64;
        for later in (0..BLOCK as i64 / hop).rev() {
            let at = now - later * hop;
            ring.copy_into(at - hop - together.frame() as i64, at, &mut self.sound);
            together.step(&self.sound);
        }
        let Some(read) = together.read() else { return };
        if together.is_fed() {
            let from = now - self.samples(TAKE_BACK);
            let before = self.history.iter().rfind(|h| h.0 <= from).or(self.history.front()).map(|h| h.1);
            self.end_ring();
            if let Some(cents) = before.filter(|b| self.value != Some(*b)) {
                self.value = Some(cents);
                emit(FollowEvent::Back { cents, cause: StepBack::NewSound });
            }
            return;
        }
        let shown = t.reference_cents + cents(read.frequency, t.reference);
        if let Some(seconds) = together.disturbed_for() {
            // the number stands where it was before the other sound, and goes on from there when that has gone
            if self.resumes_at.is_none() && self.value.is_some_and(|v| v != shown) {
                self.value = Some(shown);
                emit(FollowEvent::Back { cents: shown, cause: StepBack::NewSound });
            }
            (self.resumes_at, self.resumed) = (Some(shown), now);
            if seconds > DISTURBED_LONG {
                self.end_ring();
            }
            return;
        }
        let partials = together.count();
        // late in the ring little is left of the string: hold the number
        let loud = 10.0 * (read.power + 1e-30).log10();
        self.peak_level = self.peak_level.max(loud);
        if !(read.snr >= LIVE_SNR) || loud < self.peak_level - LIVE_DROP {
            if now - *self.faint.get_or_insert(now) > over {
                self.end_ring();
            }
            return;
        }
        self.faint = None;
        if let Some(before) = self.resumes_at {
            // the other sound is still there if the number isn't where it was
            if (shown - before).abs() > RESUMES_WITHIN {
                return self.end_ring();
            }
            if now > window_start.max(self.resumed) + self.samples(RESUMED_AFTER) {
                self.resumes_at = None;
            }
        }
        if now < self.hushed {
            return;
        }
        self.value = Some(shown);
        self.frequency = read.frequency;
        self.history.push_back((now, shown));
        if self.history.len() > 40 {
            self.history.pop_front();
        }
        emit(FollowEvent::Live(FollowLive {
            at: now,
            cents: shown,
            sigma: read.sigma,
            apart: read.apart,
            snr: read.snr,
            frequency: read.frequency,
            partials,
        }));
    }

    /// The damper makes the partial fall much faster than a string decays, and readings taken meanwhile are pulled off
    /// pitch: go back to the last one before the fall and hold it. A deep beat null also dips fast but comes back.
    fn damper_fell(&mut self, now: i64, level: f64, emit: &mut dyn FnMut(FollowEvent)) -> bool {
        self.levels.push_back((now, level));
        while self
            .levels
            .front()
            .is_some_and(|l| l.0 < now - samples(0.35, self.sample_rate))
        {
            self.levels.pop_front();
        }
        if let Some(before) = self.damped {
            if level > before - DAMPER_BACK {
                self.damped = None;
                return false;
            }
            return true;
        }
        let span = now - self.samples(DAMPER_WITHIN)..=now - self.samples(0.03);
        let loudest = self
            .levels
            .iter()
            .filter(|l| span.contains(&l.0))
            .copied()
            .reduce(|a, b| if b.1 > a.1 { b } else { a });
        let Some((at, before)) = loudest.filter(|l| l.1 - level > DAMPER_DROP) else {
            return false;
        };
        self.damped = Some(before);
        if let (Some(i), Some(value)) = (self.history.iter().rposition(|h| h.0 <= at), self.value)
            && self.history[i].1 != value
        {
            let cents = self.history[i].1;
            self.value = Some(cents);
            self.history.truncate(i + 1);
            emit(FollowEvent::Back {
                cents,
                cause: StepBack::Released,
            });
        }
        true
    }
}

fn strike_reading(t: &Followed, onset: i64, read: &Common, latency: f64) -> FollowStrike {
    FollowStrike {
        onset,
        cents: t.reference_cents + cents(read.frequency, t.reference),
        sigma: read.sigma,
        frequency: read.frequency,
        apart: read.apart,
        latency,
    }
}
