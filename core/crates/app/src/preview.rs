//! A stand-in core that shows the design samples, so the apps could be built before the real one was ready.

use crate::generated::{Action, Drawing, Ink, TypeRole};
use crate::ink::{Pen, Place};
use crate::json::Args;
use crate::{Device, Effect, Mic, Record, Tick};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub struct Core {
    pending: serde_json::Map<String, Value>,
    places: BTreeMap<&'static str, (Drawing, f32, f32)>,
    effects: Vec<Effect>,
}

impl Core {
    pub fn new(_device: Device) -> Core {
        let pending = serde_json::from_str(include_str!("../../../../apps/web/src/generated/sample.json")).expect("samples");
        Core { pending, places: BTreeMap::new(), effects: Vec::new() }
    }
    /// Everything saved before, once, right after `new`.
    pub fn restore(&mut self, _records: Vec<Record>) {}
    /// Sound from the microphone, any number of samples at a time.
    pub fn hear(&mut self, _samples: &[f32], _rate: f64) {}
    pub fn mic(&mut self, _mic: Mic) {}
    pub fn sound_ended(&mut self) {}
    /// The room a drawing has on screen, in points. No room means it isn't showing.
    pub fn place(&mut self, drawing: Drawing, width: f32, height: f32) {
        if width < 1.0 || height < 1.0 {
            self.places.remove(drawing.word());
        } else {
            self.places.insert(drawing.word(), (drawing, width, height));
        }
    }
    /// What a control asked for, as JSON.
    pub fn act(&mut self, action: &str) {
        let Some(args) = Args::parse(action) else { return };
        let value = |k: &str| args.text(k).map(Value::from);
        match Action::read(&args) {
            Some(Action::AppOpen { screen }) => self.effects.push(Effect::Open(screen)),
            Some(Action::AppClose) => self.effects.push(Effect::Close),
            Some(Action::TuneBanner) => self.effects.push(Effect::ShowTab(crate::Screen::Sweep)),
            Some(Action::TuneSetWave { value: v }) => {
                self.pending.insert("tune.isTrace".into(), json!(v == "trace"));
                self.pending.insert("tune.isBeats".into(), json!(v == "beat"));
                self.pending.insert("tune.wave".into(), json!(v));
            }
            Some(Action::TuneSetPanel { value: v }) => {
                for (k, id) in [("tune.showCurve", "curve"), ("tune.showKey", "key"), ("tune.showTime", "time")] {
                    self.pending.insert(k.into(), json!(v == id));
                }
                self.pending.insert("tune.panel".into(), json!(v));
            }
            Some(Action::SettingsSetTheme { value: v }) => drop(self.pending.insert("settings.theme".into(), json!(v))),
            Some(Action::SweepSetPass { .. }) => drop(value("value").map(|v| self.pending.insert("sweep.pass".into(), v))),
            Some(Action::ClientSetView { .. }) => drop(value("value").map(|v| self.pending.insert("client.view".into(), v))),
            _ => {}
        }
    }
    /// `now` is milliseconds since 1970.
    pub fn tick(&mut self, now: f64) -> Tick {
        let state = (!self.pending.is_empty()).then(|| Value::Object(std::mem::take(&mut self.pending)).to_string());
        let pictures = self.places.values().map(|&(d, w, h)| sample(d, w, h, now)).collect();
        Tick { state, pictures, effects: std::mem::take(&mut self.effects) }
    }
}

fn sample(d: Drawing, w: f32, h: f32, now: f64) -> crate::Picture {
    let mut pen = Pen::new(w, h);
    match d {
        Drawing::Keyboard | Drawing::SweepKeyboard | Drawing::ClientKeyboard | Drawing::SelfCheckKeyboard => {
            let step = w / 52.0;
            for i in 0..52 {
                let ink = [Ink::Good, Ink::Near, Ink::Off, Ink::SurfaceSunken][(i * 7) % 4];
                pen.alpha(0.6).fill(ink, i as f32 * step + 0.5, 0.0, step - 1.0, h, 1.5);
            }
        }
        Drawing::Spectrogram => pen.heat(40, 24, (0..960).map(|i| (i % 37) as f32 / 37.0)),
        _ => {
            for i in 0..5 {
                let y = h * (i as f32 + 0.5) / 5.0;
                pen.line(Ink::Line, 1.0, &[(28.0, y), (w, y)]);
                pen.words(Ink::TextMuted, TypeRole::Chart, 24.0, y, Place::End, Place::Middle, format!("{}", 2 - i));
            }
            let t = (now / 700.0) % 1e4;
            let points: Vec<_> = (0..=60).map(|i| (28.0 + (w - 28.0) * i as f32 / 60.0, h * (0.5 + 0.3 * (i as f64 / 6.0 + t).sin() as f32))).collect();
            pen.line(Ink::Accent, 2.0, &points);
            pen.dot(Ink::Good, points[60].0 - 4.0, points[60].1, 4.0);
        }
    }
    pen.finish(d)
}
