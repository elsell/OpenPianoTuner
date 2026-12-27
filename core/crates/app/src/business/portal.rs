//! The line between a piano's owner and its tuner, by way of the server (backend/portal). A tuner's app leaves pages there for an owner,
//! made of what the owner may see (pages.rs), and the owner's app leaves letters: checks of the piano, and wishes for a visit.
//!
//! Like sync.rs it has no plan that could be lost: `next` looks at what is still missing on either side and asks for that one thing.
//! One question is under way at a time. The sign-in and its tokens are those of sync.rs.

use super::books::Sharing;
use super::pages::file_page;
use super::sharing::Invitation;
use crate::generated::{Area, Screen};
use crate::sign_in::{escape, server, sha256};
use crate::sounds::{Found, is_file};
use crate::store::read_record;
use crate::{Core, Effect, Record, Request};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashSet};

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
/// How often each side looks for something new from the other.
const LOOK: f64 = MINUTE;
/// The same while someone is waiting for the other to connect, for this long after the invitation.
const LOOK_SOON: f64 = 10.0 * SECOND;
const SOON: f64 = 30.0 * MINUTE;
/// After an edit, the tuner's app waits this long before it makes new pages, so that no note goes out half written.
const SETTLED: f64 = 10.0 * SECOND;
/// The longest pause after things went wrong, and the longest wait for an answer.
const PATIENCE: f64 = 10.0 * MINUTE;
const NO_ANSWER: f64 = 2.0 * MINUTE;
/// The most characters the server takes in one page or letter.
pub(super) const TOO_LONG: usize = 900_000;
/// How long a link may be missing before it counts as ended. The server can lag a moment behind itself.
const MISSING: f64 = 2.0 * MINUTE;

/// What an owner's device has of one page: which version, and the records that came with it.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mirrored {
    pub rev: String,
    pub records: Vec<String>,
}
/// What this device remembers of it between starts.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Saved {
    /// How SpiceDB on the server knows the person signed in here. A tuner's invitation names them by it.
    pub person: String,
    /// The owner's side: what they typed, the invitation they took up, and where they and their tuner meet.
    pub typed: String,
    pub taken: Option<Invitation>,
    pub link: String,
    /// The pages the tuner made, as they are here.
    pub pages: BTreeMap<String, Mirrored>,
    /// Checks and wishes the server has, and those of their parts it has while they are on the way.
    pub sent: BTreeSet<String>,
    pub parts: BTreeSet<String>,
    /// The owner ended it, and the server still has to hear of it.
    pub leaving: bool,
    /// The tuner ended it.
    pub ended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Page,
    Letter,
}
impl Kind {
    fn path(self) -> &'static str {
        match self {
            Kind::Page => "pages",
            Kind::Letter => "letters",
        }
    }
}
/// What was asked, so that the answer can be understood.
#[derive(Clone, Debug, PartialEq)]
enum Ask {
    /// An owner takes up an invitation.
    Join,
    /// All links of a tuner.
    Links { from: String },
    List { link: String, kind: Kind, from: String },
    Read { link: String, kind: Kind, key: String, row: String },
    Put { link: String, kind: Kind, key: String, rev: String },
    Drop { link: String, kind: Kind, key: String, row: String },
    Cut { link: String },
}
/// A page or a letter on the server, without what is in it.
#[derive(Clone, Default, Debug, Deserialize)]
struct Row {
    id: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    rev: String,
    #[serde(default)]
    code: String,
    #[serde(default)]
    body: String,
}
#[derive(Deserialize)]
struct Rows {
    items: Vec<Row>,
    #[serde(default)]
    next: Option<String>,
}
/// What the server has for one link, as far as it was read since the app started.
#[derive(Default)]
struct Side {
    /// By key: the row, and the version.
    pages: Option<BTreeMap<String, (String, String)>>,
    letters: Option<BTreeMap<String, String>>,
    /// Bodies that were read and not taken in yet.
    bodies: BTreeMap<String, String>,
    /// Letters that were taken in, to be cleared away.
    done: BTreeSet<String>,
    /// Pages the server doesn't take, or whose file isn't on this device.
    skipped: HashSet<String>,
}

#[derive(Default)]
pub struct Portal {
    pub saved: Saved,
    asked: Option<(u64, f64, Ask)>,
    /// Rows of a list that has more pages of its own.
    listing: Vec<Row>,
    sides: BTreeMap<String, Side>,
    looked: Option<f64>,
    /// The pages each client should have, by client, and the edits they were worked out from.
    wanted: BTreeMap<String, BTreeMap<String, String>>,
    wanted_of: Option<(u64, u64)>,
    fails: i32,
    wait: f64,
    /// Since when the server says that it knows no such link.
    missing: Option<f64>,
    pub offline: bool,
    /// The server has no place where the two can meet.
    pub absent: bool,
    /// The server doesn't take the invitation.
    pub refused: bool,
    /// The records that came from the tuner.
    pub mirrored: HashSet<String>,
    /// Goes up with everything a screen may show of it.
    pub revision: u64,
}

/// What the tuner's app and the owner's look like to someone who starts for the first time.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Role {
    role: String,
}

impl Portal {
    pub fn restore(&mut self, r: &Record) {
        if r.key == "portal" {
            self.saved = read_record(&r.text).unwrap_or_default();
            self.remember();
        }
    }
    /// Notes which records came from the tuner.
    pub(super) fn remember(&mut self) {
        self.mirrored = self.saved.pages.values().flat_map(|p| p.records.iter().cloned()).collect();
        self.revision += 1;
    }
    /// Looks now, not when it is time.
    pub(crate) fn hurry(&mut self) {
        (self.looked, self.fails, self.wait) = (None, 0, 0.0);
        self.revision += 1;
    }
    fn later(&mut self, now: f64, pause: f64) {
        self.wait = now + (pause * f64::from(self.fails).exp2()).min(PATIENCE);
        self.fails = (self.fails + 1).min(20);
    }
    fn side(&mut self, link: &str) -> &mut Side {
        self.sides.entry(link.to_owned()).or_default()
    }
    /// What clears a link away: its letters, its pages, and then itself. The server leaves the rows of a deleted link where they are.
    fn clear(&mut self, link: &str) -> Ask {
        let l = link.to_owned();
        let side = self.side(link);
        let list = |kind| Ask::List { link: l.clone(), kind, from: String::new() };
        match (&side.letters, &side.pages) {
            (None, _) => list(Kind::Letter),
            (_, None) => list(Kind::Page),
            (Some(letters), Some(pages)) => {
                if let Some((key, row)) = letters.first_key_value() {
                    return Ask::Drop { link: l, kind: Kind::Letter, key: key.clone(), row: row.clone() };
                }
                match pages.first_key_value() {
                    Some((key, (row, _))) => Ask::Drop { link: l, kind: Kind::Page, key: key.clone(), row: row.clone() },
                    None => Ask::Cut { link: l },
                }
            }
        }
    }
}

/// Which page goes first: a visit's strikes before the visit, and what is only to be heard or looked at last.
fn turn(key: &str) -> u8 {
    match key.split('/').next() {
        Some("strikes") => 0,
        Some("home") => 1,
        _ => 2,
    }
}
/// A version that changes whenever the text does.
/// Whose app this is. The first start asks, and it is saved by its word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Whose {
    #[default]
    Unknown,
    Tuner,
    Owner,
}
impl Whose {
    fn from_word(word: &str) -> Option<Whose> {
        [Whose::Unknown, Whose::Tuner, Whose::Owner].into_iter().find(|w| w.word() == word)
    }
    pub(super) fn word(self) -> &'static str {
        match self {
            Whose::Unknown => "unknown",
            Whose::Tuner => "tuner",
            Whose::Owner => "owner",
        }
    }
    /// Whether this screen is one of their tabs.
    pub(crate) fn has(self, tab: Screen) -> bool {
        match tab.area() {
            Some(Area::Business | Area::Tuning) => self == Whose::Tuner,
            Some(Area::Owner) => self == Whose::Owner,
            Some(Area::Welcome) => self == Whose::Unknown,
            None => false,
        }
    }
    /// The tab their app opens with.
    pub(crate) fn start(self) -> Screen {
        match self {
            Whose::Unknown => Screen::Welcome,
            Whose::Tuner => Screen::Today,
            Whose::Owner => Screen::Home,
        }
    }
}

pub(super) fn rev(text: &str) -> String {
    sha256(text.as_bytes())[..10].iter().map(|b| format!("{b:02x}")).collect()
}

impl Core {
    // ---- whose app this is ----

    /// Whether anything was saved before, which only a tuner's app did until owners had a side of their own.
    pub(crate) fn restore_role(&mut self, records: &[Record]) {
        let said = records.iter().find(|r| r.key == "role").and_then(|r| read_record::<Role>(&r.text));
        self.whose = match said {
            Some(r) => Whose::from_word(&r.role).unwrap_or_default(),
            None if records.is_empty() => Whose::Unknown,
            None => Whose::Tuner,
        };
    }
    pub(crate) fn keep_role(&mut self) {
        self.store.save_record("role".into(), &Role { role: self.whose.word().into() }, Vec::new());
    }
    pub(crate) fn is_owner(&self) -> bool {
        self.whose == Whose::Owner
    }
    /// Nothing was done here yet that belongs to a tuner or to an owner.
    pub(super) fn can_change_role(&self) -> bool {
        self.store.is_blank() && !self.sync.is_signed_in() && self.portal.saved.taken.is_none()
    }
    pub(crate) fn choose_role(&mut self, role: &str) {
        let Some(role) = Whose::from_word(role).filter(|r| *r != Whose::Unknown && *r != self.whose) else { return };
        if self.whose != Whose::Unknown && !self.can_change_role() {
            return;
        }
        self.whose = role;
        self.keep_role();
        if self.store.is_blank() {
            let name = self.word(if role == Whose::Owner { crate::words::say::own_piano() } else { crate::words::say::piano_practice() });
            self.store.name_first(name);
        }
        self.desk_changed();
        self.effects.push(Effect::Close);
        self.show_tab(role.start());
    }

    // ---- what to ask next ----

    pub(super) fn save_portal(&mut self) {
        self.store.save_record("portal".into(), &self.portal.saved, Vec::new());
        self.portal.revision += 1;
    }
    /// Goes on with what is missing. `between_strikes`: nobody is playing, so there is time for slow work.
    pub(crate) fn portal_tick(&mut self, between_strikes: bool) {
        let now = self.now;
        if let Some(id) = self.portal.asked.as_ref().filter(|a| !(0.0..NO_ANSWER).contains(&(now - a.1))).map(|a| a.0) {
            self.portal_answered(id, None, &[]);
        }
        if let Some(person) = self.sync.token().and_then(person).filter(|p| *p != self.portal.saved.person) {
            self.portal.saved.person = person;
            self.save_portal();
            self.stale = true;
        }
        let mut busy = self.recording.is_running() || self.self_check.as_ref().is_some_and(|c| c.key().is_some());
        busy |= self.ear.mic_on && matches!(self.tab, Screen::Tune | Screen::Sweep);
        if !between_strikes || busy || now < self.portal.wait || self.portal.asked.is_some() || !self.sync.is_signed_in() {
            return;
        }
        let has_work = match self.whose {
            Whose::Owner => self.portal.saved.taken.is_some(),
            Whose::Tuner => !self.store.books.sharings.is_empty(),
            Whose::Unknown => false,
        };
        if !has_work {
            return;
        }
        let ask = if self.is_owner() { self.next_of_owner() } else { self.next_of_tuner() };
        let Some(ask) = ask else {
            self.portal.wait = now + SECOND; // nothing is missing, so there is no hurry to look again
            return;
        };
        let Some(token) = self.sync.token_now(now) else { return };
        let Some(request) = self.portal_request(&ask, &token) else { return };
        self.portal.asked = Some((request.id, now, ask));
        self.effects.push(Effect::Fetch(request));
    }
    fn has_just_looked(&self) -> bool {
        let waits = if self.is_owner() {
            self.portal.saved.pages.values().all(|p| p.rev.is_empty())
        } else {
            self.store.books.sharings.values().any(|s| s.link.is_empty() && self.now - s.invited < SOON)
        };
        let pause = if waits { LOOK_SOON } else { LOOK };
        self.portal.looked.is_some_and(|l| (0.0..pause).contains(&(self.now - l)))
    }
    fn next_of_owner(&mut self) -> Option<Ask> {
        let link = self.portal.saved.link.clone();
        if self.portal.saved.leaving {
            if link.is_empty() {
                self.left();
                return None;
            }
            return Some(self.portal.clear(&link));
        }
        if link.is_empty() {
            return (!self.portal.saved.ended && !self.portal.refused).then_some(Ask::Join);
        }
        if let Some(key) = self.unsent_letters().into_iter().next() {
            return Some(Ask::Put { link, kind: Kind::Letter, key, rev: String::new() });
        }
        if self.has_just_looked() {
            return None;
        }
        let Some(pages) = self.portal.side(&link).pages.clone() else {
            return Some(Ask::List { link, kind: Kind::Page, from: String::new() });
        };
        let known = &self.portal.saved.pages;
        let new = pages.iter().find(|(key, (_, rev))| known.get(*key).is_none_or(|p| p.rev != *rev) && !self.portal.sides[&link].bodies.contains_key(*key));
        if let Some((key, (row, _))) = new {
            return Some(Ask::Read { link, kind: Kind::Page, key: key.clone(), row: row.clone() });
        }
        // all of them at once, so that no visit shows up without its strikes
        let side = self.portal.side(&link);
        let bodies = std::mem::take(&mut side.bodies);
        side.pages = None;
        self.portal.looked = Some(self.now);
        self.take_pages(&pages, bodies);
        None
    }
    fn next_of_tuner(&mut self) -> Option<Ask> {
        if !self.has_just_looked() {
            return Some(Ask::Links { from: String::new() });
        }
        let sharings: Vec<(String, Sharing)> = self.store.books.sharings.iter().map(|(id, s)| (id.clone(), s.clone())).collect();
        for (client, s) in &sharings {
            if s.ended > 0.0 {
                if s.link.is_empty() {
                    self.store.remove::<Sharing>(client);
                    continue;
                }
                return Some(self.portal.clear(&s.link));
            }
            if s.link.is_empty() {
                continue;
            }
            let link = s.link.clone();
            let Some(letters) = self.portal.side(&link).letters.clone() else {
                return Some(Ask::List { link, kind: Kind::Letter, from: String::new() });
            };
            if let Some(ask) = self.next_letter(client, &link, &letters) {
                return Some(ask);
            }
        }
        if !self.may_publish() {
            return None;
        }
        let edits = (self.store.revision, self.store.books.revision);
        if self.portal.wanted_of != Some(edits) {
            self.portal.wanted_of = Some(edits);
            let shared = sharings.iter().filter(|(_, s)| !s.link.is_empty() && s.ended == 0.0);
            self.portal.wanted = shared.map(|(client, _)| (client.clone(), self.pages_for(client))).collect();
        }
        for (client, s) in sharings.iter().filter(|(_, s)| !s.link.is_empty() && s.ended == 0.0) {
            let Some(wanted) = self.portal.wanted.get(client).cloned() else { continue };
            let link = s.link.clone();
            let side = self.portal.side(&link);
            let Some(there) = &side.pages else { return Some(Ask::List { link, kind: Kind::Page, from: String::new() }) };
            // what must not be seen any more goes first
            if let Some((key, (row, _))) = there.iter().find(|(key, _)| !wanted.contains_key(*key)) {
                return Some(Ask::Drop { link: link.clone(), kind: Kind::Page, key: key.clone(), row: row.clone() });
            }
            let missing = wanted.iter().filter(|(key, rev)| !side.skipped.contains(*key) && there.get(*key).is_none_or(|p| p.1 != **rev)).min_by_key(|(key, _)| turn(key));
            if let Some((key, rev)) = missing {
                return Some(Ask::Put { link, kind: Kind::Page, key: key.clone(), rev: rev.clone() });
            }
        }
        None
    }
    /// Reads and takes in what an owner sent, and then clears it away. A check comes in parts, and counts once all of them are there.
    fn next_letter(&mut self, client: &str, link: &str, letters: &BTreeMap<String, String>) -> Option<Ask> {
        let read = |key: &String, row: &String| Ask::Read { link: link.to_owned(), kind: Kind::Letter, key: key.clone(), row: row.clone() };
        for (key, row) in letters {
            let side = self.portal.side(link);
            if side.done.contains(key) {
                return Some(Ask::Drop { link: link.to_owned(), kind: Kind::Letter, key: key.clone(), row: row.clone() });
            }
            let parts: Vec<&str> = key.split('/').collect();
            match parts[..] {
                ["wish", id] => {
                    let Some(body) = side.bodies.remove(key) else { return Some(read(key, row)) };
                    self.take_wish(client, id, &body);
                    self.portal.side(link).done.insert(key.clone());
                }
                // it came before, and only the clearing away was cut short
                ["check", visit, ..] if self.store.has_visit(visit) => drop(side.done.insert(key.clone())),
                ["check", visit] => {
                    let Some(head) = side.bodies.get(key) else { return Some(read(key, row)) };
                    let head = super::sharing::CheckHead::read(head);
                    let strikes: Vec<String> = head.strikes.iter().map(|s| format!("check/{visit}/{s}")).collect();
                    if !strikes.iter().all(|s| letters.contains_key(s)) {
                        continue; // the rest is on its way
                    }
                    if let Some(s) = strikes.iter().find(|s| !side.bodies.contains_key(*s)) {
                        return Some(read(s, &letters[s]));
                    }
                    let bodies: Vec<String> = strikes.iter().filter_map(|s| side.bodies.remove(s)).collect();
                    side.done.extend(strikes);
                    side.done.insert(key.clone());
                    self.take_check(client, &head.piano, &bodies);
                }
                _ => {}
            }
            if self.portal.side(link).done.contains(key) {
                return Some(Ask::Drop { link: link.to_owned(), kind: Kind::Letter, key: key.clone(), row: row.clone() });
            }
        }
        None
    }
    /// Pages are made of what all of the tuner's devices have, once it is in step.
    fn may_publish(&self) -> bool {
        self.sync.is_in_step() && self.store.unsent.is_empty() && self.now - self.store.edited > SETTLED && self.store.is_packed()
    }

    fn portal_request(&mut self, ask: &Ask, token: &str) -> Option<Request> {
        let at = format!("{}/portal/v1/links", server(self.sync.server())?);
        // words-ok below: servers know these by their names
        let mut headers = vec![("Authorization".to_owned(), format!("Bearer {token}")), ("Content-Type".to_owned(), "application/json".to_owned())];
        let more = |from: &String| if from.is_empty() { String::new() } else { format!("&cursor={}", escape(from)) };
        let (method, url, body) = match ask {
            Ask::Join => {
                let i = self.portal.saved.taken.as_ref()?;
                // the key makes a second try the same as the first
                headers.push(("Idempotency-Key".into(), format!("\"{}\"", i.code)));
                ("POST", at, json!({ "tuner": i.tuner, "code": i.code }).to_string())
            }
            Ask::Links { from } => ("GET", format!("{at}?pageSize=200{}", more(from)), String::new()),
            Ask::List { link, kind, from } => {
                let fields = if *kind == Kind::Page { "key,rev" } else { "key" };
                ("GET", format!("{at}/{link}/{}?pageSize=200&fields={fields}{}", kind.path(), more(from)), String::new())
            }
            Ask::Read { link, kind, row, .. } => ("GET", format!("{at}/{link}/{}/{row}", kind.path()), String::new()),
            Ask::Put { link, kind, key, rev } => {
                let body = if *kind == Kind::Letter { self.letter_body(key) } else { self.page_text(link, key) };
                let body = match body {
                    Found::Here(body) if body.len() <= TOO_LONG => body,
                    Found::Coming => return None, // the next tick asks again
                    _ => {
                        self.give_up(link, *kind, key);
                        return None;
                    }
                };
                let mut all = json!({ "key": key, "body": body });
                if *kind == Kind::Page {
                    all["rev"] = rev.as_str().into();
                }
                ("PUT", format!("{at}/{link}/{}", kind.path()), all.to_string())
            }
            Ask::Drop { link, kind, row, .. } => ("DELETE", format!("{at}/{link}/{}/{row}", kind.path()), String::new()),
            Ask::Cut { link } => ("DELETE", format!("{at}/{link}"), String::new()),
        };
        Some(Request { id: self.sync.take_id(), method: method.into(), url, headers, body: body.into_bytes() })
    }
    /// A page for the client who has this link. A sound or a photo is a file, which the device reads first.
    fn page_text(&mut self, link: &str, key: &str) -> Found<String> {
        if is_file(key) {
            return match self.store.file(key) {
                Found::Here(file) => Found::Here(file_page(key, &file)),
                Found::Coming => Found::Coming,
                Found::Missing => Found::Missing, // it is on another of the tuner's devices, which will put it there
            };
        }
        let client = self.store.books.sharings.iter().find(|(_, s)| s.link == link).map(|(id, _)| id.clone());
        client.and_then(|c| self.page_body(&c, key)).map_or(Found::Missing, Found::Here)
    }
    /// The server won't have it as it is, so it must not hold up the rest.
    fn give_up(&mut self, link: &str, kind: Kind, key: &str) {
        match kind {
            Kind::Page => drop(self.portal.side(link).skipped.insert(key.to_owned())),
            Kind::Letter => self.letter_sent(key),
        }
    }

    // ---- answers ----

    /// Whether the answer was for this line.
    pub(crate) fn portal_answered(&mut self, id: u64, status: Option<u16>, body: &[u8]) -> bool {
        let Some((_, _, ask)) = self.portal.asked.take_if(|a| a.0 == id) else { return false };
        let was = (self.portal.offline, self.portal.absent);
        if self.portal_read(&ask, status, body).is_some() {
            (self.portal.fails, self.portal.offline, self.portal.absent) = (0, false, false);
        } else {
            self.portal_failed(ask, status);
        }
        if was != (self.portal.offline, self.portal.absent) {
            self.portal.revision += 1;
        }
        self.stale = true;
        true
    }
    fn portal_failed(&mut self, ask: Ask, status: Option<u16>) {
        let now = self.now;
        self.portal.listing.clear();
        match (&ask, status) {
            (_, Some(401)) => {
                self.sync.spend_token();
                return self.portal.later(now, 0.5 * SECOND);
            }
            (Ask::Join, Some(400 | 403 | 404 | 422)) => {
                self.portal.refused = true;
                self.portal.revision += 1;
                return;
            }
            (Ask::Links { .. }, Some(403 | 404)) => {
                self.portal.absent = true;
                self.portal.looked = Some(now);
                return;
            }
            (Ask::Put { link, kind, key, .. }, Some(400 | 413 | 422)) => return self.give_up(link, *kind, key),
            // gone already, which is what was wanted
            (Ask::Drop { link, kind, key, .. }, Some(404)) => return self.forget_row(link, *kind, key),
            (Ask::Cut { .. }, Some(404)) => return self.cut(&ask),
            // the other side put something there meanwhile, and a link with rows under it stays
            (Ask::Cut { link }, Some(409 | 500)) => {
                self.portal.sides.remove(link);
                return self.portal.later(now, 5.0 * SECOND);
            }
            (Ask::Read { link, .. } | Ask::List { link, .. } | Ask::Put { link, .. }, Some(404)) => {
                let since = *self.portal.missing.get_or_insert(now);
                self.portal.sides.remove(link);
                if self.is_owner() && now - since > MISSING {
                    if self.portal.saved.leaving { self.left() } else { self.ended_by_tuner() }
                    return;
                }
                if !self.is_owner() {
                    self.portal.looked = None;
                }
                return self.portal.later(now, 0.5 * SECOND);
            }
            _ => {}
        }
        self.portal.offline = true;
        self.portal.later(now, 5.0 * SECOND);
    }
    /// Takes in a good answer. None when it isn't one.
    fn portal_read(&mut self, ask: &Ask, status: Option<u16>, body: &[u8]) -> Option<()> {
        match (ask, status?) {
            (Ask::Join, 200 | 201) => {
                let row: Row = serde_json::from_slice(body).ok()?;
                self.portal.saved.link = row.id;
                self.portal.missing = None;
                self.save_portal();
                self.effects.push(Effect::Close);
            }
            (Ask::Links { .. } | Ask::List { .. }, 200) => {
                let rows: Rows = serde_json::from_slice(body).ok()?;
                self.portal.listing.extend(rows.items);
                if let Some(next) = rows.next.filter(|n| !n.is_empty()) {
                    // the next part, at once
                    let ask = match ask {
                        Ask::List { link, kind, .. } => Ask::List { link: link.clone(), kind: *kind, from: next },
                        _ => Ask::Links { from: next },
                    };
                    let token = self.sync.token_now(self.now)?;
                    let request = self.portal_request(&ask, &token)?;
                    self.portal.asked = Some((request.id, self.now, ask));
                    self.effects.push(Effect::Fetch(request));
                    return Some(());
                }
                let rows = std::mem::take(&mut self.portal.listing);
                self.portal.missing = None;
                match ask {
                    Ask::List { link, kind: Kind::Page, .. } => self.portal.side(link).pages = Some(rows.into_iter().map(|r| (r.key, (r.id, r.rev))).collect()),
                    Ask::List { link, kind: Kind::Letter, .. } => self.portal.side(link).letters = Some(rows.into_iter().map(|r| (r.key, r.id)).collect()),
                    _ => self.take_links(rows.into_iter().map(|r| (r.id, r.code)).collect()),
                }
            }
            (Ask::Read { link, key, .. }, 200) => {
                let row: Row = serde_json::from_slice(body).ok()?;
                let side = self.portal.side(link);
                if let Some(page) = side.pages.as_mut().and_then(|p| p.get_mut(key)) {
                    page.1 = row.rev; // it may have changed since the list was read
                }
                side.bodies.insert(key.clone(), row.body);
            }
            (Ask::Put { link, kind, key, rev }, 200 | 201) => match kind {
                Kind::Letter => self.letter_sent(key),
                Kind::Page => {
                    let row: Row = serde_json::from_slice(body).ok()?;
                    if let Some(pages) = &mut self.portal.side(link).pages {
                        pages.insert(key.clone(), (row.id, rev.clone()));
                    }
                }
            },
            (Ask::Drop { link, kind, key, .. }, 200 | 202 | 204) => self.forget_row(link, *kind, key),
            (Ask::Cut { .. }, 200 | 202 | 204) => self.cut(ask),
            _ => return None,
        }
        Some(())
    }
    fn forget_row(&mut self, link: &str, kind: Kind, key: &str) {
        let side = self.portal.side(link);
        side.done.remove(key);
        match kind {
            Kind::Page => drop(side.pages.as_mut().and_then(|p| p.remove(key))),
            Kind::Letter => drop(side.letters.as_mut().and_then(|l| l.remove(key))),
        }
    }
    /// The server has forgotten the link.
    fn cut(&mut self, ask: &Ask) {
        let Ask::Cut { link } = ask else { return };
        self.portal.sides.remove(link);
        if self.is_owner() {
            return self.left();
        }
        if let Some(client) = self.store.books.sharings.iter().find(|(_, s)| s.link == *link).map(|(id, _)| id.clone()) {
            self.store.remove::<Sharing>(&client);
        }
    }
    /// The tuner's links as the server has them. One with a code this app gave out is the client who got it, and from then on the code is
    /// worth nothing. All others are left alone.
    fn take_links(&mut self, links: Vec<(String, String)>) {
        let now = self.now;
        self.portal.looked = Some(now);
        let sharings: Vec<(String, Sharing)> = self.store.books.sharings.iter().map(|(id, s)| (id.clone(), s.clone())).collect();
        for (client, s) in sharings {
            if s.link.is_empty() {
                let taken = links.iter().find(|(_, code)| !s.code.is_empty() && *code == s.code);
                if let Some((link, _)) = taken.filter(|_| s.ended == 0.0) {
                    self.store.change(&client, |s: &mut Sharing| (s.link, s.since) = (link.clone(), now));
                    self.took_up(&client);
                }
            } else if !links.iter().any(|(id, _)| *id == s.link) {
                self.portal.sides.remove(&s.link);
                if s.ended > 0.0 {
                    self.store.remove::<Sharing>(&client);
                } else {
                    self.store.change(&client, |s: &mut Sharing| *s = Sharing { left: now, changed: s.changed, ..Sharing::default() });
                }
            }
        }
        for side in self.portal.sides.values_mut() {
            side.letters = None;
            side.bodies.clear();
        }
    }
}

/// How SpiceDB on the server knows the person a token is for: who vouches for them, and what they are called there.
fn person(token: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Claims {
        iss: String,
        sub: String,
    }
    let claims = unweb64(token.split('.').nth(1)?)?;
    let claims: Claims = serde_json::from_slice(&claims).ok()?;
    Some(format!("{}|{}", web64(claims.iss.as_bytes()), web64(claims.sub.as_bytes())))
}
/// Base64 as it goes into an address.
pub(super) fn web64(bytes: &[u8]) -> String {
    crate::export::base64(bytes).replace('+', "-").replace('/', "_").replace('=', "")
}
pub(super) fn unweb64(text: &str) -> Option<Vec<u8>> {
    let whole = text.len().next_multiple_of(4);
    crate::export::from_base64(&format!("{:=<whole$}", text.replace('-', "+").replace('_', "/")))
}
