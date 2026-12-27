//! Keeps a tuner's devices in step, for those who sign in. Everything works without it.
//!
//! The server holds a log of changes and nothing else (backend/README.md). A change says what a saved record looks like now, or that
//! it is deleted. A round sends what waits here and then reads what is new there. `next` looks at what is still missing and asks for
//! that one thing, so a lost answer, a restart or an expired token need no plan of their own: the next look finds it missing again.
//!
//! What is shared, and which of two versions counts, is in store.rs. There are no threads and no network here: the app is asked to
//! `Fetch`, and answers with `answered`.

use crate::files::Files;
use crate::generated::{Screen, SettingsState};
use crate::sign_in::{Chance, Secret, escape, server};
use crate::store::{Noting, Store, gone, is_newer, read_record};
use crate::words::{Say, parts, say};
use crate::{Core, Effect, Record, Request};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// The server the app offers by itself. Empty: only people who type an address have an account side.
const SERVER: &str = "";

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
/// A change can show up this long after others that arrived later.
const LATE: f64 = 10.0 * MINUTE;
/// How often to look at the ids of all changes, from the start.
const LOOK_AT_ALL: f64 = 24.0 * 60.0 * MINUTE;
/// The longest pause after things went wrong, and the longest wait for an answer.
const PATIENCE: f64 = 10.0 * MINUTE;
const NO_ANSWER: f64 = 2.0 * MINUTE;
/// Strikes and characters in one change, and the most characters the server takes.
const STRIKES: usize = 200;
const CHARACTERS: usize = 400_000;
const TOO_LONG: usize = 900_000;
/// Changes read side by side.
const SIDE_BY_SIDE: usize = 6;
/// Known ids in one record.
const PAGE_OF_IDS: usize = 200;

/// What is remembered between starts, apart from secrets.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Saved {
    /// As it was typed.
    server: String,
    /// The tuner's library there. Another one means another account or an emptied server, and everything starts over.
    library: String,
    /// Where to go on reading.
    bookmark: String,
    /// When all ids were looked at, and when this device was last in step.
    looked: f64,
    in_step: f64,
    /// Everything here still waits to be sent.
    everything: bool,
    /// Settings, recording sessions and files were sent too. Versions before files were shared sent none.
    with_files: bool,
}
impl Default for Saved {
    fn default() -> Self {
        Saved { server: SERVER.into(), library: String::new(), bookmark: String::new(), looked: 0.0, in_step: 0.0, everything: false, with_files: false }
    }
}
/// A change on its way. It is kept until the server has it, because the server refuses the same id with other words.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Sending {
    id: String,
    /// The records in it, and the time of the version of each.
    records: Vec<(String, f64)>,
    body: String,
}
/// A change from the server that isn't taken in yet: its records with their text.
struct Arrived {
    id: String,
    records: Vec<(String, String)>,
}
/// What was asked, so that the answer can be understood.
#[derive(Clone, Debug, PartialEq)]
enum Ask {
    /// Where to sign in.
    Provider,
    /// The provider's token, for the code of a sign-in the first time, later for the one before it.
    SignIn,
    Token,
    Library,
    /// A place of their own on the server, for someone new.
    Open,
    Send,
    Page,
    Change(String),
    /// Has an older version of a record go for good.
    Drop(String),
}
struct Asked {
    id: u64,
    at: f64,
    ask: Ask,
}
#[derive(Default, PartialEq)]
enum Round {
    #[default]
    Over,
    Sending,
    Reading,
}

pub struct Sync {
    saved: Saved,
    secret: Secret,
    chance: Chance,
    /// The code a sign-in page came back with.
    code: String,
    /// The person wants to sign in, and the page to do it on.
    signing_in: bool,
    sign_in_page: Option<String>,
    /// The token the server takes, with the time it runs out.
    token: Option<(String, f64)>,
    /// The server knows whose the library is.
    ready: bool,
    /// The server doesn't know this person yet.
    is_new: bool,
    sending: Option<Sending>,
    /// Ids of all changes taken in or sent, in the pages they are saved in.
    known: HashSet<String>,
    pages: Vec<Vec<String>>,
    round: Round,
    round_ended: f64,
    /// A round is due whatever the time: after the start, a sign-in, or Sync now.
    wanted: bool,
    /// The next page to read, the places passed with the time of the change before them, and the time of the newest change.
    page: Option<String>,
    places: Vec<(f64, String)>,
    newest: f64,
    from_start: bool,
    unread: Vec<String>,
    /// The version of each record that counts, among the changes seen in this round, and the changes that hold older ones.
    counts: HashMap<String, Counts>,
    outdated: Vec<String>,
    arrived: Vec<Arrived>,
    asked: Vec<Asked>,
    last_id: u64,
    /// Things that went wrong in a row, and when to try again.
    fails: i32,
    wait: f64,
    offline: bool,
    /// Records the server won't take. They stay here, and don't hold up the others.
    refused: HashSet<String>,
    /// Another device has a newer app, and some of what it sent can't be read here.
    behind: bool,
    sign_in_failed: bool,
    signed_out_there: bool,
    pub files: Files,
    /// What Settings shows of it: the line, the one about files, whether someone is signed in, and whether Sync now can be pressed.
    shown: (Say, Say, bool, bool),
}

impl Sync {
    pub fn new(seed: [u8; 32]) -> Sync {
        Sync {
            saved: Saved::default(),
            secret: Secret::default(),
            chance: Chance::new(seed),
            code: String::new(),
            signing_in: false,
            sign_in_page: None,
            token: None,
            ready: false,
            is_new: false,
            sending: None,
            known: HashSet::new(),
            pages: Vec::new(),
            round: Round::Over,
            round_ended: 0.0,
            wanted: true,
            page: None,
            places: Vec::new(),
            newest: 0.0,
            from_start: false,
            unread: Vec::new(),
            counts: HashMap::new(),
            outdated: Vec::new(),
            arrived: Vec::new(),
            asked: Vec::new(),
            last_id: 0,
            fails: 0,
            wait: 0.0,
            offline: false,
            refused: HashSet::new(),
            behind: false,
            sign_in_failed: false,
            signed_out_there: false,
            files: Files::default(),
            shown: Default::default(),
        }
    }
    /// Marks the ids made on this device.
    pub fn mark(&mut self) -> u64 {
        self.chance.number()
    }
    pub fn restore(&mut self, r: &Record) {
        match r.key.split_once('/').unwrap_or((&r.key, "")) {
            ("sync", _) => self.saved = read_record(&r.text).unwrap_or_default(),
            ("sign-in", _) => {
                self.secret = serde_json::from_str(&r.text).unwrap_or_default();
                // the app asks for a sign-in, and what is here goes there again after it
                self.signed_out_there = !self.secret.pass.is_empty();
            }
            ("sending", _) => self.sending = read_record(&r.text),
            ("known", at) => {
                let (Ok(at), Some(ids)) = (at.parse::<usize>(), read_record::<Ids>(&r.text)) else { return };
                self.pages.resize(self.pages.len().max(at + 1), Vec::new());
                self.known.extend(ids.ids.iter().cloned());
                self.pages[at] = ids.ids;
            }
            _ => {}
        }
    }
    pub fn is_signed_in(&self) -> bool {
        !self.secret.refresh.is_empty() || !self.code.is_empty()
    }
    fn save(&self, store: &mut Store) {
        store.save_record("sync".into(), &self.saved, Vec::new());
    }
    fn know(&mut self, ids: Vec<String>, store: &mut Store) {
        let first = self.pages.len().saturating_sub(1);
        for id in ids {
            if self.pages.last().is_none_or(|p| p.len() >= PAGE_OF_IDS) {
                self.pages.push(Vec::new());
            }
            self.pages.last_mut().expect("just made").push(id.clone());
            self.known.insert(id);
        }
        for (at, page) in self.pages.iter().enumerate().skip(first) {
            store.save_record(format!("known/{at}"), &Ids { ids: page.clone() }, Vec::new());
        }
    }
    /// Another library: all that is here goes there, and all that is there comes here.
    fn start_over(&mut self, library: String, store: &mut Store) {
        for at in 0..self.pages.len() {
            store.delete_record(format!("known/{at}"));
        }
        store.delete_record("sending".into());
        (self.known, self.pages, self.sending) = Default::default();
        self.stop_reading();
        self.saved = Saved { server: self.saved.server.clone(), library, everything: true, with_files: true, ..Saved::default() };
        self.save(store);
        store.send_everything();
    }
    fn stop_reading(&mut self) {
        (self.unread, self.arrived, self.places, self.page, self.counts, self.outdated) = Default::default();
        self.round = Round::Over;
    }
    fn forget_sign_in(&mut self, store: &mut Store) {
        self.keep(Secret::default(), store);
        self.stop_reading();
        self.asked.clear();
        self.files.stop();
        (self.code, self.token, self.ready, self.is_new) = Default::default();
        (self.fails, self.wait, self.offline) = Default::default();
    }
    /// Something the person asked for doesn't wait for its turn.
    fn hurry(&mut self) {
        (self.fails, self.wait, self.wanted) = (0, 0.0, true);
        self.files.hurry();
    }

    // ---- for files.rs ----

    /// Signed in, with a token that holds, and the log was read at least once since the library was opened.
    pub fn can_ask(&self, now: f64) -> bool {
        self.is_signed_in() && self.ready && self.saved.in_step > 0.0 && !self.saved.everything && self.token.as_ref().is_some_and(|t| now < t.1 - MINUTE)
    }
    pub fn is_offline(&self) -> bool {
        self.offline
    }
    pub fn lose_token(&mut self) {
        self.token = None;
    }
    pub fn next_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }
    pub fn bearer(&self) -> (String, String) {
        // words-ok: servers know it by this
        ("Authorization".into(), format!("Bearer {}", self.token.as_ref().map_or("", |t| &t.0)))
    }
    pub fn library_address(&self) -> Option<String> {
        Some(format!("{}/api/v1/libraries/{}", server(&self.saved.server)?, self.saved.library))
    }

    // ---- what to ask next ----

    fn next(&mut self, now: f64, due: bool, store: &mut Store) -> Option<Ask> {
        if self.signing_in && self.asked.is_empty() {
            return Some(Ask::Provider);
        }
        if !self.is_signed_in() || now < self.wait {
            return None;
        }
        // only reading goes side by side
        let reading = self.asked.iter().all(|a| matches!(a.ask, Ask::Change(_))) && self.asked.len() < SIDE_BY_SIDE;
        let fresh = self.token.as_ref().is_some_and(|t| now < t.1 - MINUTE);
        if reading && fresh && let Some(row) = self.unread.pop() {
            return Some(Ask::Change(row));
        }
        let round = self.round != Round::Over || due || self.wanted;
        if !self.asked.is_empty() || !round && !self.files_wait(now) {
            return None;
        }
        if !fresh {
            return Some(if self.code.is_empty() { Ask::Token } else { Ask::SignIn });
        }
        if !self.ready {
            return Some(if self.is_new { Ask::Open } else { Ask::Library });
        }
        if !round {
            return None;
        }
        if self.round == Round::Over {
            self.round = Round::Sending;
            self.from_start = !(0.0..LOOK_AT_ALL).contains(&(now - self.saved.looked));
            self.page = Some(if self.from_start { String::new() } else { self.saved.bookmark.clone() });
        }
        if self.round == Round::Sending {
            if self.sending.is_some() || self.pack(store) {
                return Some(Ask::Send);
            }
            self.round = Round::Reading;
        }
        if self.page.is_some() {
            return Some(Ask::Page);
        }
        if let Some(row) = self.outdated.pop() {
            return Some(Ask::Drop(row));
        }
        self.end_round(now, store);
        None
    }
    /// Finds changes that nobody needs any more, because a newer one holds the same record, by the rule that every device goes by. So what
    /// was deleted or written over doesn't stay on the server.
    fn weigh(&mut self, record: String, deleted: bool, changed: f64, row: Option<String>) {
        if record.is_empty() || record.starts_with("strikes/") {
            return; // each of those is a record of its own
        }
        let new = Counts { deleted, changed, row };
        let Some(best) = self.counts.get_mut(&record) else { return drop(self.counts.insert(record, new)) };
        match (new.deleted, new.changed).partial_cmp(&(best.deleted, best.changed)) {
            Some(Ordering::Greater) => self.outdated.extend(std::mem::replace(best, new).row),
            Some(Ordering::Less) => self.outdated.extend(new.row),
            _ if best.row.is_none() => best.row = new.row,
            _ => {}
        }
    }
    /// Puts what waits into one change: one record, or many strikes.
    fn pack(&mut self, store: &mut Store) -> bool {
        let is_strike = |key: &String| key.starts_with("strike/");
        let waiting: Vec<String> = store.unsent.iter().filter(|k| !self.refused.contains(*k)).cloned().collect();
        let first = waiting.iter().find(|k| !is_strike(k)).or(waiting.first());
        let keys = match first {
            None => return false,
            Some(one) if !is_strike(one) => vec![one.clone()],
            Some(_) => waiting.into_iter().filter(is_strike).collect(),
        };
        let id = self.chance.word();
        let (mut records, mut body, mut changed_at) = (Vec::new(), String::new(), 0f64);
        for key in keys {
            let Some((text, version)) = store.text(&key).zip(store.version(&key)) else {
                store.is_sent(&key); // only a newer app can read it, so it came from one
                continue;
            };
            if text.len() > TOO_LONG {
                self.refused.insert(key);
                continue;
            }
            if records.len() >= STRIKES || !body.is_empty() && body.len() + text.len() > CHARACTERS {
                break;
            }
            // one line for each: JSON has no line breaks of its own
            body = if body.is_empty() { text } else { body + "\n" + &text };
            changed_at = changed_at.max(version.changed);
            records.push((key, version.changed));
        }
        let Some((key, _)) = records.first() else { return self.pack(store) };
        let (record, deleted) = if is_strike(key) { (format!("strikes/{id}"), false) } else { (key.clone(), store.version(key).is_some_and(|v| v.deleted)) };
        let mut change = json!({ "change_id": id, "record": record, "deleted": deleted, "changed_at": iso(changed_at) });
        if !deleted {
            change["body"] = body.into();
        }
        let sending = Sending { id, records, body: change.to_string() };
        store.save_record("sending".into(), &sending, Vec::new());
        self.sending = Some(sending);
        true
    }
    fn end_round(&mut self, now: f64, store: &mut Store) {
        (self.round, self.round_ended, self.wanted) = (Round::Over, now, false);
        self.saved.in_step = now;
        // what waits to be taken in is only in memory, so a restart has to find it again
        if self.arrived.is_empty() {
            // counted from the newest change, so no clock of a device matters
            if let Some(place) = self.places.iter().rfind(|p| self.newest - p.0 > LATE) {
                self.saved.bookmark = place.1.clone();
            }
            if self.from_start {
                self.saved.looked = now;
            }
        }
        self.places.clear();
        self.counts.clear();
        if self.saved.everything {
            self.saved.everything = false;
            store.note_each();
        }
        self.save(store);
    }
    fn request(&mut self, ask: &Ask, back: &str) -> Option<Request> {
        let server = server(&self.saved.server)?;
        let changes = format!("{server}/api/v1/libraries/{}/changes", self.saved.library);
        let api = self.bearer();
        let kind = |kind: &str| ("Content-Type".to_owned(), kind.to_owned());
        let (method, url, headers, body) = match ask {
            Ask::Provider => ("GET", format!("{server}/.well-known/openid-configuration"), Vec::new(), String::new()),
            Ask::SignIn => ("POST", self.secret.tokens.clone(), vec![kind("application/x-www-form-urlencoded")], self.secret.first(&self.code, back)),
            Ask::Token => ("POST", self.secret.tokens.clone(), vec![kind("application/x-www-form-urlencoded")], self.secret.next()),
            // everyone's library has the same name, so two devices that start at the same moment get the same one
            Ask::Library => ("PUT", format!("{server}/api/v1/libraries"), vec![api, kind("application/json")], json!({ "name": "main" }).to_string()),
            // the key makes a second try the same as the first
            Ask::Open => (
                "POST",
                format!("{server}/api/v1/stego/my-tenants"),
                vec![api, kind("application/json"), ("Idempotency-Key".to_owned(), "\"open\"".to_owned())],
                "{}".to_owned(),
            ),
            Ask::Send => ("PUT", changes, vec![api, kind("application/json")], self.sending.as_ref()?.body.clone()),
            Ask::Page => {
                let from = self.page.as_ref().filter(|p| !p.is_empty()).map_or(String::new(), |p| format!("&cursor={}", escape(p)));
                ("GET", format!("{changes}?orderBy=received_at&pageSize=200&fields=change_id,received_at,record,deleted,changed_at{from}"), vec![api], String::new())
            }
            Ask::Change(row) => ("GET", format!("{changes}/{row}"), vec![api], String::new()),
            Ask::Drop(row) => ("DELETE", format!("{changes}/{row}"), vec![api], String::new()),
        };
        Some(Request { id: self.next_id(), method: method.into(), url, headers, body: body.into_bytes() })
    }

    // ---- answers ----

    /// Waits longer each time. Answers that come side by side count once.
    fn later(&mut self, now: f64, pause: f64) {
        if now >= self.wait {
            self.wait = now + (pause * f64::from(self.fails).exp2()).min(PATIENCE);
            self.fails = (self.fails + 1).min(20);
        }
    }
    fn take(&mut self, ask: Ask, status: Option<u16>, body: &[u8], now: f64, store: &mut Store, back: &str) {
        self.signing_in &= ask != Ask::Provider;
        let good = self.read(&ask, status, body, now, store, back);
        if good.is_some() {
            // a new token proves nothing yet: the service may still refuse it
            if !matches!(ask, Ask::SignIn | Ask::Token) {
                (self.fails, self.offline) = (0, false);
            }
            return;
        }
        match (&ask, status) {
            // it got there a moment ago, and the server can't read it back yet
            (Ask::Send | Ask::Library, Some(201 | 409)) => return self.later(now, 0.5 * SECOND),
            // someone new. After a 409 they aren't any more, or never may be again, so each time waits longer
            (Ask::Library, Some(403)) | (Ask::Open, Some(409)) => {
                self.is_new = ask == Ask::Library;
                return self.later(now, 0.5 * SECOND);
            }
            (Ask::Provider, _) => {
                self.sign_in_failed = true;
                return;
            }
            (Ask::SignIn | Ask::Token, Some(400 | 401)) => {
                self.sign_in_failed = self.secret.refresh.is_empty();
                self.signed_out_there = !self.sign_in_failed;
                return self.forget_sign_in(store);
            }
            (_, Some(401)) => {
                self.token = None;
                self.unread.extend(match ask {
                    Ask::Change(row) => Some(row),
                    _ => None,
                });
                return self.later(now, 0.5 * SECOND);
            }
            (Ask::Send, Some(400 | 413 | 422)) => {
                self.refused.extend(self.sending.take().map_or(Vec::new(), |s| s.records).into_iter().map(|r| r.0));
                return store.delete_record("sending".into());
            }
            // an old bookmark means nothing to it any more: read from the start
            (Ask::Page, Some(400)) if self.page.as_ref().is_some_and(|p| !p.is_empty()) => {
                self.saved.bookmark.clear();
                (self.page, self.from_start) = (Some(String::new()), true);
                return;
            }
            // the server doesn't know the library, or not yet
            (Ask::Send | Ask::Page, Some(404)) => self.ready = false,
            // another device had it go, since a newer one holds the same record, or the next look finds it again
            (Ask::Change(_), Some(404)) => return,
            (Ask::Change(row), _) => self.unread.push(row.clone()),
            _ => {}
        }
        self.offline = true;
        self.later(now, 5.0 * SECOND);
    }
    /// Takes in a good answer. None when it isn't one.
    fn read(&mut self, ask: &Ask, status: Option<u16>, body: &[u8], now: f64, store: &mut Store, back: &str) -> Option<()> {
        fn json<T: DeserializeOwned>(body: &[u8]) -> Option<T> {
            serde_json::from_slice(body).ok()
        }
        match (ask, status?) {
            (Ask::Provider, 200) => {
                let provider = json(body)?;
                let secret = Secret::new(&mut self.chance, &provider)?;
                self.sign_in_page = Some(secret.page(&provider, back));
                self.keep(secret, store);
            }
            (Ask::SignIn | Ask::Token, 200) => {
                let t: Tokens = json(body)?;
                self.code.clear();
                // kept before the token is used, because the one before it is worth nothing any more
                let refresh = if t.refresh_token.is_empty() { self.secret.refresh.clone() } else { t.refresh_token };
                self.keep(Secret { tokens: self.secret.tokens.clone(), refresh, ..Secret::default() }, store);
                self.token = Some((t.access_token, now + t.expires_in.max(120.0) * SECOND));
            }
            (Ask::Library, 200) => {
                let id = json::<Library>(body)?.id;
                if id != self.saved.library {
                    self.start_over(id, store);
                }
                self.ready = true;
            }
            (Ask::Open, 200 | 201) => self.is_new = false,
            (Ask::Send, 200 | 201) => {
                let sent = self.sending.take()?;
                for (key, changed) in sent.records {
                    if store.version(&key).is_some_and(|v| v.changed == changed) {
                        store.is_sent(&key);
                    }
                }
                self.know(vec![sent.id], store);
                store.delete_record("sending".into());
                if let Some(c) = json::<Change>(sent.body.as_bytes()) {
                    if c.deleted {
                        // looks at all changes at once, for those that hold what was deleted
                        (self.from_start, self.page) = (true, Some(String::new()));
                    }
                    self.weigh(c.record, c.deleted, from_iso(&c.changed_at)?, None);
                }
            }
            (Ask::Drop(_), 200 | 204 | 404 | 405) => {}
            (Ask::Page, 200) => {
                let page: Page = json(body)?;
                let new = |c: &&Row| !self.known.contains(&c.change_id) && !self.arrived.iter().any(|a| a.id == c.change_id);
                self.unread.extend(page.items.iter().filter(new).map(|c| c.id.clone()));
                if let Some(last) = page.items.last().and_then(|c| from_iso(&c.received_at)) {
                    self.newest = last;
                    self.places.extend(page.next.iter().map(|next| (last, next.clone())));
                }
                self.page = page.next;
                for c in page.items {
                    self.weigh(c.record, c.deleted, from_iso(&c.changed_at).unwrap_or(0.0), Some(c.id));
                }
                self.unread.retain(|row| !self.outdated.contains(row));
            }
            (Ask::Change(_), 200) => {
                let change: Change = json(body)?;
                let records = change.records();
                // left on the server until this app is updated too: what is here stays as it was
                self.behind |= records.iter().any(|r| is_newer(&r.1));
                if !records.iter().any(|r| is_newer(&r.1)) {
                    self.arrived.push(Arrived { records, id: change.change_id });
                }
            }
            _ => return None,
        }
        Some(())
    }
    /// Keeps the secret where only this device can read it.
    fn keep(&mut self, secret: Secret, store: &mut Store) {
        self.secret = secret;
        store.keep_secret("sign-in", (self.secret != Secret::default()).then(|| serde_json::to_string(&self.secret).expect("plain data")));
    }

    // ---- words ----

    fn words(&self, now: f64, unsent: usize) -> Say {
        let refused = self.refused.len().min(unsent);
        let waiting = unsent - refused;
        let last = self.saved.in_step;
        let ago = match ((now - last) / 60_000.0).max(0.0) as usize {
            0 => ("now", 0),
            m @ 1..60 => ("minutes", m),
            m @ 60..1440 => ("hours", m / 60),
            _ => ("day", 0),
        };
        let line = match waiting {
            1.. if self.offline => say::sync_waiting_connection(waiting),
            1.. => say::sync_waiting(waiting),
            _ if self.round != Round::Over && self.saved.looked == 0.0 => say::sync_fetching(),
            _ if self.offline && self.saved.in_step == 0.0 => say::sync_offline(),
            _ if self.offline => say::sync_offline_since(ago.0, ago.1, last),
            _ if !self.arrived.is_empty() => say::sync_arrived(),
            _ if self.saved.in_step == 0.0 => say::sync_connecting(),
            _ if self.behind => say::sync_in_step_behind(ago.0, ago.1, last),
            _ => say::sync_in_step(ago.0, ago.1, last),
        };
        if refused == 0 { line } else { say::two_sentences(line, say::sync_refused(refused)) }
    }
}

impl Core {
    /// What came back for a `Fetch`: the status and the body, or no status when there was no answer at all.
    pub fn answered(&mut self, id: u64, status: Option<u16>, body: &[u8]) {
        if id == crate::packs::ID {
            return self.packs_answered(status, body);
        }
        if self.list_answered(id, status, body) || self.file_answered(id, status, body) {
            return;
        }
        let Some(at) = self.sync.asked.iter().position(|a| a.id == id) else { return };
        let ask = self.sync.asked.remove(at).ask;
        self.sync.take(ask, status, body, self.now, &mut self.store, &self.device.back);
    }
    /// The address the sign-in page came back to. Empty when the person closed the page.
    pub fn came_back(&mut self, address: &str) {
        if self.sync.secret.proof.is_empty() {
            return;
        }
        match self.sync.secret.code(address) {
            Some(code) => {
                self.sync.code = code;
                self.sync.hurry();
            }
            None => {
                self.sync.sign_in_failed = !address.is_empty();
                self.sync.keep(Secret::default(), &mut self.store);
            }
        }
        self.stale = true;
    }
    /// The file asked for with `Effect::Load`, or None when the device hasn't got it.
    pub fn loaded(&mut self, key: &str, blob: Option<Vec<u8>>) {
        self.store.file_loaded(key, blob);
    }
    pub(crate) fn sync_begin(&mut self) {
        if self.sync.saved.everything {
            self.store.send_everything();
        } else if !self.sync.saved.library.is_empty() {
            self.store.noting = Noting::Each;
            if !self.sync.saved.with_files {
                self.store.send_later_kinds();
                self.sync.saved.with_files = true;
                self.sync.save(&mut self.store);
            }
        }
    }
    pub(crate) fn set_server(&mut self, typed: String) {
        if !self.sync.is_signed_in() {
            self.sync.saved.server = typed;
            self.sync.save(&mut self.store);
        }
    }
    /// The web app came from this server, so nobody has to type it. An address that someone did type stays.
    pub fn at_home(&mut self, server: &str) {
        if self.sync.saved.server.is_empty() {
            self.set_server(server.to_owned());
            self.stale = true;
        }
    }
    pub(crate) fn sign_in(&mut self) {
        if server(&self.sync.saved.server).is_some() && !self.sync.is_signed_in() {
            (self.sync.signing_in, self.sync.sign_in_failed, self.sync.signed_out_there) = (true, false, false);
        }
    }
    /// The pianos stay here. What still waits is sent after the next sign-in to the same account.
    pub(crate) fn sign_out(&mut self) {
        self.sync.forget_sign_in(&mut self.store);
    }
    pub(crate) fn sync_now(&mut self) {
        self.sync.hurry();
        self.sync.refused.clear();
    }

    /// Listening on Tune or Sweep: nothing about the open piano may move now.
    fn is_at_work(&self) -> bool {
        self.ear.mic_on && matches!(self.tab, Screen::Tune | Screen::Sweep)
    }
    pub(crate) fn sync_tick(&mut self, between_strikes: bool) {
        let now = self.now;
        if between_strikes && !self.recording.is_running() && self.self_check.is_none() {
            self.take_in_arrived();
        }
        if let Some(at) = self.sync.asked.iter().position(|a| !(0.0..NO_ANSWER).contains(&(now - a.at))) {
            let id = self.sync.asked[at].id;
            self.answered(id, None, &[]);
        }
        if let Some(page) = self.sync.sign_in_page.take() {
            self.effects.push(Effect::SignIn { page, back: self.device.back.clone() });
        }
        let rested = now - self.sync.round_ended;
        let due = if self.is_at_work() {
            rested > 10.0 * MINUTE
        } else if self.store.unsent.len() > self.sync.refused.len() {
            // a little after the last edit, so that a name isn't sent letter by letter
            rested.min(now - self.store.edited) > 15.0 * SECOND
        } else {
            rested > 5.0 * MINUTE
        };
        while let Some(ask) = self.sync.next(now, due, &mut self.store) {
            let Some(request) = self.sync.request(&ask, &self.device.back) else { break };
            self.sync.asked.push(Asked { id: request.id, at: now, ask });
            self.effects.push(Effect::Fetch(request));
        }
        self.files_tick(self.is_at_work());
        let s = &self.sync;
        let can_sync = s.is_signed_in() && (s.offline || s.round == Round::Over && !s.wanted);
        let shown = (s.words(now, self.store.unsent.len()), self.files_words(), s.is_signed_in(), can_sync);
        if self.sync.shown != shown {
            self.sync.shown = shown;
            self.stale = true;
        }
    }
    /// Takes in what came from other devices. What would disturb the person waits: anything about the piano they are listening to,
    /// and anything they changed here themselves that isn't sent yet.
    fn take_in_arrived(&mut self) {
        if self.sync.arrived.is_empty() {
            return;
        }
        self.save_times(true);
        let at_work = self.is_at_work();
        let untouched = self.store.piano().changed == 0.0;
        let (mut now, mut mine) = (Vec::new(), false);
        for change in &mut self.sync.arrived {
            let (wait, take): (Vec<_>, Vec<_>) = std::mem::take(&mut change.records).into_iter().partition(|(key, text)| {
                let open = self.store.is_open(key, text);
                mine |= open;
                at_work && (open || untouched || key.starts_with("setting/")) || self.store.unsent.contains(key)
            });
            change.records = wait;
            now.extend(take);
        }
        let done: Vec<String> = self.sync.arrived.extract_if(.., |c| c.records.is_empty()).map(|c| c.id).collect();
        if done.is_empty() && now.is_empty() {
            return;
        }
        let on = |c: &Core| (c.store.piano().id.clone(), c.store.visit().id.clone(), c.store.piano().lock.as_ref().map(|l| l.id.clone()));
        let before = on(self);
        let order = self.store.settings.order.clone();
        self.store.arrive(now);
        if self.store.settings.order != order {
            self.store.settings.step = 0;
            self.store.save_settings();
            self.plan_steps();
        }
        // after the records, so that a restart in between reads the change once more instead of never
        self.sync.know(done, &mut self.store);
        if !self.recording.is_running() {
            self.recordings_changed();
        }
        self.choose_words();
        if on(self) != before {
            self.visit_changed();
        } else if mine {
            self.targets_changed();
            if !self.sweep.running {
                self.sweep_resume();
            }
        }
        self.client.revision += 1;
        self.stale = true;
    }

    pub(crate) fn view_account(&self, s: &mut SettingsState) {
        let sync = &self.sync;
        s.server = sync.saved.server.clone();
        (s.signed_in, s.signed_out, s.can_sync) = (sync.shown.2, !sync.shown.2, sync.shown.3);
        s.files = self.word(sync.shown.1.clone());
        s.mobile_data = self.store.settings.mobile_data;
        let has_files = s.signed_in && !s.files.is_empty();
        (s.asks_mobile_data, s.files_only) = (has_files && sync.files.metered.is_some(), has_files && sync.files.metered.is_none());
        s.can_sign_in = server(&sync.saved.server).is_some();
        let (title, text) = if s.signed_in {
            (say::account_signed_in(), sync.shown.0.clone())
        } else if sync.signed_out_there {
            (say::account_again(), say::account_again_why())
        } else if sync.sign_in_failed {
            (say::account_not_signed_in(), say::account_failed())
        } else if s.can_sign_in {
            (say::account_not_signed_in(), say::account_can())
        } else {
            (say::account_not_signed_in(), say::account_needs_server())
        };
        (s.account_title, s.account_text) = (self.word(title), self.word(text));
    }
}

// ---- what the server says ----

#[derive(Default, Serialize, Deserialize)]
struct Ids {
    ids: Vec<String>,
}
#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    #[serde(default)]
    refresh_token: String,
    #[serde(default)]
    expires_in: f64,
}
#[derive(Deserialize)]
struct Library {
    id: String,
}
#[derive(Deserialize)]
struct Page {
    items: Vec<Row>,
    next: Option<String>,
}
#[derive(Deserialize)]
struct Row {
    id: String,
    change_id: String,
    received_at: String,
    record: String,
    #[serde(default)]
    deleted: bool,
    changed_at: String,
}
struct Counts {
    deleted: bool,
    changed: f64,
    row: Option<String>,
}
#[derive(Deserialize)]
struct Change {
    change_id: String,
    record: String,
    #[serde(default)]
    deleted: bool,
    changed_at: String,
    #[serde(default)]
    body: Option<String>,
}
impl Change {
    /// The records in it, each with its key and text.
    fn records(&self) -> Vec<(String, String)> {
        #[derive(Deserialize)]
        struct Id {
            id: String,
        }
        let body = self.body.as_deref().unwrap_or("");
        if self.record.starts_with("strikes/") {
            return body.lines().filter_map(|text| Some((format!("strike/{}", serde_json::from_str::<Id>(text).ok()?.id), text.to_owned()))).collect();
        }
        let id = self.record.split_once('/').map_or("", |r| r.1);
        let text = if self.deleted { gone(id, from_iso(&self.changed_at).unwrap_or(0.0)) } else { body.to_owned() };
        vec![(self.record.clone(), text)]
    }
}

/// `2026-12-26T14:14:08.120Z`.
fn iso(ms: f64) -> String {
    let (year, month, day, minutes) = parts(ms, 0);
    format!("{year}-{:02}-{day:02}T{:02}:{:02}:{:06.3}Z", month + 1, minutes / 60, minutes % 60, ms.rem_euclid(MINUTE) / SECOND)
}
pub(crate) fn from_iso(text: &str) -> Option<f64> {
    let (day, time) = text.trim_end_matches('Z').split_once('T')?;
    let numbers = |t: &str, by: char| t.split(by).map(|n| n.parse::<f64>().ok()).collect::<Option<Vec<f64>>>();
    let ([year, month, day], [hours, minutes, seconds]) = (*numbers(day, '-')?.first_chunk()?, *numbers(time, ':')?.first_chunk()?);
    // years from March, so that leap days come last
    let (y, m) = if month > 2.0 { (year, month - 3.0) } else { (year - 1.0, month + 9.0) };
    let days = 365.0 * y + (y / 4.0).floor() - (y / 100.0).floor() + (y / 400.0).floor() + ((153.0 * m + 2.0) / 5.0).floor() + day - 1.0 - 719_468.0;
    Some(((days * 24.0 + hours) * 60.0 + minutes) * MINUTE + (seconds * SECOND).round())
}
