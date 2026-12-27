//! The core as Swift and Kotlin see it. Nothing is decided here; it only passes things through.

use openpianotuner_app as app;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

uniffi::setup_scaffolding!("openpianotuner");

#[derive(uniffi::Record)]
pub struct Device {
    pub app: String,
    pub minutes_from_utc: i32,
    pub clock24_hours: bool,
    /// The languages the person asks the device for, best first, like "pt-BR".
    pub languages: Vec<String>,
    /// Whether there is a camera to take photos with.
    #[uniffi(default = true)]
    pub camera: bool,
    #[uniffi(default = true)]
    pub reminds: bool,
    /// The address of the app itself, where a sign-in page sends the person back to.
    #[uniffi(default = "opentuner://signed-in")]
    pub back: String,
}
/// Records whose key begins with image/ or sound/ are files, only in `blob`: photos (JPEG) and sounds (FLAC). Keep them, show photos
/// straight from there, and leave them all out of `restore`: thousands of them would fill the memory.
#[derive(uniffi::Record)]
pub struct SavedRecord {
    pub key: String,
    pub text: String,
    pub blob: Vec<u8>,
}
/// What a dialog asks. `text` may be empty.
#[derive(uniffi::Record)]
pub struct Question {
    pub title: String,
    pub text: String,
    pub yes: String,
    pub no: String,
    pub destroys: bool,
}
#[derive(uniffi::Enum)]
pub enum Mic {
    On,
    Off,
    Refused,
}
#[derive(uniffi::Record)]
pub struct Request {
    pub id: u64,
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}
#[derive(uniffi::Enum)]
pub enum Effect {
    Save { record: SavedRecord },
    Delete { key: String },
    /// Always answer with `loaded`, also when there is no such record.
    Load { key: String },
    /// Show the camera, or the person's own photos to pick some from. Pass each to `photo`.
    TakePhoto { camera: bool },
    /// Goes into the Keychain or the Keystore and nowhere else, not into a backup either. Give it back in `restore` like a record.
    SaveSecret { key: String, text: String },
    DeleteSecret { key: String },
    /// Always answer with `answered`, also when there is no connection. Follow no redirects and send no cookies.
    Fetch { request: Request },
    /// Show this page in the device's own browser. Pass the address it comes back to, one that starts with `back`, to `came_back`.
    SignIn { page: String, back: String },
    StartMic,
    StopMic,
    /// Samples as 32-bit floats, little-endian: a list of numbers would be boxed one by one in Kotlin.
    Play { samples: Vec<u8>, rate: f64 },
    StopSound,
    Knock,
    Open { screen: String },
    /// Close every open sheet.
    Close,
    /// Close only the screen in front, and show the one it was opened from.
    Back,
    /// Open the device's own app for this, filled in. Never send anything.
    Reach { contact: Contact },
    ShowTab { screen: String },
    /// Ask whether the app may show notifications, and answer with `may_remind`.
    AskToRemind,
    /// Show these at their times, also with the app closed, and forget all earlier ones. A tap on one opens the app with the action
    /// `app.open` of the screen it `opens`.
    Remind { all: Vec<Reminder> },
    /// The cover goes along where the way the person picks has room for words. There may be no file, and only a cover.
    Share { files: Vec<Export>, cover: Cover },
    /// Let the person pick a file, and pass what is in it to `opened`. Do nothing when they pick none.
    PickFile,
    /// Ask this in a dialog over everything, then call `act` with `app.answer`.
    Ask { question: Question },
    StayAwake { on: bool },
}
#[derive(uniffi::Record)]
pub struct Reminder {
    /// Milliseconds since 1970.
    pub at: f64,
    pub title: String,
    pub text: String,
    pub opens: String,
}
/// Words that go with files. Any of them may be empty.
#[derive(uniffi::Record)]
pub struct Cover {
    /// An email address.
    pub to: String,
    pub subject: String,
    pub text: String,
}
/// A way to reach a client.
#[derive(uniffi::Enum)]
pub enum Contact {
    Call { to: String },
    Text { to: String, text: String },
    Email { to: String, subject: String, text: String },
    /// An address as it was typed.
    Map { to: String },
    /// A page on the web, or the app on this device that takes its address.
    Web { to: String },
}
/// A finished file for the person: JSON, PDF or CSV, as the end of its name says.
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
    /// At the start and when the language changes. It belongs before `state`.
    pub words: Option<String>,
    /// Newer screens in place of the app's own ones with the same id, or `[]` when its own count again. They belong before `state` too.
    pub screens: Option<String>,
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
        let mut seed = [0; 32];
        getrandom::fill(&mut seed).expect("every phone has a source of chance");
        Core(Mutex::new(app::Core::new(app::Device {
            app: device.app,
            minutes_from_utc: device.minutes_from_utc,
            clock_24_hours: device.clock24_hours,
            languages: device.languages,
            camera: device.camera,
            reminds: device.reminds,
            back: device.back,
            seed,
        })))
    }
    pub fn restore(&self, records: Vec<SavedRecord>) {
        self.core().restore(records.into_iter().map(|r| app::Record { key: r.key, text: r.text, blob: r.blob }).collect());
    }
    /// The person changed the device's languages while the app was running.
    pub fn languages(&self, languages: Vec<String>) {
        self.core().languages(languages);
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
    /// What came back for a `Fetch`. No status means that no answer came.
    pub fn answered(&self, id: u64, status: Option<u16>, body: Vec<u8>) {
        self.core().answered(id, status, &body);
    }
    /// The address the sign-in page came back to, or an empty one when the person closed the page.
    pub fn came_back(&self, address: String) {
        self.core().came_back(&address);
    }
    pub fn may_remind(&self, yes: bool) {
        self.core().may_remind(yes);
    }
    /// The blob of a record asked for with `Load`.
    pub fn loaded(&self, key: String, blob: Option<Vec<u8>>) {
        self.core().loaded(&key, blob);
    }
    /// A photo the person took or picked: a JPEG of at most 600,000 bytes, no side longer than 1600 points, turned the right way up and
    /// without the place it was taken at.
    pub fn photo(&self, jpeg: Vec<u8>) {
        self.core().photo(jpeg);
    }
    /// Whether the way to the internet costs by the amount, like mobile data. At the start and when it changes; never, if that can't be told.
    pub fn metered(&self, metered: bool) {
        self.core().metered(metered);
    }
    /// The camera isn't allowed, or what was picked can't be opened. Say nothing when the person changed their mind.
    pub fn no_photo(&self, camera_refused: bool) {
        self.core().no_photo(camera_refused);
    }
    /// The app can't show the screens it was told.
    pub fn refuse_screens(&self) {
        self.core().refuse_screens();
    }
    /// What is in the file the person picked after a `PickFile`.
    pub fn opened(&self, data: Vec<u8>) {
        self.core().opened(&data);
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
            words: t.words,
            screens: t.screens,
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
        app::Effect::AskToRemind => Effect::AskToRemind,
        app::Effect::Remind(all) => Effect::Remind { all: all.into_iter().map(|r| Reminder { at: r.at, title: r.title, text: r.text, opens: r.opens.word().to_owned() }).collect() },
        app::Effect::Load { key } => Effect::Load { key },
        app::Effect::TakePhoto { camera } => Effect::TakePhoto { camera },
        app::Effect::SaveSecret { key, text } => Effect::SaveSecret { key, text },
        app::Effect::DeleteSecret { key } => Effect::DeleteSecret { key },
        app::Effect::Fetch(r) => Effect::Fetch { request: Request { id: r.id, method: r.method, url: r.url, headers: r.headers.into_iter().collect(), body: r.body } },
        app::Effect::SignIn { page, back } => Effect::SignIn { page, back },
        app::Effect::StartMic => Effect::StartMic,
        app::Effect::StopMic => Effect::StopMic,
        app::Effect::Play { samples, rate } => Effect::Play { samples: bytes(&samples), rate },
        app::Effect::StopSound => Effect::StopSound,
        app::Effect::Knock => Effect::Knock,
        app::Effect::Open(s) => Effect::Open { screen: s.word().to_owned() },
        app::Effect::Close => Effect::Close,
        app::Effect::Back => Effect::Back,
        app::Effect::Reach(c) => Effect::Reach {
            contact: match c {
                app::Contact::Call { to } => Contact::Call { to },
                app::Contact::Text { to, text } => Contact::Text { to, text },
                app::Contact::Email { to, subject, text } => Contact::Email { to, subject, text },
                app::Contact::Map { to } => Contact::Map { to },
                app::Contact::Web { to } => Contact::Web { to },
            },
        },
        app::Effect::ShowTab(s) => Effect::ShowTab { screen: s.word().to_owned() },
        app::Effect::Share { files, cover: c } => Effect::Share { files: files.into_iter().map(|f| Export { name: f.name, data: f.data }).collect(), cover: Cover { to: c.to, subject: c.subject, text: c.text } },
        app::Effect::PickFile => Effect::PickFile,
        app::Effect::Ask(q) => Effect::Ask { question: Question { title: q.title, text: q.text, yes: q.yes, no: q.no, destroys: q.destroys } },
        app::Effect::StayAwake(on) => Effect::StayAwake { on },
    }
}
