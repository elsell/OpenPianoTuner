//! The whole engine on one stream: onsets, strikes, the followed key and the live needle.

use crate::follow::{FollowEvent, FollowTarget, Follower, MAX_MOVE, ROUGH};
use crate::key::{CentsReference, Key, Tuning, partial_ratio};
use crate::math::{cents, samples};
use crate::onset::{Onset, OnsetDetector, OnsetEvent, SampleRing, Segment, Stage};
use crate::pitch::{Pitch, PitchReader};
use crate::spectrum::Workspace;
use crate::together::{FIND_IN, Together};
use crate::strike::{StrikeAnalysis, StrikeAnalyzer, StrikeModel, StrikeOptions};
use crate::struck::{self, BEFORE, Struck};
use crate::tone::find_peak;

/// Samples between updates of the follower and the needle. Sound is worked through in blocks of this size however it
/// comes in, so the results do not depend on the caller's buffer size.
pub const BLOCK: usize = 1024;

/// Seconds between needle readings, how long they go on after an onset, and samples each looks at.
const NEEDLE_EVERY: f64 = 0.1;
const NEEDLE_FOR: f64 = 3.5;
const NEEDLE_SAMPLES: i64 = 8192;
/// Seconds after an onset where the needle starts reading, and how much it needs.
const NEEDLE_FROM: f64 = 0.1;
const NEEDLE_NEEDS: f64 = 0.15;

/// What the engine needs to know from the app.
#[derive(Clone, Debug, PartialEq)]
pub struct DetectorSettings {
    /// Where every key should be.
    pub tuning: Tuning,
    /// Which learned check decides.
    pub model: StrikeModel,
    /// Only listen for this key.
    pub lock: Option<Key>,
    /// Follow each key once a strike of it was accepted, so the number moves with the pin.
    pub follow: bool,
    /// The sounds coming in are the app's own test piano.
    pub test_piano: bool,
    /// Seconds after the onset of the first look; `None` to only judge whole strikes.
    pub first_look: Option<f64>,
    /// Seconds after the onset that a whole strike runs. 1.7 is enough to sample a piano key by key.
    pub strike_seconds: f64,
}

impl DetectorSettings {
    /// The usual settings with this tuning.
    pub fn new(tuning: Tuning) -> DetectorSettings {
        DetectorSettings {
            tuning,
            model: StrikeModel::default(),
            lock: None,
            follow: true,
            test_piano: false,
            first_look: Some(1.0),
            strike_seconds: 2.6,
        }
    }
}

/// A judged sound.
#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
    /// The sound, for saving, measuring inharmonicity or analysing again.
    pub segment: Segment,
    /// What was made of it.
    pub analysis: StrikeAnalysis,
}

/// One reading of the live needle, before any strike has been judged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeedleFrame {
    /// Absolute sample of the end of the sound looked at.
    pub at: i64,
    /// Pitch heard.
    pub pitch: Pitch,
    /// Level (root mean square, full scale 1).
    pub rms: f64,
    /// The locked or recent key when the pitch belongs to it, else the nearest key.
    pub key: Key,
    /// Offset of that key from its target, unless it is out of range.
    pub cents: Option<f64>,
}

/// Something the engine found.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// One 10 ms frame of the onset function, for the debug view.
    Frame {
        /// Summed narrow-band rise in dB.
        flux: f64,
        /// The bar it had to clear.
        threshold: f64,
    },
    /// A sound started.
    Onset(Onset),
    /// The sound that started at this absolute sample goes on: something is being measured. Clicks and taps never get here.
    Sustained {
        /// Its onset.
        onset: i64,
    },
    /// A sound was judged. A strike comes twice when there is a first look: a refusal at [`Stage::Early`] only means "not
    /// sure yet", and the final look at an accepted strike is read on the same key.
    Strike(Box<Strike>),
    /// The followed key moved.
    Follow(FollowEvent),
    /// The live needle.
    Needle(NeedleFrame),
}

/// The engine. Give it microphone sound with [`Detector::push`] and read the events.
///
/// It keeps no clock and starts no threads. Judging a strike takes some milliseconds inside `push`, so call it from a
/// worker thread, not from the audio callback.
#[derive(Clone, Debug)]
pub struct Detector {
    sample_rate: f64,
    settings: DetectorSettings,
    recent: Option<Key>,
    muted: bool,
    onsets: OnsetDetector,
    analyzer: StrikeAnalyzer,
    follower: Follower,
    needle: Needle,
    /// Segments cut out during the current block.
    segments: Vec<Segment>,
    /// The last onset, and whether it came while muted.
    last_onset: Option<(i64, bool)>,
    /// A strong onset waiting to show that it goes on, with the level before it in dB.
    rising: Option<(i64, f64)>,
    /// Strikes accepted at the first look.
    settled: Vec<(i64, Key)>,
}

impl Detector {
    /// An engine for a stream of this sample rate in Hz.
    pub fn new(sample_rate: f64, settings: DetectorSettings) -> Detector {
        let mut detector = Detector {
            sample_rate,
            recent: None,
            muted: false,
            onsets: OnsetDetector::new(sample_rate),
            analyzer: StrikeAnalyzer::new(),
            follower: Follower::new(sample_rate),
            needle: Needle::default(),
            segments: Vec::new(),
            last_onset: None,
            rising: None,
            settled: Vec::new(),
            settings: settings.clone(),
        };
        detector.set_settings(settings);
        detector
    }

    /// The settings in use.
    pub fn settings(&self) -> &DetectorSettings {
        &self.settings
    }

    /// Changes the settings from the next block on.
    pub fn set_settings(&mut self, settings: DetectorSettings) {
        self.onsets.first_look = settings.first_look;
        self.onsets.strike_seconds = settings.strike_seconds;
        if !settings.follow {
            self.follower.release();
        }
        self.settings = settings;
    }

    /// Tells the engine which key the user is on; it needs less proof. Accepted strikes set it by themselves.
    pub fn set_recent(&mut self, key: Option<Key>) {
        self.recent = key;
    }

    /// While muted (the app is playing a sound itself) the stream is kept up with but nothing is reported.
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// The key being followed.
    pub fn following(&self) -> Option<Key> {
        self.follower.following().map(|f| f.0)
    }

    /// Follows a key without waiting for a strike of it.
    pub fn follow(&mut self, target: FollowTarget) {
        self.follower.follow(target, self.onsets.ring());
    }

    /// Stops following until the next accepted strike.
    pub fn release(&mut self) {
        self.follower.release();
    }

    /// The last six seconds of sound.
    pub fn ring(&self) -> &SampleRing {
        self.onsets.ring()
    }

    /// The analyser, for looking at a segment again with other options.
    pub fn analyzer(&mut self) -> &mut StrikeAnalyzer {
        &mut self.analyzer
    }

    /// Takes in sound (any amount) and adds what it showed to `events`, in order.
    pub fn push(&mut self, mut sound: &[f32], events: &mut Vec<Event>) {
        while !sound.is_empty() {
            let into_block = (self.ring().position() % BLOCK as i64) as usize;
            let (now, later) = sound.split_at(sound.len().min(BLOCK - into_block));
            self.listen(events, |onsets, emit| onsets.push(now, emit));
            if into_block + now.len() == BLOCK {
                self.end_block(events);
            }
            sound = later;
        }
    }

    /// Ends the stream and judges what is still waiting.
    pub fn flush(&mut self, events: &mut Vec<Event>) {
        self.listen(events, |onsets, emit| onsets.flush(emit));
        self.judge_segments(events);
    }

    /// Runs the onset detector and sorts out what it reports.
    fn listen(
        &mut self,
        events: &mut Vec<Event>,
        run: impl FnOnce(&mut OnsetDetector, &mut dyn FnMut(OnsetEvent)),
    ) {
        let mut started = Vec::new();
        let segments = &mut self.segments;
        let muted = self.muted;
        run(&mut self.onsets, &mut |event| match event {
            OnsetEvent::Frame { flux, threshold } => events.push(Event::Frame { flux, threshold }),
            OnsetEvent::Onset(onset) => {
                started.push(onset);
                if !muted {
                    events.push(Event::Onset(onset));
                }
            }
            OnsetEvent::Segment(segment) => segments.push(segment),
        });
        for onset in started {
            self.last_onset = Some((onset.at, muted));
            if muted {
                continue;
            }
            self.follower
                .onset(onset, &mut |e| events.push(Event::Follow(e)));
            if onset.is_strong() {
                self.needle.until = self.ring().position() + samples(NEEDLE_FOR, self.sample_rate);
                (self.needle.onset, self.needle.struck) = (onset.at, false);
                self.rising = Some((onset.at, self.level(onset.at, -0.12, -0.02)));
            }
        }
    }

    /// Level in dB between two moments, in seconds from a sample.
    fn level(&self, at: i64, from: f64, to: f64) -> f64 {
        let sound = self.ring().get(
            at + samples(from, self.sample_rate),
            at + samples(to, self.sample_rate),
        );
        let energy = sound
            .iter()
            .fold(0.0, |e, &v| e + f64::from(v) * f64::from(v));
        10.0 * (energy / sound.len().max(1) as f64 + 1e-20).log10()
    }

    fn end_block(&mut self, events: &mut Vec<Event>) {
        let now = self.ring().position();
        if !self.muted {
            self.follower
                .step(self.onsets.ring(), &mut |e| events.push(Event::Follow(e)));
        }
        if let Some((onset, before)) = self
            .rising
            .filter(|(onset, _)| now >= onset + samples(0.12, self.sample_rate))
        {
            self.rising = None;
            if self.level(onset, 0.04, 0.12) - before >= 4.0 && !self.muted {
                events.push(Event::Sustained { onset });
            }
        }
        self.judge_segments(events);
        if !self.muted && self.following().is_none() {
            let current = self.settings.lock.or(self.recent);
            let locked = self.settings.lock.is_some();
            events.extend(
                self.needle
                    .read(
                        self.onsets.ring(),
                        self.sample_rate,
                        &self.settings.tuning,
                        current,
                        locked,
                    )
                    .map(Event::Needle),
            );
        }
    }

    fn judge_segments(&mut self, events: &mut Vec<Event>) {
        for segment in std::mem::take(&mut self.segments) {
            if self.muted || self.last_onset.is_some_and(|(_, muted)| muted) {
                continue;
            }
            let onset = segment.info.onset;
            let settled = self
                .settled
                .iter()
                .position(|s| s.0 == onset)
                .filter(|_| segment.info.stage == Stage::Final)
                .map(|i| self.settled.swap_remove(i).1);
            let options = StrikeOptions {
                tuning: &self.settings.tuning,
                lock: settled.or(self.settings.lock),
                recent: if settled.is_some() { None } else { self.recent },
                model: self.settings.model,
                test_piano: self.settings.test_piano,
            };
            let analysis = self.analyzer.analyze(&segment, self.sample_rate, &options);
            if let (Some(reading), None) = (&analysis.reading, settled) {
                self.recent = Some(reading.key);
                if segment.info.stage == Stage::Early {
                    self.settled.push((onset, reading.key));
                }
                if self.settings.follow {
                    if self.follower.following() == Some((reading.key, reading.partial)) {
                        self.follower.set_reference(
                            reading.partial_frequency,
                            reading.cents,
                            onset,
                            self.onsets.ring(),
                        );
                    } else {
                        let inharmonicity = self.settings.tuning.inharmonicity[reading.key.index()];
                        self.follower.follow(
                            FollowTarget::from_reading(reading, inharmonicity, onset),
                            self.onsets.ring(),
                        );
                    }
                }
            }
            // a settled value replaces the live needle
            if (analysis.is_accepted() || segment.info.stage == Stage::Final)
                && self.last_onset.is_some_and(|(at, _)| at == onset)
            {
                self.needle.until = 0;
            }
            events.push(Event::Strike(Box::new(Strike { segment, analysis })));
        }
    }
}

/// Reads the pitch ten times a second while a sound has not been judged yet.
#[derive(Clone, Debug, Default)]
struct Needle {
    /// Absolute sample up to which it reads, and of the next reading.
    until: i64,
    next: i64,
    /// The last strong onset, and the string that has been ringing since: its key, onset, and how far it was read.
    onset: i64,
    /// Whether it was heard to be a struck string. Until then there is nothing to show.
    struck: bool,
    string: Option<(Key, i64, i64, Together)>,
    pitch: PitchReader,
    work: Workspace,
    sound: Vec<f32>,
    before: Vec<f32>,
    segment: Vec<f64>,
}

impl Needle {
    fn read(
        &mut self,
        ring: &SampleRing,
        sample_rate: f64,
        tuning: &Tuning,
        current: Option<Key>,
        locked: bool,
    ) -> Option<NeedleFrame> {
        let at = ring.position();
        if at >= self.until || at < self.next {
            return None;
        }
        if !self.struck {
            let (before, look) = (samples(BEFORE + 0.1, sample_rate), samples(NEEDLE_FROM + NEEDLE_NEEDS, sample_rate));
            if at < self.onset + look {
                return None;
            }
            ring.copy_into(self.onset - before, at, &mut self.sound);
            let seen = struck::look(&mut self.work, &self.sound, sample_rate, before as usize);
            self.struck = seen.is_ok_and(|s| s.score() > Struck::SURE);
            if !self.struck {
                self.next = at + samples(NEEDLE_EVERY, sample_rate) / 2;
                return None;
            }
        }
        self.next = at + samples(NEEDLE_EVERY, sample_rate);
        ring.copy_into(at - NEEDLE_SAMPLES, at, &mut self.sound);
        let frame = self
            .pitch
            .live_frame(&self.sound, sample_rate)
            .filter(|f| f.pitch.quality >= 0.8)?;
        let heard = frame.pitch.frequency;
        // which multiple of the current key's target is this?
        let multiple = current.and_then(|key| {
            let target = tuning.target(key);
            [1.0, 2.0, 3.0, 0.5, 1.0 / 3.0]
                .into_iter()
                .find(|m| cents(heard, m * target).abs() < 60.0)
        });
        let (key, fundamental) = match (current, multiple) {
            (Some(key), Some(m)) => (key, heard / m),
            _ if locked => return None, // some other sound
            _ => (Key::nearest(heard, tuning.a4)?, heard),
        };
        let target = tuning.target(key);
        let partial = key.reported_partial() as f64;
        // the same convention as a strike's reading
        let ratio = match tuning.reference {
            CentsReference::NominalFundamental => {
                partial_ratio(partial, tuning.inharmonicity[key.index()].unwrap_or(0.0))
            }
            CentsReference::ReportedPartial => partial,
        };
        self.work
            .windowed_into(&self.sound, 0, self.sound.len(), &mut self.segment);
        let peak = find_peak(
            &self.segment,
            sample_rate,
            ratio * if locked { target } else { fundamental },
            50.0,
        );
        // on the partial a strike will be read on, and counted the way a strike's reading is
        let b = tuning.inharmonicity_or_typical(key);
        let above = |k: usize| partial_ratio(k as f64, b);
        let (own, reported) = (key.read_partial(), key.reported_partial());
        let near = peak.frequency * above(own) / above(reported);
        let offset = self
            .steady(ring, sample_rate, key, own, near, b)
            .map(|f| match tuning.reference {
                CentsReference::NominalFundamental => cents(f / above(own), target),
                CentsReference::ReportedPartial => {
                    cents(f * above(reported) / above(own), reported as f64 * target)
                }
            });
        Some(NeedleFrame {
            at,
            pitch: frame.pitch,
            rms: frame.rms,
            key,
            cents: offset.filter(|c| c.abs() <= 60.0),
        })
    }

    /// Frequency of the key's partial from all its partials together, since the last strong onset.
    fn steady(
        &mut self,
        ring: &SampleRing,
        sample_rate: f64,
        key: Key,
        partial: usize,
        near: f64,
        inharmonicity: f64,
    ) -> Option<f64> {
        let (now, from) = (ring.position(), self.onset + samples(NEEDLE_FROM, sample_rate));
        if now < from + samples(NEEDLE_NEEDS, sample_rate) {
            return None;
        }
        match &mut self.string {
            Some((k, onset, read_to, together)) if *k == key && *onset == self.onset => {
                let (hop, frame) = (together.hop() as i64, together.frame() as i64);
                while *read_to + hop <= now {
                    *read_to += hop;
                    ring.copy_into(*read_to - hop - frame, *read_to, &mut self.sound);
                    together.step(&self.sound);
                }
                if together.is_fed() || together.disturbed_for().is_some_and(|s| s > 0.5) {
                    self.until = 0; // another sound came in over it
                    return None;
                }
                if together.disturbed_for().is_some() {
                    return None;
                }
                together.read()
            }
            _ => {
                ring.copy_into(from, now, &mut self.sound);
                let start = self.sound.len().min((FIND_IN * sample_rate) as usize);
                let found = &self.sound[..start];
                let mut together = Together::find(found, sample_rate, partial, near, inharmonicity);
                self.string = None;
                if together.is_empty() {
                    return None;
                }
                let quiet = self.onset - samples(0.02, sample_rate);
                ring.copy_into(quiet - together.watched_len() as i64, quiet, &mut self.before);
                together.begin(&self.before, &self.sound);
                let read = together.read();
                self.string = Some((key, self.onset, now, together));
                read
            }
        }
        .filter(|read| read.sigma <= ROUGH && cents(read.frequency, near).abs() <= MAX_MOVE)
        .map(|read| read.frequency)
    }
}

/// Runs a whole recording through a new engine.
pub fn analyze_recording(
    sound: &[f32],
    sample_rate: f64,
    settings: DetectorSettings,
) -> Vec<Event> {
    let mut detector = Detector::new(sample_rate, settings);
    let mut events = Vec::new();
    detector.push(sound, &mut events);
    detector.flush(&mut events);
    events
}
