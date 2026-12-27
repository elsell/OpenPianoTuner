//! Sounds and pictures on the server. The log of changes (sync.rs) never holds them: each is a row of its own there with one file, so
//! that deleting it leaves nothing behind. This sends what is new here, has go what was deleted, and fetches what is asked for.
//!
//! A row is known by the file's key, `sound/<id>` or `image/<id>`, and its file is written once and never changes. So every step can be
//! done twice without harm, and nothing has to be remembered but what is still to do (sounds.rs): whatever an answer got lost for is
//! simply asked again.
//!
//! It goes on beside the rounds of the log, a few files at a time, and only one while someone listens to a piano.

use crate::sounds::Found;
use crate::sync::Sync;
use crate::words::{Say, say};
use crate::{Core, Effect, Request};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const SIDE_BY_SIDE: usize = 3;
const NO_ANSWER: f64 = 2.0 * MINUTE;
/// How long to leave a file that isn't there yet, a full server, and one that keeps no files.
const NOT_YET: f64 = 10.0 * MINUTE;
const FULL: f64 = 60.0 * MINUTE;
const UNABLE: f64 = 24.0 * 60.0 * MINUTE;
/// The sounds of this many visits of the open piano are fetched before anyone asks.
const VISITS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Job {
    Send,
    Fetch,
    Drop,
    /// Only to hear whether this server keeps files.
    Ask,
}
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// The device is reading the file.
    Load,
    /// The server is asked for the row, which it makes if there is none.
    Row,
    /// The file itself is on its way, or on its way out.
    File,
}
struct Going {
    /// Of the request that is out.
    id: u64,
    at: f64,
    key: String,
    job: Job,
    step: Step,
    file: Vec<u8>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trouble {
    NotThere,
    Offline,
    Damaged,
}
#[derive(Default)]
pub struct Files {
    going: Vec<Going>,
    /// What the person waits for.
    now: Vec<String>,
    trouble: HashMap<String, (Trouble, f64)>,
    /// Whether this server keeps files, once it said so, and when to ask again if it doesn't.
    keeps: Option<bool>,
    ask_again: f64,
    full_until: f64,
    refused: HashSet<String>,
    /// Sounds of the open piano that are only on the server, and when that was looked up.
    near: Vec<String>,
    near_at: f64,
    fails: i32,
    wait: f64,
    offline: bool,
    /// Whether the way to the internet costs by the amount. None when the device can't tell.
    pub metered: Option<bool>,
}
impl Files {
    /// Whoever signs in next, or presses Sync now, starts afresh.
    pub fn hurry(&mut self) {
        let metered = self.metered;
        *self = Files { going: std::mem::take(&mut self.going), now: std::mem::take(&mut self.now), metered, ..Files::default() };
    }
    pub fn stop(&mut self) {
        self.hurry();
        self.going.clear();
        self.now.clear();
    }
    fn is_going(&self, key: &str) -> bool {
        self.going.iter().any(|g| g.key == key)
    }
    fn later(&mut self, now: f64, pause: f64) {
        if now >= self.wait {
            self.wait = now + (pause * f64::from(self.fails).exp2()).min(NOT_YET);
            self.fails = (self.fails + 1).min(20);
        }
    }
    fn went_wrong(&mut self, key: &str, what: Trouble, until: f64) {
        self.trouble.insert(key.to_owned(), (what, until));
        self.now.retain(|k| k != key);
    }
    fn rests(&self, key: &str, now: f64) -> bool {
        self.trouble.get(key).is_some_and(|t| now < t.1)
    }
}

impl Sync {
    /// Something is to do with files, so a token is worth getting outside a round too.
    pub fn files_wait(&self, now: f64) -> bool {
        !self.files.now.is_empty() && now >= self.files.wait
    }
    fn file_request(&mut self, going: &Going, row: Option<&str>) -> Option<Request> {
        let (to, key) = (self.library_address()?, &going.key);
        let mut headers = vec![self.bearer()];
        let mut kind = |kind: &str| headers.push(("Content-Type".to_owned(), kind.to_owned()));
        let (method, url, body) = match (row, going.job) {
            (_, Job::Ask) => ("GET", format!("{to}/files?pageSize=1"), Vec::new()),
            (None, _) => {
                kind("application/json");
                ("PUT", format!("{to}/files"), json!({ "name": key }).to_string().into_bytes())
            }
            (Some(row), Job::Send) => {
                kind(if key.starts_with("sound/") { "audio/flac" } else { "image/jpeg" });
                ("PUT", format!("{to}/files/{row}/content"), going.file.clone())
            }
            (Some(row), Job::Fetch) => ("GET", format!("{to}/files/{row}/content"), Vec::new()),
            (Some(row), Job::Drop) => ("DELETE", format!("{to}/files/{row}"), Vec::new()),
        };
        Some(Request { id: self.next_id(), method: method.into(), url, headers, body })
    }
}

impl Core {
    /// Asks for a file at once. Otherwise why it can't come. Ask again until it is here.
    pub(crate) fn fetch_now(&mut self, key: &str) -> Result<(), Say> {
        let f = &mut self.sync.files;
        if let Some((what, _)) = f.trouble.remove(key) {
            return Err(match what {
                Trouble::Offline => say::sound_no_connection(),
                Trouble::NotThere | Trouble::Damaged => say::sound_not_sent_yet(),
            });
        }
        if !self.sync.is_signed_in() || self.is_owner() || self.sync.files.keeps == Some(false) {
            return Err(say::sound_elsewhere());
        }
        let f = &mut self.sync.files;
        if !f.now.iter().any(|k| k == key) {
            f.now.push(key.to_owned());
            (f.wait, f.fails) = (0.0, 0);
        }
        Ok(())
    }
    /// Whether the way to the internet costs by the amount, as the device tells when it changes.
    pub fn metered(&mut self, metered: bool) {
        self.stale |= self.sync.files.metered != Some(metered);
        self.sync.files.metered = Some(metered);
    }
    pub(crate) fn set_mobile_data(&mut self, on: bool) {
        self.store.settings.mobile_data = on;
        self.store.save_settings();
    }
    fn waits_for_wifi(&self) -> bool {
        self.sync.files.metered == Some(true) && !self.store.settings.mobile_data
    }

    pub(crate) fn files_tick(&mut self, at_work: bool) {
        let now = self.now;
        if self.is_owner() {
            return; // theirs come with their tuner's pages (business/portal.rs)
        }
        while let Some(at) = self.sync.files.going.iter().position(|g| g.step != Step::Load && !(0.0..NO_ANSWER).contains(&(now - g.at))) {
            let id = self.sync.files.going[at].id;
            self.file_answered(id, None, &[]);
        }
        if !self.sync.can_ask(now) {
            return;
        }
        for at in (0..self.sync.files.going.len()).rev() {
            if self.sync.files.going[at].step != Step::Load {
                continue;
            }
            let key = self.sync.files.going[at].key.clone();
            match self.store.file(&key) {
                Found::Here(file) => {
                    let g = self.sync.files.going.remove(at);
                    self.go(Going { step: Step::Row, file, ..g }, None);
                }
                Found::Coming => {}
                Found::Missing => {
                    self.sync.files.going.remove(at);
                    // there is nothing to send. A photo lost here, as from a backup without them, may be there
                    self.store.file_sent(&key);
                    self.store.want_lost_image(&key);
                }
            }
        }
        let lanes = if at_work { 1 } else { SIDE_BY_SIDE };
        while self.sync.files.going.len() < lanes && now >= self.sync.files.wait {
            let Some((key, job)) = self.next_file() else { break };
            let step = if job == Job::Send { Step::Load } else { Step::Row };
            let going = Going { id: 0, at: now, key, job, step, file: Vec::new() };
            if job == Job::Send { self.sync.files.going.push(going) } else { self.go(going, None) }
        }
    }
    fn go(&mut self, mut g: Going, row: Option<&str>) {
        let Some(request) = self.sync.file_request(&g, row) else { return };
        (g.id, g.at) = (request.id, self.now);
        if row.is_some() {
            g.step = Step::File;
        }
        self.sync.files.going.push(g);
        self.effects.push(Effect::Fetch(request));
    }
    fn next_file(&mut self) -> Option<(String, Job)> {
        let now = self.now;
        let near_is_old = !(0.0..20.0 * SECOND).contains(&(now - self.sync.files.near_at));
        let (f, sounds) = (&self.sync.files, &self.store.sounds);
        match f.keeps {
            None if f.going.is_empty() => return Some((String::new(), Job::Ask)),
            None => return None,
            Some(false) if now >= f.ask_again && f.going.is_empty() => return Some((String::new(), Job::Ask)),
            Some(false) => return None,
            Some(true) => {}
        }
        if let Some(key) = f.now.iter().find(|k| !f.is_going(k)) {
            return Some((key.clone(), Job::Fetch));
        }
        // a sent file that was deleted meanwhile has to have arrived before it can go
        if let Some(key) = sounds.drop.iter().find(|k| !f.is_going(k)) {
            return Some((key.clone(), Job::Drop));
        }
        if self.waits_for_wifi() {
            return None;
        }
        if now >= f.full_until && let Some(key) = sounds.send.iter().find(|k| !f.is_going(k) && !f.refused.contains(*k)) {
            return Some((key.clone(), Job::Send));
        }
        let free = |k: &&String| !f.is_going(k) && !f.rests(k, now);
        if let Some(key) = sounds.fetch.iter().find(free) {
            return Some((key.clone(), Job::Fetch));
        }
        if near_is_old {
            let near = self.store.sounds_elsewhere(VISITS);
            (self.sync.files.near, self.sync.files.near_at) = (near, now);
        }
        let f = &self.sync.files;
        let next = f.near.iter().find(|k| !f.is_going(k) && !f.rests(k, now) && !self.store.has_sound(&k["sound/".len()..]));
        next.map(|k| (k.clone(), Job::Fetch))
    }

    /// Whether the answer was about a file.
    pub(crate) fn file_answered(&mut self, id: u64, status: Option<u16>, body: &[u8]) -> bool {
        let Some(at) = self.sync.files.going.iter().position(|g| g.step != Step::Load && g.id == id) else { return false };
        let g = self.sync.files.going.remove(at);
        let (now, key) = (self.now, g.key.clone());
        let f = &mut self.sync.files;
        let good = status.is_some_and(|s| (200..300).contains(&s));
        if good {
            (f.fails, f.offline) = (0, false);
        }
        match (g.job, &g.step, status) {
            (_, _, Some(401)) => {
                self.sync.lose_token();
                self.sync.files.later(now, 0.5 * SECOND);
            }
            (Job::Ask, _, Some(200)) => f.keeps = Some(true),
            // the library is there, since the log was just read from it: this server knows nothing of files
            (Job::Ask, _, Some(403 | 404 | 405)) | (_, Step::Row, Some(404 | 405)) => (f.keeps, f.ask_again) = (Some(false), now + UNABLE),
            (_, Step::Row, Some(200 | 201)) => {
                let row: Value = serde_json::from_slice(body).unwrap_or_default();
                let is_full = row["content"]["state"] == "ready";
                match row["id"].as_str().filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) {
                    None => f.later(now, 5.0 * SECOND),
                    Some(_) if g.job == Job::Send && is_full => self.store.file_sent(&key),
                    Some(_) if g.job == Job::Fetch && !is_full => f.went_wrong(&key, Trouble::NotThere, now + NOT_YET),
                    Some(row) => self.go(g, Some(row)),
                }
            }
            (Job::Send, _, Some(200 | 201 | 204)) => self.store.file_sent(&key),
            (Job::Send, _, Some(409)) if serde_json::from_slice::<Value>(body).is_ok_and(|b| b.to_string().contains("file.exists")) => self.store.file_sent(&key),
            (Job::Send, _, Some(413 | 507)) => f.full_until = now + FULL,
            (Job::Send, _, Some(400 | 415 | 422)) => drop(f.refused.insert(key)),
            (Job::Fetch, _, Some(200)) => {
                if self.store.file_arrived(&key, body.to_vec()) {
                    f.now.retain(|k| *k != key);
                    f.trouble.remove(&key);
                } else {
                    f.went_wrong(&key, Trouble::Damaged, now + UNABLE);
                }
            }
            (Job::Drop, _, Some(200 | 202 | 204 | 404 | 410)) => self.store.file_dropped(&key),
            // a row made a moment ago can't be read back yet
            (_, _, Some(404 | 409)) => f.later(now, 0.5 * SECOND),
            _ => {
                f.offline = true;
                if f.now.contains(&key) {
                    f.went_wrong(&key, Trouble::Offline, now + 5.0 * SECOND);
                }
                f.later(now, 5.0 * SECOND);
            }
        }
        true
    }

    /// Where the sounds and photos are, for the account page.
    pub(crate) fn files_words(&self) -> Say {
        let f = &self.sync.files;
        let refused = f.refused.len().min(self.store.sounds.send.len());
        let waiting = self.store.sounds.send.len() - refused;
        match (f.keeps, waiting) {
            (Some(false), _) => say::files_not_kept(),
            (_, 1..) if self.now < f.full_until => say::files_full(waiting),
            (_, 1..) if self.waits_for_wifi() => say::files_wait_for_wifi(waiting),
            (_, 1..) if f.offline || self.sync.is_offline() => say::files_wait(waiting),
            (Some(true), 1..) => say::files_sending(waiting),
            (Some(true), 0) if refused > 0 => say::files_refused(refused),
            (Some(true), 0) => say::files_all(),
            (None, _) => Say::Nothing,
        }
    }
}
