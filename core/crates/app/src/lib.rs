//! OpenTuner without a screen. One `Core` hears the sound, keeps the pianos, works out every reading, words it, and draws the
//! live pictures. The web, iOS and Android apps only show what it says and pass on what was touched, so they can't disagree.
//!
//! The app calls `hear` with sound, `act` with what was touched, and `tick` about 60 times a second. It never waits for a
//! network and never reads a clock: time comes in with `tick`. Run it off the main thread; a strike takes some milliseconds.

pub mod generated;
pub mod ink;
pub mod json;

mod app;
mod charts;
mod check;
mod client;
mod curves;
mod ear;
mod export;
mod graphs;
mod last_tuning;
mod methods;
mod news;
mod octaves;
mod pianos;
mod recording;
mod self_check;
mod session;
mod store;
mod sweep;
mod test_piano;
mod timing;
mod tune;
mod which;
mod wording;

pub use app::Core;
pub use generated::{Drawing, Screen};
pub use ink::Picture;

/// What the core needs to know about where it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    /// Shown in What's new and written into exports, like "OpenTuner 0.1.0".
    pub app: String,
    /// Minutes the local clock is ahead of UTC.
    pub minutes_from_utc: i32,
    pub clock_24_hours: bool,
}

/// One saved thing. The app stores it under its key and gives every record back at the next start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub key: String,
    /// JSON.
    pub text: String,
    /// Sound, when the record has any.
    pub blob: Vec<u8>,
}

/// What became of asking for the microphone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mic {
    On,
    Off,
    /// The person said no, or the device has none.
    Refused,
}

/// Something only the app can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Save(Record),
    Delete { key: String },
    StartMic,
    StopMic,
    /// Play this sound, then call `sound_ended`.
    Play { samples: Vec<f32>, rate: f64 },
    StopSound,
    /// A small knock under the finger: a key has settled in tune.
    Knock,
    Open(Screen),
    Close,
    ShowTab(Screen),
    /// Hand a finished file to the person.
    Share { name: String, kind: String, data: Vec<u8> },
    /// Keep the screen on, or let it sleep again.
    StayAwake(bool),
}

/// What changed since the last tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tick {
    /// The live state that changed, as a JSON object.
    pub state: Option<String>,
    pub pictures: Vec<Picture>,
    pub effects: Vec<Effect>,
}
