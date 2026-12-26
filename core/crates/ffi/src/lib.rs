//! The core as Swift and Kotlin see it. Nothing is decided here; it only passes things through.

use opentuner_app as app;
use std::sync::{Mutex, MutexGuard};

uniffi::setup_scaffolding!("opentuner");

#[derive(uniffi::Record)]
pub struct Device {
    pub app: String,
    pub minutes_from_utc: i32,
    pub clock24_hours: bool,
}
#[derive(uniffi::Record)]
pub struct SavedRecord {
    pub key: String,
    pub text: String,
    pub blob: Vec<u8>,
}
#[derive(uniffi::Enum)]
pub enum Mic {
    On,
    Off,
    Refused,
}
#[derive(uniffi::Enum)]
pub enum Effect {
    Save { record: SavedRecord },
    Delete { key: String },
    StartMic,
    StopMic,
    /// Samples as 32-bit floats, little-endian: a list of numbers would be boxed one by one in Kotlin.
    Play { samples: Vec<u8>, rate: f64 },
    StopSound,
    Knock,
    Open { screen: String },
    Close,
    ShowTab { screen: String },
    Share { files: Vec<Export> },
    StayAwake { on: bool },
}
/// A finished file for the person, always JSON.
#[derive(uniffi::Record)]
pub struct Export {
    pub name: String,
    pub data: Vec<u8>,
}
#[derive(uniffi::Record)]
pub struct Picture {
    pub drawing: String,
    /// 32-bit floats, little-endian; see ink.rs.
    pub strokes: Vec<u8>,
    pub words: Vec<String>,
}
#[derive(uniffi::Record)]
pub struct Tick {
    pub state: Option<String>,
    pub pictures: Vec<Picture>,
    pub effects: Vec<Effect>,
}

/// Safe to call from any thread; call it from one background thread, since a strike takes some milliseconds.
#[derive(uniffi::Object)]
pub struct Core(Mutex<app::Core>);

impl Core {
    fn core(&self) -> MutexGuard<'_, app::Core> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[uniffi::export]
impl Core {
    #[uniffi::constructor]
    pub fn new(device: Device) -> Core {
        Core(Mutex::new(app::Core::new(app::Device { app: device.app, minutes_from_utc: device.minutes_from_utc, clock_24_hours: device.clock24_hours })))
    }
    pub fn restore(&self, records: Vec<SavedRecord>) {
        self.core().restore(records.into_iter().map(|r| app::Record { key: r.key, text: r.text, blob: r.blob }).collect());
    }
    /// Samples as 32-bit floats, little-endian.
    pub fn hear(&self, samples: Vec<u8>, rate: f64) {
        let samples: Vec<f32> = samples.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        self.core().hear(&samples, rate);
    }
    pub fn mic(&self, mic: Mic) {
        self.core().mic(match mic {
            Mic::On => app::Mic::On,
            Mic::Off => app::Mic::Off,
            Mic::Refused => app::Mic::Refused,
        });
    }
    pub fn sound_ended(&self) {
        self.core().sound_ended();
    }
    pub fn act(&self, action: String) {
        self.core().act(&action);
    }
    pub fn place(&self, drawing: String, width: f32, height: f32) {
        if let Some(d) = app::Drawing::from_word(&drawing) {
            self.core().place(d, width, height);
        }
    }
    pub fn tick(&self, now: f64) -> Tick {
        let t = self.core().tick(now);
        Tick {
            state: t.state,
            pictures: t.pictures.into_iter().map(|p| Picture { drawing: p.drawing.word().to_owned(), strokes: bytes(&p.strokes), words: p.words }).collect(),
            effects: t.effects.into_iter().map(effect).collect(),
        }
    }
}

fn bytes(numbers: &[f32]) -> Vec<u8> {
    numbers.iter().flat_map(|n| n.to_le_bytes()).collect()
}

fn effect(e: app::Effect) -> Effect {
    match e {
        app::Effect::Save(r) => Effect::Save { record: SavedRecord { key: r.key, text: r.text, blob: r.blob } },
        app::Effect::Delete { key } => Effect::Delete { key },
        app::Effect::StartMic => Effect::StartMic,
        app::Effect::StopMic => Effect::StopMic,
        app::Effect::Play { samples, rate } => Effect::Play { samples: bytes(&samples), rate },
        app::Effect::StopSound => Effect::StopSound,
        app::Effect::Knock => Effect::Knock,
        app::Effect::Open(s) => Effect::Open { screen: s.word().to_owned() },
        app::Effect::Close => Effect::Close,
        app::Effect::ShowTab(s) => Effect::ShowTab { screen: s.word().to_owned() },
        app::Effect::Share(files) => Effect::Share { files: files.into_iter().map(|f| Export { name: f.name, data: f.data }).collect() },
        app::Effect::StayAwake(on) => Effect::StayAwake { on },
    }
}
