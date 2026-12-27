//! A tuner lets a client see their pianos in an app of their own: the invitation, and what the client sends back. What they see is made
//! in pages.rs, and how it gets there is in portal.rs.

use super::activity::About;
use super::books::{Client, Letter, Sharing};
use super::clients::Way;
use super::day::Day;
use super::portal::{unweb64, web64};
use crate::generated::{Icon, InboxState, Row, Screen, SharingState, Tone};
use crate::sign_in::server;
use crate::words::say;
use crate::{Core, Effect};
use serde::{Deserialize, Serialize};

/// The most letters of a message that are kept, and how long a name in an invitation may be.
const MOST_LETTERS: usize = 4000;
const LONGEST_NAME: usize = 120;
/// What an owner can ask for, and a check that came.
pub(super) const WISHES: [&str; 3] = ["tuning", "repair", "question"];
pub(super) const CHECK: &str = "check";
/// What stands before the invitation in its link.
const JOIN: &str = "#join=";

/// What an invitation says, and all an owner's app needs to know to find the tuner.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Invitation {
    /// Where both meet.
    #[serde(rename = "s")]
    pub server: String,
    /// The tuner, the way the server knows them.
    #[serde(rename = "t")]
    pub tuner: String,
    #[serde(rename = "c")]
    pub code: String,
    /// What the tuner's business is called.
    #[serde(rename = "n")]
    pub name: String,
}
impl Invitation {
    pub fn link(&self) -> String {
        format!("{}/{JOIN}{}", self.server, web64(&serde_json::to_vec(self).expect("plain data")))
    }
    /// The invitation in what someone pasted: its link, or a whole message with the link in it. It can come from anyone, so nothing in it
    /// is trusted but to be shown.
    pub fn read(typed: &str) -> Option<Invitation> {
        let text = typed.split_once(JOIN)?.1;
        let end = text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(text.len());
        let mut i: Invitation = serde_json::from_slice(&unweb64(&text[..end])?).ok()?;
        i.server = server(&i.server)?;
        i.name = i.name.chars().filter(|c| !c.is_control()).take(LONGEST_NAME).collect();
        let is_code = (32..=64).contains(&i.code.len()) && i.code.bytes().all(|b| b.is_ascii_alphanumeric());
        (is_code && (3..=250).contains(&i.tuner.len())).then_some(i)
    }
    /// `tuner.example.com`.
    pub fn host(&self) -> &str {
        self.server.split_once("://").map_or(self.server.as_str(), |s| s.1)
    }
}

/// The first part of a check from an owner: which piano it is of, and which strikes are in it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct CheckHead {
    pub piano: String,
    pub strikes: Vec<String>,
}
impl CheckHead {
    pub fn read(body: &str) -> CheckHead {
        let mut head: CheckHead = serde_json::from_str(body).unwrap_or_default();
        head.strikes.truncate(88);
        head
    }
}
/// A wish as an owner's app sends it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Wish {
    pub piano: String,
    pub what: String,
    pub text: String,
    pub day: Option<Day>,
    pub at: f64,
}

/// A word for a wish this app knows.
pub(super) fn known_wish(what: &str) -> &'static str {
    WISHES.into_iter().find(|w| *w == what).unwrap_or("question")
}

impl Core {
    fn sharing(&self, client: &str) -> Sharing {
        self.store.books.sharings.get(client).cloned().unwrap_or_default()
    }
    /// Whether the owner of this piano sees it in their own app, or is invited to.
    pub(super) fn is_shared(&self, piano: &str) -> bool {
        self.owner(piano).is_some_and(|(client, _)| {
            let s = self.sharing(client);
            s.ended == 0.0 && !(s.link.is_empty() && s.code.is_empty())
        })
    }
    fn invitation(&self, code: &str) -> Option<Invitation> {
        let person = &self.portal.saved.person;
        let shop = self.store.books.shop();
        (!person.is_empty() && self.sync.is_signed_in()).then(|| Some(Invitation { server: server(self.sync.server())?, tuner: person.clone(), code: code.into(), name: shop.name.trim().into() }))?
    }
    /// Hands the invitation to the device's own app for messages. The code is made with the first one, and stays good until someone takes
    /// it up.
    pub(crate) fn sharing_invite(&mut self, way: &str) {
        let client = self.desk.client.clone();
        let Some(way) = Way::from_id(way).filter(|w| matches!(w, Way::Text | Way::Email)) else { return };
        let Some(name) = self.store.get::<Client>(&client).map(|c| c.name.trim().to_owned()) else { return };
        let s = self.sharing(&client);
        if !s.link.is_empty() || s.ended > 0.0 {
            return;
        }
        let code = if s.code.is_empty() { self.sync.word() } else { s.code };
        let Some(link) = self.invitation(&code).map(|i| i.link()) else { return };
        let (subject, letter) = (self.word(say::share_subject()), self.word(say::share_letter(&name, &link)));
        if self.reach(&client, way, subject, letter) {
            let now = self.now;
            self.store.change(&client, |s: &mut Sharing| (s.code, s.invited, s.left) = (code, now, 0.0));
            self.log("shared", About { client: &client, ..About::default() });
            self.portal.hurry();
        }
    }
    pub(crate) fn sharing_ask_end(&mut self, ask: bool) {
        self.desk.ask_end = ask;
        self.desk_changed();
    }
    pub(crate) fn sharing_end(&mut self) {
        let client = self.desk.client.clone();
        self.sharing_end_with(&client);
        self.sharing_ask_end(false);
    }
    pub(super) fn sharing_end_with(&mut self, client: &str) {
        let now = self.now;
        if self.sharing(client).link.is_empty() {
            self.store.remove::<Sharing>(client); // nobody took it up yet
        } else {
            self.store.change(client, |s: &mut Sharing| s.ended = now);
        }
        self.portal.hurry();
    }
    /// A client took up the invitation.
    pub(super) fn took_up(&mut self, client: &str) {
        let name = self.store.get::<Client>(client).map_or(String::new(), |c| c.name.clone());
        self.notice = Some(say::share_took_up(&name));
        self.log("tookUp", About { client, ..About::default() });
    }

    // ---- what a client sent ----

    fn piano_of_client(&self, client: &str, piano: &str) -> Option<String> {
        self.pianos_of(client).into_iter().find(|p| p.id == piano).map(|p| p.id.clone())
    }
    pub(super) fn take_wish(&mut self, client: &str, id: &str, body: &str) {
        let is_id = (1..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric());
        // an id that is taken is this same letter once more, or somebody else's
        let Some(w) = serde_json::from_str::<Wish>(body).ok().filter(|_| is_id && self.store.get::<Letter>(id).is_none()) else { return };
        let letter = Letter {
            client: client.into(),
            piano: self.piano_of_client(client, &w.piano).unwrap_or_default(),
            what: known_wish(&w.what).into(),
            text: w.text.chars().take(MOST_LETTERS).collect(),
            day: w.day,
            at: if w.at > 0.0 { w.at.min(self.now) } else { self.now },
            ..Letter::default()
        };
        self.store.change(id, |l| *l = letter);
        let name = self.store.get::<Client>(client).map_or(String::new(), |c| c.name.clone());
        self.notice = Some(say::letter_wish(&name));
        self.stale = true;
    }
    /// A check, one strike in each part. It is filed under the piano it is of, as if the client had handed over the file.
    pub(super) fn take_check(&mut self, client: &str, piano: &str, parts: &[String]) {
        let Some(piano) = self.piano_of_client(client, piano) else { return };
        let mut parts = parts.iter().filter_map(|p| crate::self_check::read_file(p.as_bytes()));
        let Some((visit, mut strikes)) = parts.next() else { return };
        for (v, more) in parts {
            if v.id == visit.id {
                strikes.extend(more);
            }
        }
        let (id, at) = (visit.id.clone(), visit.began);
        self.keep_check(&piano, visit, strikes);
        self.store.change(&id, |l: &mut Letter| *l = Letter { client: client.into(), piano: piano.clone(), what: CHECK.into(), at, ..Letter::default() });
        let client = self.store.get::<Client>(client).map_or(String::new(), |c| c.name.clone());
        let piano = self.store.piano_by_id(&piano).map_or(String::new(), |p| p.name.clone());
        self.notice = Some(say::letter_check(&client, &piano));
        self.stale = true;
    }
    pub(crate) fn letter_open(&mut self, id: &str) {
        let Some(l) = self.store.get::<Letter>(id).cloned() else { return };
        if l.what != CHECK {
            self.desk.sent = id.to_owned();
            self.desk_changed();
            self.effects.push(Effect::Open(Screen::Letter));
            return;
        }
        // a check is looked at where a tuning is
        self.letter_is_done(id);
        self.effects.push(Effect::Close);
        if self.store.piano().id != l.piano {
            self.open_piano(&l.piano);
        }
        self.show_tab(Screen::Client);
        self.show_check(id);
    }
    fn letter_is_done(&mut self, id: &str) {
        let now = self.now;
        if self.store.get::<Letter>(id).is_some_and(|l| l.done == 0.0) {
            self.store.change(id, |l: &mut Letter| l.done = now);
        }
    }
    pub(crate) fn letter_done(&mut self) {
        let id = self.desk.sent.clone();
        self.letter_is_done(&id);
        self.effects.push(Effect::Back);
    }
    /// The day the tuner will come. The owner sees it, and for a tuning it is the piano's next one too.
    pub(crate) fn letter_day(&mut self, day: Option<Day>) {
        let id = self.desk.sent.clone();
        let Some(l) = self.store.get::<Letter>(&id).cloned() else { return };
        self.store.change(&id, |l: &mut Letter| l.agreed = day);
        if l.what == "tuning" && !l.piano.is_empty() {
            self.set_next(&l.piano, day);
        }
    }
    pub(crate) fn letter_answer(&mut self, way: &str) {
        let Some(l) = self.store.get::<Letter>(&self.desk.sent).cloned() else { return };
        let Some(way) = Way::from_id(way) else { return };
        let name = self.store.get::<Client>(&l.client).map_or(String::new(), |c| c.name.trim().to_owned());
        let text = self.word(l.agreed.map_or_else(|| say::letter_reply(&name), |d| say::letter_reply_day(&name, self.at(d))));
        let subject = self.word(say::share_subject());
        if self.reach(&l.client, way, subject, text) {
            self.log(if way == Way::Call { "called" } else { "wrote" }, About { client: &l.client, ..About::default() });
        }
    }

    // ---- what is shown ----

    pub(super) fn view_sharing(&self, s: &mut SharingState) {
        let id = &self.desk.client;
        let client = self.store.books.clients.get(id).cloned().unwrap_or_default();
        let name = client.name.trim();
        let is = self.sharing(id);
        let day = |at: f64| self.at(self.day_at(at));
        s.needs_account = !self.sync.is_signed_in();
        s.is_shared = is.ended == 0.0 && !(is.link.is_empty() && is.code.is_empty());
        let ready = !s.needs_account && !self.portal.absent && !self.portal.saved.person.is_empty();
        let (summary, status, tone) = match () {
            () if is.ended > 0.0 => (say::share_none(), say::share_status_ending(), Tone::Secondary),
            () if !is.link.is_empty() => (say::share_connected(), say::share_status_connected(name, day(is.since)), Tone::Good),
            () if s.needs_account => (say::share_none(), say::share_status_no_account(name), Tone::Plain),
            () if self.portal.absent => (say::share_none(), say::share_status_no_portal(), Tone::Near),
            () if !ready => (say::share_none(), say::share_status_connecting(), Tone::Near),
            () if !is.code.is_empty() => (say::share_invited(), say::share_status_invited(name, day(is.invited)), Tone::Plain),
            () if is.left > 0.0 => (say::share_none(), say::share_status_left(name), Tone::Near),
            () => (say::share_none(), say::share_status_none(name), Tone::Plain),
        };
        (s.summary, s.status, s.tone) = (self.word(summary), self.word(status), tone);
        s.ways = [(Way::Text, say::share_text(), &client.phone), (Way::Email, say::share_email(), &client.email)]
            .into_iter()
            .filter(|w| !w.2.trim().is_empty())
            .map(|(way, title, to)| Row { id: way.id().into(), title: self.word(title), detail: to.trim().into(), tone: Tone::Accent, ..Row::default() })
            .collect();
        s.can_invite = ready && is.link.is_empty() && is.ended == 0.0;
        s.no_ways = s.can_invite && s.ways.is_empty();
        s.can_invite &= !s.no_ways;
        let link = self.invitation(&is.code).filter(|_| ready && is.link.is_empty() && !is.code.is_empty()).map(|i| i.link());
        (s.has_link, s.link) = (link.is_some(), link.unwrap_or_default());
        s.ask_end = self.desk.ask_end;
    }
    fn letters(&self, which: impl Fn(&Letter) -> bool) -> Vec<(&String, &Letter)> {
        let mut all: Vec<(&String, &Letter)> = self.store.books.letters.iter().filter(|l| which(l.1)).collect();
        all.sort_by(|a, b| b.1.at.total_cmp(&a.1.at));
        all
    }
    pub(super) fn view_inbox(&self, s: &mut InboxState) {
        let title = |l: &Letter| self.word(if l.what == CHECK { say::letter_check_title() } else { say::wish_kind(known_wish(&l.what)) });
        let of_client = self.letters(|l| l.client == self.desk.client);
        s.of_client = of_client
            .into_iter()
            .map(|(id, l)| Row { id: id.clone(), title: title(l), detail: super::visits::beginning(l.text.trim()), trailing: self.word(self.near(l.at)), badge: if l.done == 0.0 { self.word(say::letter_new()) } else { String::new() }, ..Row::default() })
            .collect();
        s.has_of_client = !s.of_client.is_empty();
        let name = |l: &Letter| self.store.books.clients.get(&l.client).map_or(String::new(), |c| c.name.clone());
        let wishes = self.letters(|l| l.done == 0.0 && l.what != CHECK);
        s.wishes = wishes
            .into_iter()
            .map(|(id, l)| Row { id: id.clone(), title: name(l), detail: if l.text.trim().is_empty() { title(l) } else { super::visits::beginning(l.text.trim()) }, trailing: self.word(self.near(l.at)), ..Row::default() })
            .collect();
        s.has_wishes = !s.wishes.is_empty();

        let l = self.store.get::<Letter>(&self.desk.sent).cloned().unwrap_or_default();
        s.title = name(&l);
        let piano = self.store.piano_by_id(&l.piano).map_or("", |p| p.name.as_str());
        let asked = self.at(self.day_at(l.at));
        s.subtitle = self.word(if piano.is_empty() { say::wish_asked(asked) } else { say::letter_asked(asked, piano) });
        s.kind = title(&l);
        s.text = l.text.trim().to_owned();
        s.has_text = !s.text.is_empty();
        s.day = l.agreed.map_or(String::new(), String::from);
        s.day_text = self.word(l.day.map_or_else(say::letter_day_any, |d| say::letter_day_wanted(self.at(d))));
        s.ways = self.store.books.clients.get(&l.client).map_or(Vec::new(), |c| self.way_rows(c, false)).into_iter().filter(|w| w.id != Way::Map.id()).collect();
        s.is_open = l.done == 0.0;
    }
    /// The icon of a state, for the owner's side too.
    pub(super) fn icon_of(tone: Tone) -> Icon {
        match tone {
            Tone::Good => Icon::CheckMark,
            Tone::Near | Tone::Off => Icon::Tune,
            _ => Icon::Piano,
        }
    }
}
