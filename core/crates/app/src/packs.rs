//! Newer screens and words than the app came with, without a new version of it (docs/screens.md).
//!
//! A pack is one file with every screen that isn't live and every text. It is fetched in the background and kept here, so a screen
//! never waits for a connection. It counts only when it is signed with our key and made for exactly what this app knows, and takes
//! over only between jobs. When anything goes wrong with it, the screens the app came with are back.

use crate::generated::{Action, FITS, HASH, NAMES, Screen};
use crate::store::{Store, read_record};
use crate::words::{Library, Say, say};
use crate::{Core, Effect, Record, Request};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// Whose packs count, as hex, and where they are. The Deliver workflow sets the key; a build made anywhere else asks for none.
const KEY: &str = match option_env!("OPENPIANOTUNER_SCREENS_KEY") {
    Some(key) => key,
    None => "",
};
const PLACE: &str = match option_env!("OPENPIANOTUNER_SCREENS_AT") {
    Some(place) => place,
    None => "https://raw.githubusercontent.com/elsell/openpianotuner/screens",
};
/// Marks a request as ours. Those of sync count from 1.
pub const ID: u64 = 0;

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;
/// How often to look for a newer pack, and how soon again when no answer came.
const LOOK: f64 = 6.0 * HOUR;
const LOOK_AGAIN: f64 = 10.0 * MINUTE;
/// No strike for this long: nobody is in the middle of a tuning, also when the app was closed on the way.
const JOB_OVER: f64 = HOUR;
/// Nothing touched for this long.
const LEFT_ALONE: f64 = 30.0 * MINUTE;
/// Shown for this long without the app closing.
const PROVEN: f64 = 5.0 * SECOND;
const TOO_LONG: usize = 4_000_000;

/// What is remembered of packs between starts.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// The newest pack ever taken. No older one is, and this one isn't fetched twice, however it went.
    newest: u64,
    /// One of its screens was open for a while and all went well.
    good: bool,
    /// It is being shown for the first time. When that is still so at a start, the app closed on it.
    trying: bool,
    closed: u32,
}
#[derive(Serialize, Deserialize)]
struct File {
    file: String,
}
#[derive(Deserialize)]
struct Pack {
    fits: String,
    /// The version of the newest app these screens belong to.
    from: String,
    number: u64,
    hash: String,
    /// In the form of the app's own, see news.rs.
    news: String,
    #[serde(flatten)]
    library: Library,
    screens: Vec<Value>,
}
struct InUse {
    number: u64,
    hash: String,
    news: String,
}

#[derive(Default)]
pub struct Packs {
    kept: Kept,
    /// The file in use, and the one that waits until nobody is at work.
    file: Option<String>,
    next: Option<String>,
    in_use: Option<InUse>,
    /// Comes into use with the next tick, once it is written down that it is being tried.
    coming: Option<Pack>,
    since: f64,
    opened: bool,
    /// When something was last touched, and whether a sheet is open.
    touched: Option<f64>,
    sheet: bool,
    /// The pack that was asked for, or 0 for which is the newest.
    asked: u64,
    look_at: f64,
    /// For the app, with the next tick.
    tell: Option<String>,
}

impl Packs {
    pub fn restore(&mut self, r: &Record) {
        match r.key.as_str() {
            "screens" => self.kept = read_record(&r.text).unwrap_or_default(),
            "screens/file" => self.file = read_record::<File>(&r.text).map(|f| f.file),
            "screens/next" => self.next = read_record::<File>(&r.text).map(|f| f.file),
            _ => {}
        }
    }
    pub fn tell(&mut self) -> Option<String> {
        self.tell.take()
    }
    /// Another tab came, and no sheet is over it.
    pub fn closed(&mut self) {
        self.sheet = false;
    }
    pub fn news(&self) -> &str {
        self.in_use.as_ref().map_or("", |p| &p.news)
    }
    pub fn words(&self) -> Say {
        self.in_use.as_ref().map_or_else(say::settings_screens_own, |p| say::settings_screens_newer(p.number as f64 * SECOND))
    }
    fn save(&self, store: &mut Store) {
        store.save_record("screens".into(), &self.kept, Vec::new());
    }
    /// Puts a file in use, or none.
    fn hold(&mut self, file: Option<String>, store: &mut Store) {
        self.kept = Kept { newest: self.kept.newest, ..Kept::default() };
        self.file = file;
        match &self.file {
            Some(file) => store.save_record("screens/file".into(), &File { file: file.clone() }, Vec::new()),
            None => store.delete_record("screens/file".into()),
        }
    }
    /// From now on the app may turn out not to stand this pack.
    fn try_out(&mut self, now: f64, store: &mut Store) {
        (self.kept.trying, self.since) = (true, now);
        self.save(store);
    }
}

fn bytes<const N: usize>(hex: &str) -> Option<[u8; N]> {
    let mut out = [0; N];
    if hex.len() != 2 * N || !hex.is_ascii() {
        return None;
    }
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}
/// The numbers in "Open Piano Tuner 0.7.0".
fn version(text: &str) -> Option<Vec<u32>> {
    text.rsplit(' ').next()?.split('.').map(|n| n.parse().ok()).collect()
}
/// Whether a screen only names what there is. The apps read screens strictly too, but a browser would just leave a gap.
fn is_known(part: &Value) -> bool {
    match part {
        Value::Array(all) => all.iter().all(is_known),
        Value::Object(o) => NAMES.iter().all(|(field, names)| o.get(*field).is_none_or(|n| n.as_str().is_some_and(|n| names.contains(&n)))) && o.values().all(is_known),
        _ => true,
    }
}
/// Reads a file, a signature over a line of JSON, if all of it is as it should be and this app can use it.
fn read(file: &str, app: &str) -> Option<Pack> {
    let (signature, body) = file.split_once('\n')?;
    let key = VerifyingKey::from_bytes(&bytes(KEY)?).ok()?;
    key.verify_strict(body.as_bytes(), &Signature::from_bytes(&bytes(signature)?)).ok()?;
    let pack: Pack = serde_json::from_str(body).ok()?;
    let ours = |s: &Value| s["id"].as_str().and_then(Screen::from_word).is_some_and(|s| !s.is_live());
    // what this version came with is newer than a pack made for the version before
    let is_newer = version(&pack.from)? >= version(app)?;
    (pack.fits == FITS && is_newer && pack.screens.iter().all(|s| ours(s) && is_known(s)) && pack.library.is_whole()).then_some(pack)
}

impl Core {
    /// Before anything is shown.
    pub(crate) fn packs_begin(&mut self) {
        if self.packs.next.is_some() && self.is_between_jobs() && self.take_next() {
            return;
        }
        let Some(file) = self.packs.file.as_deref() else { return };
        self.packs.kept.closed += u32::from(self.packs.kept.trying);
        match read(file, &self.device.app).filter(|_| self.packs.kept.closed < 2) {
            Some(pack) if self.packs.kept.good => self.use_pack(pack),
            Some(pack) => {
                self.packs.try_out(self.now, &mut self.store);
                self.packs.coming = Some(pack);
            }
            None => {
                self.packs.hold(None, &mut self.store);
                self.packs.save(&mut self.store);
            }
        }
    }
    fn use_pack(&mut self, pack: Pack) {
        self.packs.tell = Some(Value::from(pack.screens).to_string());
        self.packs.in_use = Some(InUse { number: pack.number, hash: pack.hash, news: pack.news });
        self.packs.opened = false;
        self.library = Arc::new(pack.library);
        self.choose_words();
        self.stale = true;
    }
    /// The app can't show the screens it was told, so its own count again.
    pub fn refuse_screens(&mut self) {
        if self.packs.in_use.take().is_none() {
            return;
        }
        self.packs.hold(None, &mut self.store);
        self.packs.save(&mut self.store);
        self.packs.tell = Some("[]".into());
        self.library = Arc::new(Library::built_in());
        self.choose_words();
        self.stale = true;
    }
    pub(crate) fn packs_touched(&mut self, action: &Action) {
        let p = &mut self.packs;
        match action {
            Action::AppTab { .. } => return, // apps say this at the start too
            Action::AppOpen { screen } => {
                p.sheet = screen.is_sheet();
                if p.in_use.is_some() && !p.kept.good && !screen.is_live() {
                    p.opened = true;
                    p.try_out(self.now, &mut self.store);
                }
            }
            Action::AppClose => p.sheet = false,
            _ => {}
        }
        p.touched = Some(self.now);
    }
    fn is_between_jobs(&self) -> bool {
        let now = self.now;
        !self.ear.mic_on
            && !self.packs.sheet
            && self.packs.touched.is_none_or(|t| now - t > LEFT_ALONE)
            && !self.recording.is_running()
            && self.self_check.is_none()
            && !self.store.strikes.iter().any(|s| (0.0..JOB_OVER).contains(&(now - s.at)))
    }
    /// Puts the pack that waits in the place of the one in use.
    fn take_next(&mut self) -> bool {
        self.store.delete_record("screens/next".into());
        let next = self.packs.next.take();
        let Some(pack) = next.as_deref().and_then(|f| read(f, &self.device.app)) else { return false };
        self.packs.hold(next, &mut self.store);
        self.packs.try_out(self.now, &mut self.store);
        self.packs.coming = Some(pack);
        true
    }
    pub(crate) fn packs_tick(&mut self, quiet: bool) {
        if self.now > self.packs.since
            && let Some(pack) = self.packs.coming.take()
        {
            self.use_pack(pack);
        }
        if self.packs.kept.trying && self.now - self.packs.since > PROVEN {
            (self.packs.kept.trying, self.packs.kept.good) = (false, self.packs.opened);
            self.packs.save(&mut self.store);
        }
        if self.packs.next.is_some() && self.is_between_jobs() {
            self.take_next();
        }
        // reading an answer takes some milliseconds, which nobody should notice at the piano
        if quiet && !KEY.is_empty() && self.now >= self.packs.look_at && !self.ear.mic_on && !self.recording.is_running() {
            self.ask_for_pack(0);
        }
    }

    // ---- fetching ----

    /// Two small questions: which pack is the newest, and then, if it isn't here, for that one.
    fn ask_for_pack(&mut self, number: u64) {
        self.packs.asked = number;
        self.packs.look_at = self.now + LOOK_AGAIN;
        let name = if number == 0 { "newest".to_owned() } else { format!("{number}.json") };
        self.effects.push(Effect::Fetch(Request { id: ID, method: "GET".into(), url: format!("{PLACE}/{FITS}/{name}"), headers: Vec::new(), body: Vec::new() }));
    }
    pub(crate) fn packs_answered(&mut self, status: Option<u16>, body: &[u8]) {
        if status.is_none() {
            return;
        }
        self.packs.look_at = self.now + LOOK;
        let Some(text) = std::str::from_utf8(body).ok().filter(|_| status == Some(200) && body.len() < TOO_LONG) else { return };
        if self.packs.asked == 0 {
            let Some((Ok(number), hash)) = text.trim().split_once(' ').map(|(n, h)| (n.parse(), h)) else { return };
            let have = self.packs.in_use.as_ref().map_or(HASH, |p| &p.hash);
            if number > self.packs.kept.newest && (hash != have || self.packs.next.is_some()) {
                self.ask_for_pack(number);
            }
        } else if let Some(pack) = read(text, &self.device.app).filter(|p| p.number > self.packs.kept.newest) {
            self.packs.kept.newest = pack.number;
            self.packs.save(&mut self.store);
            self.store.save_record("screens/next".into(), &File { file: text.to_owned() }, Vec::new());
            self.packs.next = Some(text.to_owned());
        }
    }
}
