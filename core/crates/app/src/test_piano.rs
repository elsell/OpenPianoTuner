//! The test piano: made-up strikes that go the same way as the microphone's.

use crate::curves::key;
use crate::ear::Playing;
use crate::generated::{Choice, Screen, TestState};
use crate::words::{self, number, say};
use crate::{Core, Effect};
use openpianotuner_dsp::{DemoNoise, Key, SynthNote, synthesize, synthesize_noise, typical_inharmonicity, unison_strings};

const SECONDS: f64 = 3.2;

pub struct TestPiano {
    pub key: u8,
    pub strings: usize,
    pub off: f64,
    pub spread: f64,
    random: u32,
}
impl Default for TestPiano {
    fn default() -> Self {
        TestPiano { key: 49, strings: 3, off: 8.0, spread: 3.0, random: 1 }
    }
}
impl TestPiano {
    /// Repeatable numbers from 0 to 1.
    fn chance(&mut self) -> f64 {
        self.random = (u64::from(self.random) * 16807 % 2_147_483_647) as u32;
        f64::from(self.random) / 2_147_483_647.0
    }
}
fn to_half(v: f64) -> f64 {
    (v * 2.0).round() / 2.0
}

impl Core {
    /// A key of the test piano, off by some cents. Its strings are a little less stiff than typical ones, so it is tuned by the
    /// partial that is read, which is what has to land on the target.
    pub(crate) fn made_note(&self, k: Key, strings: Vec<f64>, amplitude: f64) -> SynthNote {
        let read = match k.number() {
            40.. => 1,
            16.. => 2,
            _ => 4,
        };
        let (b, p) = (0.9 * typical_inharmonicity(f64::from(k.number())), f64::from(read));
        SynthNote { frequency: self.curves.partial(k, read) / (p * (1.0 + b * p * p).sqrt()), strings, amplitude }
    }
    /// Plays a sound of our own. The test piano is heard as well as played.
    pub(crate) fn play(&mut self, what: Playing, samples: Vec<f32>, rate: f64) {
        let effect = self.ear.play(what, samples, rate, self.now);
        self.effects.push(effect);
        self.stale = true;
    }
    /// The test piano's key goes where the screen is.
    pub(crate) fn test_follows_screen(&mut self) {
        let check = self.self_check.as_ref().and_then(|c| c.key());
        self.test.key = match self.tab {
            _ if self.recording.is_running() => self.recording.key().unwrap_or(self.test.key),
            _ if check.is_some() => check.unwrap_or(self.test.key),
            Screen::Sweep => self.sweep.key,
            Screen::Tune if self.needs_sweep() => self.sweep.key,
            _ => self.tune.key,
        };
    }
    pub(crate) fn test_strike(&mut self) {
        // on Tune nothing is heard before the sweep
        if self.tab == Screen::Tune && self.needs_sweep() {
            self.show_tab(Screen::Sweep);
        }
        self.stop_clips();
        let t = &self.test;
        // tuned to the targets in use, then put off by the sliders
        let note = self.made_note(key(t.key), unison_strings(t.strings, t.off, t.spread), 0.25);
        let sound = synthesize(&[note], self.ear.rate, SECONDS);
        self.play(Playing::Made, sound, self.ear.rate);
    }
    /// The same key a turn of the pin later.
    pub(crate) fn test_closer(&mut self) {
        let t = &mut self.test;
        let left = 0.35 + 0.1 * t.chance();
        t.off = to_half(t.off * left + 0.4 * (t.chance() - 0.5));
        t.spread = (t.spread * (0.35 + 0.1 * t.chance()) * 10.0).round() / 10.0;
        self.test_strike();
    }
    pub(crate) fn test_next(&mut self) {
        let t = &mut self.test;
        t.key = (t.key + 1).min(88);
        t.off = to_half(24.0 * (t.chance() - 0.5));
        t.spread = (40.0 * t.chance()).round() / 10.0;
        self.test_strike();
    }
    pub(crate) fn test_noise(&mut self, kind: &str) {
        let kind = match kind {
            "hum" => DemoNoise::Hum,
            "whistle" => DemoNoise::Whistle,
            "knock" => DemoNoise::Knock,
            "voice" => DemoNoise::Voice,
            _ => return,
        };
        self.stop_clips();
        let seed = 1 + (1e5 * self.test.chance()) as u32;
        let sound = synthesize_noise(kind, self.ear.rate, seed);
        self.play(Playing::Made, sound, self.ear.rate);
    }
    pub(crate) fn test_stop(&mut self) {
        self.stop_clips();
        if self.ear.stop(self.now) {
            self.effects.push(Effect::StopSound);
            self.judge_the_rest();
        }
    }

    pub(crate) fn view_test(&self, s: &mut TestState) {
        let t = &self.test;
        s.key = t.key.to_string();
        s.key_options = (1..=88).map(|n: u8| Choice { id: n.to_string(), title: self.words.key(n), detail: String::new() }).collect();
        s.strings = t.strings.to_string();
        s.off = t.off;
        s.off_shown = self.word(words::cents_long(t.off));
        s.spread = t.spread;
        s.spread_shown = self.word(say::cents_size(number(t.spread, 1)));
    }
}
