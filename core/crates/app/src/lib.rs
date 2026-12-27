//! Open Piano Tuner without a screen. One `Core` hears the sound, keeps the pianos, works out every reading, words it, and draws the
//! live pictures. The web, iOS and Android apps only show what it says and pass on what was touched, so they can't disagree.
//!
//! The app calls `hear` with sound, `act` with what was touched, and `tick` about 60 times a second. It never waits for a
//! network and never reads a clock: time comes in with `tick`, and what a server said with `answered`. Run it off the main thread; a
//! strike takes some milliseconds.

pub mod generated;
pub mod ink;
pub mod json;

mod addresses;
mod app;
mod asks;
mod business;
mod charts;
mod check;
mod client;
mod curves;
mod ear;
mod export;
mod files;
mod flac;
mod graphs;
mod last_tuning;
mod methods;
mod names;
mod news;
mod octaves;
mod packs;
mod pianos;
mod recording;
mod self_check;
mod session;
mod sign_in;
mod sounds;
mod store;
mod strings;
mod sweep;
mod sync;
mod test_piano;
mod timing;
mod tune;
mod which;
mod words;
pub mod years;

pub use app::Core;
pub use asks::Question;
pub use generated::{Drawing, Screen};
pub use ink::Picture;

/// What the core needs to know about where it runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    /// Shown in What's new and written into exports, like "Open Piano Tuner 0.1.0".
    pub app: String,
    /// Minutes the local clock is ahead of UTC.
    pub minutes_from_utc: i32,
    pub clock_24_hours: bool,
    /// The languages the person asks the device for, best first, like "pt-BR".
    pub languages: Vec<String>,
    /// Whether it can take a photo.
    pub camera: bool,
    /// Whether it can remind the person of something while the app is closed.
    pub reminds: bool,
    /// The app's own address, where a sign-in page sends the person back to.
    pub back: String,
    /// 32 bytes from the device's own source of chance, new at each start. Whatever nobody may guess is made from them.
    pub seed: [u8; 32],
}

/// One saved thing. The app stores it under its key and gives every record back at the next start, but for those whose key begins with
/// image/ or sound/. They are files, only in `blob`: photos (JPEG), which the app shows straight from where it keeps them, and sounds (FLAC).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub key: String,
    /// JSON.
    pub text: String,
    /// Sound or a photo, when the record has any.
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

/// One question for a server.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: u64,
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// Something only the app can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    Save(Record),
    Delete { key: String },
    /// Give the blob of this file, image/ or sound/, back once, with `loaded`, also when there is none.
    Load { key: String },
    /// Let the person take a photo, or pick some of those they have. Hand each one over with `photo`: a JPEG of at most
    /// `Core::LARGEST_PHOTO` bytes, no side longer than 1600 points, turned the right way up and without the place it was taken at.
    TakePhoto { camera: bool },
    /// Like a record, but for this device alone: kept where the device keeps passwords, and never written anywhere else. It comes back
    /// with the records at the next start, under the same key.
    SaveSecret { key: String, text: String },
    DeleteSecret { key: String },
    /// Ask a server this, then call `answered` with the same id, also when no answer came. Follow no redirects, and send no cookies.
    Fetch(Request),
    /// Show this page for signing in, in the device's own browser. When it goes to an address that starts with `back`, close it and call
    /// `came_back` with that address, or with an empty one when the person closed it.
    SignIn { page: String, back: String },
    StartMic,
    StopMic,
    /// Play this sound, then call `sound_ended`.
    Play { samples: Vec<f32>, rate: f64 },
    StopSound,
    /// A small knock under the finger: a key has settled in tune.
    Knock,
    Open(Screen),
    /// Close every open sheet.
    Close,
    /// Close only the screen in front, and show the one it was opened from.
    Back,
    /// Open the device's own app for this. The person decides there whether anything is sent.
    Reach(Contact),
    ShowTab(Screen),
    /// Ask the person whether this app may show them reminders, if the device wants that, and call `may_remind` with the answer.
    AskToRemind,
    /// Show these reminders at their times, also when the app is closed, and forget all earlier ones. A tap on one opens the app and
    /// calls `act` with `app.open` of the screen it `opens`.
    Remind(Vec<Reminder>),
    /// Hand finished files to the person, all of them at once, for the device's own ways to send or keep them. The cover goes along where
    /// the way they pick has room for words. There may be no file, and only a cover.
    Share { files: Vec<File>, cover: Cover },
    /// Let the person pick a file, then call `opened` with what is in it. Nothing when they pick none.
    PickFile,
    /// Ask this in the platform's own dialog, over everything, then call `act` with `app.answer`. Any way out of it but the button
    /// that does it is a no.
    Ask(Question),
    /// Keep the screen on, or let it sleep again.
    StayAwake(bool),
}

/// A way to reach a client, for the phone, messages, mail or map app of the device.
#[derive(Clone, Debug, PartialEq)]
pub enum Contact {
    Call { to: String },
    Text { to: String, text: String },
    Email { to: String, subject: String, text: String },
    /// An address as it was typed.
    Map { to: String },
    /// A page on the web, or the app on this device that takes its address.
    Web { to: String },
}
/// Words that go with files. Any of them may be empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cover {
    /// An email address.
    pub to: String,
    pub subject: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reminder {
    /// Milliseconds since 1970.
    pub at: f64,
    pub title: String,
    pub text: String,
    /// What a tap on it shows.
    pub opens: Screen,
}

/// A finished file for the person: JSON, PDF or CSV, as the end of its name says.
#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    pub data: Vec<u8>,
}

/// What changed since the last tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tick {
    /// At the start and when the language changes: `{ language, rules, rightToLeft, texts }`, with every text that screens and the app itself
    /// show as it is, by name. It belongs before `state`.
    pub words: Option<String>,
    /// Newer screens to show in place of the ones the app came with, as a JSON list in the form of its own; an empty one when its own
    /// count again. An app that can't show them says so with `refuse_screens`. They belong before `state` too.
    pub screens: Option<String>,
    /// The live state that changed, as a JSON object.
    pub state: Option<String>,
    pub pictures: Vec<Picture>,
    pub effects: Vec<Effect>,
}
