//! The sound: from the microphone or from the test piano, both the same way, and what the engine hears in it.

use crate::Effect;
use openpianotuner_dsp::{BLOCK, BeatWave, Detector, DetectorSettings, Event, StrikeModel, Tuning};
use std::collections::VecDeque;

/// Milliseconds after a sound of our own during which the microphone still hears it.
const ECHO: f64 = 300.0;
/// Onset frames kept for the signal graph: ten milliseconds each.
pub const FRAMES: usize = 400;
/// Used until the first sound says otherwise.
const USUAL_RATE: f64 = 48_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playing {
    /// The test piano: heard through the same path as the microphone.
    Made,
    /// A saved strike: only for the person to hear.
    Clip,
}

struct Sound {
    what: Playing,
    samples: Vec<f32>,
    rate: f64,
    began: f64,
    fed: usize,
    /// Set once it is over, so that the last echo passes before the microphone counts again.
    over: Option<f64>,
}

/// How the engine should listen now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listening {
    pub lock: Option<u8>,
    pub follow: bool,
    /// Judge a strike after a second, before it has rung out.
    pub first_look: bool,
    /// Stop after 1.7 s, which is all a sweep needs.
    pub short: bool,
    pub model: StrikeModel,
}

pub struct Ear {
    pub mic_on: bool,
    pub detector: Detector,
    pub rate: f64,
    pub wave: BeatWave,
    sound: Option<Sound>,
    listening: Listening,
    /// Rises of the sound and the bar they had to clear, newest last.
    pub frames: VecDeque<(f32, f32)>,
    /// Frames counted since the start, and those where a sound began.
    pub frame: u64,
    pub onsets: VecDeque<u64>,
    /// Loudest sample lately, falling back slowly, and the level of the last block.
    pub peak: f32,
    pub level: f32,
    pub heard: u64,
    block: Vec<f32>,
}

impl Default for Ear {
    fn default() -> Self {
        let listening = Listening { lock: None, follow: true, first_look: true, short: false, model: StrikeModel::Trees };
        Ear {
            mic_on: false,
            detector: Detector::new(USUAL_RATE, DetectorSettings::new(Tuning::equal(440.0))),
            rate: USUAL_RATE,
            wave: BeatWave::new(USUAL_RATE, 440.0),
            sound: None,
            listening,
            frames: VecDeque::with_capacity(FRAMES + 1),
            frame: 0,
            onsets: VecDeque::new(),
            peak: 0.0,
            level: 0.0,
            heard: 0,
            block: Vec::with_capacity(BLOCK),
        }
    }
}

impl Ear {
    /// Starts again when the sound comes at another rate than before.
    fn tune_in(&mut self, rate: f64) {
        if (rate - self.rate).abs() < 0.5 || rate.is_nan() || rate <= 7000.0 {
            return;
        }
        let settings = self.detector.settings().clone();
        self.rate = rate;
        self.detector = Detector::new(rate, settings);
        self.wave = BeatWave::new(rate, self.wave.frequency());
        self.frames.clear();
        self.onsets.clear();
    }
    /// Tells the engine what to listen for, when that changed.
    pub fn listen_for(&mut self, listening: Listening, tuning: &Tuning, moved: bool) {
        let made = self.playing() == Some(Playing::Made);
        if self.listening == listening && !moved && self.detector.settings().test_piano == made {
            return;
        }
        self.listening = listening;
        self.detector.set_settings(DetectorSettings {
            tuning: tuning.clone(),
            model: listening.model,
            lock: listening.lock.map(crate::curves::key),
            follow: listening.follow,
            test_piano: made,
            first_look: listening.first_look.then_some(1.0),
            strike_seconds: if listening.short { 1.7 } else { 2.6 },
        });
    }

    /// Whether sound is coming in at all.
    pub fn is_open(&self) -> bool {
        self.mic_on || self.playing() == Some(Playing::Made)
    }
    pub fn playing(&self) -> Option<Playing> {
        self.sound.as_ref().filter(|s| s.over.is_none()).map(|s| s.what)
    }
    /// Plays a sound of our own instead of whatever was playing.
    pub fn play(&mut self, what: Playing, samples: Vec<f32>, rate: f64, now: f64) -> Effect {
        if what == Playing::Made {
            self.tune_in(rate);
        }
        self.detector.set_muted(what == Playing::Clip);
        self.sound = Some(Sound { what, samples: if what == Playing::Made { samples.clone() } else { Vec::new() }, rate, began: now, fed: 0, over: None });
        if let (Playing::Clip, Some(s)) = (what, &mut self.sound) {
            s.fed = samples.len(); // its length, in case the app never says that it ended
        }
        Effect::Play { samples, rate }
    }
    /// Stops our own sound. True when there was one.
    pub fn stop(&mut self, now: f64) -> bool {
        match &mut self.sound {
            Some(s) if s.over.is_none() => {
                s.over = Some(now);
                true
            }
            _ => false,
        }
    }
    /// The app finished playing. Test sounds end by the clock, since they are heard by the clock.
    pub fn ended(&mut self, now: f64) -> bool {
        self.playing() == Some(Playing::Clip) && self.stop(now)
    }
    /// The part of the test piano's sound due by now, and whether a sound of ours just ended by itself.
    pub fn due(&mut self, now: f64) -> (Vec<f32>, Option<Playing>) {
        let Some(s) = &mut self.sound else { return (Vec::new(), None) };
        if let Some(over) = s.over {
            if now - over > ECHO {
                self.sound = None;
                self.detector.set_muted(false);
            }
            return (Vec::new(), None);
        }
        let at = ((now - s.began) / 1000.0 * s.rate).max(0.0) as usize;
        if s.what == Playing::Clip {
            let late = at > s.fed + s.rate as usize;
            return (Vec::new(), (late && self.stop(now)).then_some(Playing::Clip));
        }
        let to = at.min(s.samples.len());
        let part = s.samples[s.fed..to].to_vec();
        s.fed = to;
        let over = to == s.samples.len();
        if over {
            s.over = Some(now);
        }
        (part, over.then_some(Playing::Made))
    }
    /// The microphone counts only while no sound of our own is in the room.
    pub fn mic_counts(&self) -> bool {
        self.sound.as_ref().is_none_or(|s| s.what == Playing::Clip)
    }

    /// Takes in sound from the microphone or the test piano.
    pub fn hear(&mut self, samples: &[f32], rate: f64, events: &mut Vec<Event>) {
        self.tune_in(rate);
        self.heard += samples.len() as u64;
        let (mut peak, mut energy) = (0f32, 0f32);
        for &v in samples {
            peak = peak.max(v.abs());
            energy += v * v;
        }
        // the peak falls by half in about half a second
        self.peak = peak.max(self.peak * (-1.4 * samples.len() as f32 / rate as f32).exp());
        self.level = (energy / samples.len().max(1) as f32).sqrt();
        self.wave.push(samples);
        let first = events.len();
        self.detector.push(samples, events);
        for e in &events[first..] {
            match e {
                Event::Frame { flux, threshold } => {
                    self.frame += 1;
                    self.frames.push_back((*flux as f32, *threshold as f32));
                    if self.frames.len() > FRAMES {
                        self.frames.pop_front();
                    }
                }
                Event::Onset(_) => {
                    self.onsets.push_back(self.frame);
                    if self.onsets.len() > 30 {
                        self.onsets.pop_front();
                    }
                }
                _ => {}
            }
        }
        events.retain(|e| !matches!(e, Event::Frame { .. }));
    }
    /// Judges what is still waiting, when no more sound will come.
    pub fn flush(&mut self, events: &mut Vec<Event>) {
        self.detector.flush(events);
        self.peak = 0.0;
        self.level = 0.0;
        events.retain(|e| !matches!(e, Event::Frame { .. }));
    }
    /// The last sound heard, newest last.
    pub fn latest(&mut self, samples: usize) -> &[f32] {
        let ring = self.detector.ring();
        let at = ring.position();
        ring.copy_into(at - samples as i64, at, &mut self.block);
        &self.block
    }
    /// Level of the last quarter second in dB, full scale 0.
    pub fn sounding(&mut self) -> f64 {
        let n = (self.rate / 4.0) as usize;
        let energy: f64 = self.latest(n).iter().map(|&v| f64::from(v) * f64::from(v)).sum();
        10.0 * (energy / n as f64 + 1e-20).log10()
    }
}
