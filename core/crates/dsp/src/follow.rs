//! Follows one key while its pin is turned.
//!
//! The tech strikes one key again and again while turning its pin and wants the number to move with the pin, without
//! waiting for the strike check. For the followed key only:
//! 1. An onset whose spectrum holds the key's partials (the measured one clearly up and rising, a second one too, and no
//!    lower note whose harmonic lands on it) is read a quarter second after the onset.
//! 2. It is read again at one second.
//! 3. While the note rings, a sliding 0.2 s window is read after every block and fed to a constant-rate Kalman tracker,
//!    whose measurement noise comes from the window's halves and wobble. A sound that is not the key never moves it.
//!
//! Readings are in the same cents as the logged strike the follower was set with.

use std::collections::VecDeque;

use crate::key::{Key, partial_ratio, typical_inharmonicity};
use crate::math::{cents, samples};
use crate::onset::{Onset, SampleRing};
use crate::spectrum::Workspace;
use crate::strike::StrikeReading;
use crate::tone::{Peak, SlopeReader, SlopeReading, find_peak, frame_seconds, power_at, powers_at};

/// Seconds after the onset before reading (hammer).
const READ_FROM: f64 = 0.1;
/// Seconds of sound the first reading needs; more in the low bass.
const FAST_DATA: f64 = 0.15;
/// Seconds after the onset for the refined reading.
const REFINE_AT: f64 = 1.0;
/// Live window, the shortest one used, and the one used while the strings beat (the short one follows the beats).
const WINDOW: f64 = 0.2;
const MIN_WINDOW: f64 = 0.12;
const LONG_WINDOW: f64 = 0.45;
/// Wobble in cents that marks beating, and how long the long window stays after it last showed.
const BEATING_WOBBLE: f64 = 0.4;
const BEATING_HOLD: f64 = 0.6;
/// The key is taken as let go when its partial falls this many dB within this time, and as still down when it comes
/// back to within `DAMPER_BACK` dB (a beat null).
const DAMPER_DROP: f64 = 9.0;
const DAMPER_WITHIN: f64 = 0.15;
const DAMPER_BACK: f64 = 4.0;
/// Seconds after any onset with no live update.
const FREEZE: f64 = 0.1;
/// A weak onset this soon after a read strike is part of it.
const MERGE: f64 = 0.4;
/// Tracker: process noise of the pitch's rate of change (cents^2/s^3), measurement noise floor (cents), how much wobble
/// counts toward that noise, and the fastest the pitch may move (cents/s).
const TRACK_NOISE: f64 = 60.0;
const MEASURE_FLOOR: f64 = 0.08;
const WOBBLE_NOISE: f64 = 1.5;
const MAX_RATE: f64 = 15.0;
/// A reading this many deviations (and `JUMP` cents) off the track needs `CONFIRM` readings in a row to be believed.
const OUTLIER: f64 = 4.0;
const JUMP: f64 = 1.5;
const CONFIRM: u32 = 3;
/// Windows with more wobble or uncertainty than this are no reading at all.
const MAX_WOBBLE: f64 = 1.2;
const MAX_SIGMA: f64 = 1.5;
/// Strike readings with more wobble than this are not shown.
const ROUGH_WOBBLE: f64 = 3.0;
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
const MAX_MOVE: f64 = 25.0;
/// The live track needs this SNR, and holds this far below the loudest level since the strike.
const LIVE_SNR: f64 = 12.0;
const LIVE_DROP: f64 = 24.0;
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
    /// Swing of the frequency within the reading in cents.
    pub wobble: f64,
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
    /// The reading of this window alone, and its standard deviation.
    pub window_cents: f64,
    /// Standard deviation of `window_cents`.
    pub sigma: f64,
    /// Swing of the frequency within the window in cents.
    pub wobble: f64,
    /// Height of the partial above the noise floor in dB.
    pub snr: f64,
    /// Frequency of the partial in Hz.
    pub frequency: f64,
    /// Seconds of sound in the window.
    pub window: f64,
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
}

/// What following a key produced.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowEvent {
    /// First reading of a strike.
    Fast(FollowStrike),
    /// Better reading of the same strike.
    Refined(FollowStrike),
    /// A strike whose strings swing too much to show a first reading; the live track takes over.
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

/// Constant-rate Kalman tracker of the pitch in cents.
#[derive(Clone, Copy, Debug)]
struct Track {
    x: f64,
    rate: f64,
    p00: f64,
    p01: f64,
    p10: f64,
    p11: f64,
}

impl Track {
    fn at(x: f64, variance: f64) -> Track {
        Track {
            x,
            rate: 0.0,
            p00: variance,
            p01: 0.0,
            p10: 0.0,
            p11: 4.0,
        }
    }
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
    track: Option<Track>,
    /// What the tracker last gave: when the shown value differs, something else set it.
    tracked: Option<f64>,
    /// Readings in a row off the track, with the last one's time and cents.
    off_track: (u32, i64, f64),
    last_live: i64,
    last_onset: Option<i64>,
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
    beating_until: i64,
    work: Workspace,
    slopes: SlopeReader,
    sound: Vec<f32>,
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
            track: None,
            tracked: None,
            off_track: (0, 0, 0.0),
            last_live: -1_000_000_000,
            last_onset: None,
            onsets: Vec::new(),
            strike: None,
            history: VecDeque::new(),
            peak_level: f64::NEG_INFINITY,
            levels: VecDeque::new(),
            damped: None,
            beating_until: 0,
            work: Workspace::default(),
            slopes: SlopeReader::default(),
            sound: Vec::new(),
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
            self.off_track.0 = 0;
            self.last_live = -1_000_000_000;
            self.strike = None;
        }
        if let Some(onset) = target.onset
            && self.window_start.is_none_or(|start| start < onset)
        {
            // the strike that set the key is still ringing: track it from there
            self.window_start = Some(onset + samples(READ_FROM, self.sample_rate));
            self.value = Some(target.cents);
            self.last_live = ring.position();
        }
    }

    /// Takes a newer logged reading of the same partial as the reference, with no jump.
    pub fn set_reference(&mut self, partial_frequency: f64, cents: f64) {
        if let Some(t) = &mut self.followed {
            t.reference = partial_frequency;
            t.reference_cents = cents;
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
        if !(snr >= GATE_SNR) {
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

    /// Reads the partial near `guess` over samples `from..to`.
    fn slope(
        &mut self,
        t: &Followed,
        ring: &SampleRing,
        from: i64,
        to: i64,
        guess: f64,
    ) -> Option<(SlopeReading, f64)> {
        ring.copy_into(from, to, &mut self.sound);
        self.slopes
            .read_with_wobble(&self.sound, self.sample_rate, guess, t.fundamental)
            .filter(|(r, _)| cents(r.frequency, guess).abs() <= 30.0)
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
            self.onsets[index].done = true;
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
            (o.gated, o.holds) = (true, false);
            match self.gate(t, ring, o.at, now.min(end)) {
                Err(why) => {
                    o.done = true;
                    if o.disturbed {
                        let restart = o.at + self.samples(DISTURBED_FOR);
                        self.window_start = Some(
                            self.window_start
                                .map_or(restart, |start| start.max(restart)),
                        );
                    }
                    self.onsets[index] = o;
                    emit(FollowEvent::Skipped { onset: o.at, why });
                    return;
                }
                Ok(peak) => {
                    let Some((reading, wobble)) =
                        self.slope(t, ring, read_from, now.min(end), peak.frequency)
                    else {
                        o.done = true;
                        self.onsets[index] = o;
                        return;
                    };
                    self.window_start = Some(read_from);
                    self.off_track.0 = 0;
                    self.strike = Some(o.at);
                    self.last_live = now;
                    o.matched = true;
                    self.onsets[index] = o;
                    let mut strike = strike_reading(t, o.at, &reading, wobble, latency);
                    if wobble > ROUGH_WOBBLE {
                        strike.cents =
                            t.reference_cents + cents(reading.frequency, t.set_frequency);
                        emit(FollowEvent::Rough(strike));
                        return;
                    }
                    self.frequency = reading.frequency;
                    self.value = Some(strike.cents);
                    self.peak_level = f64::NEG_INFINITY;
                    self.history.push_back((now, strike.cents));
                    emit(FollowEvent::Fast(strike));
                }
            }
        }
        if o.matched && (now >= o.at + self.samples(REFINE_AT) || end <= now) {
            o.done = true;
            let to = now.min(end).min(o.at + self.samples(REFINE_AT));
            let near = self.frequency;
            if let Some((reading, wobble)) = self
                .slope(t, ring, read_from, to, near)
                .filter(|r| r.1 <= ROUGH_WOBBLE)
            {
                emit(FollowEvent::Refined(strike_reading(
                    t, o.at, &reading, wobble, latency,
                )));
            }
        }
        self.onsets[index] = o;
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
        let frame = frame_seconds(t.fundamental);
        let from = window_start.max(now - self.samples(WINDOW.max(1.7 * frame)));
        if now - from < self.samples(MIN_WINDOW.max(1.6 * frame)) {
            return;
        }
        ring.copy_into(from, now, &mut self.sound);
        let mut segment = std::mem::take(&mut self.segment);
        self.work
            .windowed_into(&self.sound, 0, self.sound.len(), &mut segment);
        let loud = level(&segment, sr, self.frequency);
        let snr = loud - self.floor(t, &segment, self.frequency);
        // the last 40 ms alone, for the damper
        let short = self.sound.len().min(self.samples(0.04) as usize);
        self.work.windowed_into(
            &self.sound,
            (self.sound.len() - short) as i64,
            short,
            &mut segment,
        );
        self.segment = segment;
        if !(snr >= LIVE_SNR) {
            return;
        }
        // late in the ring the strings' slow decay and the beating pull the reading about: hold the number
        self.peak_level = self.peak_level.max(loud);
        if loud < self.peak_level - LIVE_DROP {
            return;
        }
        if self.damper_fell(now, level(&self.segment, sr, self.frequency), emit) {
            return;
        }

        let near = self.frequency;
        let Some((mut reading, mut wobble)) = self.slope(t, ring, from, now, near) else {
            return;
        };
        if wobble > BEATING_WOBBLE || now < self.beating_until {
            if wobble > BEATING_WOBBLE {
                self.beating_until = now + self.samples(BEATING_HOLD);
            }
            let longer = window_start.max(now - self.samples(LONG_WINDOW.max(1.7 * frame)));
            if longer < from
                && let Some(long) = self.slope(t, ring, longer, now, near)
            {
                (reading, wobble) = long;
            }
        }
        let heard = t.reference_cents + cents(reading.frequency, t.reference);
        let sigma = reading.sigma();
        if wobble > MAX_WOBBLE || sigma > MAX_SIGMA {
            self.off_track.0 = 0; // a sound over the note, or a deep beat null: no reading at all
            return;
        }
        let Some(shown) = self.track(now, heard, sigma, wobble) else {
            return;
        };
        self.value = Some(shown);
        self.tracked = Some(shown);
        self.last_live = now;
        self.frequency = reading.frequency;
        self.history.push_back((now, shown));
        if self.history.len() > 40 {
            self.history.pop_front();
        }
        emit(FollowEvent::Live(FollowLive {
            at: now,
            cents: shown,
            window_cents: heard,
            sigma,
            wobble,
            snr,
            frequency: reading.frequency,
            window: (now - from) as f64 / sr,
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

    /// Feeds one window's reading to the tracker and gives the value to show; `None` while a jump waits for a second opinion.
    fn track(&mut self, now: i64, heard: f64, sigma: f64, wobble: f64) -> Option<f64> {
        let sr = self.sample_rate;
        let gap = (now - self.last_live) as f64 / sr;
        let noise = MEASURE_FLOOR.max(sigma).max(WOBBLE_NOISE * wobble).powi(2);
        // a strike reading or a step back set the number: track from it
        if let (Some(value), Some(_)) = (self.value, self.track)
            && self.tracked != Some(value)
        {
            self.track = Some(Track::at(value, noise.max(0.25)));
            self.off_track.0 = 0;
        }
        let (Some(last), true, true) = (self.track, self.value.is_some(), gap <= 1.0) else {
            let start = self.value.filter(|_| gap <= 1.0).unwrap_or(heard);
            self.track = Some(Track::at(start, noise));
            self.off_track.0 = 0;
            return Some(start);
        };
        let dt = gap.min(0.1); // after a gap the track does not coast: a change must be confirmed
        let mut k = Track {
            x: last.x + last.rate * dt,
            rate: last.rate,
            p00: last.p00
                + dt * (last.p01 + last.p10)
                + dt * dt * last.p11
                + TRACK_NOISE * dt * dt * dt / 3.0,
            p01: last.p01 + dt * last.p11 + TRACK_NOISE * dt * dt / 2.0,
            p10: 0.0,
            p11: last.p11 + TRACK_NOISE * dt,
        };
        let off = heard - k.x;
        let spread = k.p00 + noise;
        if off.abs() > OUTLIER * spread.sqrt() && off.abs() > JUMP {
            // taken only when the next windows, back to back, agree on the new pitch: a pin turn holds there, a knock does not
            let (count, at, there) = self.off_track;
            let agrees = count > 0
                && ((now - at) as f64) < 0.08 * sr
                && (heard - there).abs() < (2.0 * sigma).max(0.6);
            self.off_track = (if agrees { count + 1 } else { 1 }, now, heard);
            if self.off_track.0 < CONFIRM {
                k.p10 = k.p01;
                self.track = Some(k);
                self.last_live = now;
                return None;
            }
            k = Track::at(heard, noise);
        } else {
            let (gain, rate_gain) = (k.p00 / spread, k.p01 / spread);
            k.x += gain * off;
            k.rate += rate_gain * off;
            k.p11 -= rate_gain * k.p01;
            k.p01 -= gain * k.p01;
            k.p00 -= gain * k.p00;
        }
        self.off_track.0 = 0;
        k.p10 = k.p01;
        k.rate = k.rate.clamp(-MAX_RATE, MAX_RATE);
        self.track = Some(k);
        Some(k.x)
    }
}

/// A strike's reading; its uncertainty grows with the wobble, since beating unisons read less surely in a short look.
fn strike_reading(
    t: &Followed,
    onset: i64,
    reading: &SlopeReading,
    wobble: f64,
    latency: f64,
) -> FollowStrike {
    FollowStrike {
        onset,
        cents: t.reference_cents + cents(reading.frequency, t.reference),
        sigma: reading.sigma().hypot(wobble),
        frequency: reading.frequency,
        wobble,
        latency,
    }
}
