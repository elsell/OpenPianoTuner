//! The owner's side: someone whose piano is tuned by somebody else. They see what their tuner's app shares with them (pages.rs), check
//! the piano themselves, and ask for a visit. All of it works without a connection, and what they send goes out by itself when there is
//! one.
//!
//! What came from the tuner is kept as the same records the tuner has, so everything the app can do with a visit or an invoice works on
//! them too.

use super::books::{Client, Invoice, Letter, Shop};
use super::clients::Way;
use super::day::Day;
use super::pages::records;
use super::portal::{Mirrored, Saved, Whose};
use super::sharing::{CHECK, CheckHead, Invitation, Wish, known_wish};
use crate::generated::{Choice, JoinState, MineState, Row, Screen, Tone, WishState};
use crate::sounds::Found;
use crate::store::{Piano, Visit};
use crate::words::{Say, say};
use crate::{Contact, Core, Cover, Effect, File};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

/// Cents a key may be off before an owner reads that it has drifted, and before it is out of tune. Few people hear less than 3 cents
/// between a piano's own keys, and nearly everyone hears 8.
const DRIFTED: f64 = 3.0;
const OUT: f64 = 8.0;
/// Visits shown on the first page.
const NEWS: usize = 2;

/// What the owner has typed so far, and what they look at.
#[derive(Default)]
pub struct Own {
    kind: String,
    day: Option<Day>,
    text: String,
    ask_leave: bool,
    /// They tapped Connect.
    joining: bool,
}

impl Core {
    // ---- what the tuner shares ----

    fn is_mirrored(&self, record: &str) -> bool {
        self.portal.mirrored.contains(record)
    }
    /// Takes in the pages that are new, and lets go of what isn't on any page now.
    pub(super) fn take_pages(&mut self, pages: &BTreeMap<String, (String, String)>, bodies: BTreeMap<String, String>) {
        let old = std::mem::take(&mut self.portal.saved.pages);
        if bodies.is_empty() && old.keys().eq(pages.keys()) {
            self.portal.saved.pages = old;
            return;
        }
        let before = self.portal.mirrored.clone();
        let mut new = Vec::new();
        for (key, (_, rev)) in pages {
            let page = match bodies.get(key) {
                Some(body) => {
                    let all = records(body);
                    let page = Mirrored { rev: rev.clone(), records: all.iter().map(|r| r.0.clone()).collect() };
                    new.extend(all);
                    page
                }
                None => match old.get(key) {
                    Some(page) => page.clone(),
                    None => continue,
                },
            };
            self.portal.saved.pages.insert(key.clone(), page);
        }
        self.portal.remember();
        let gone = before.into_iter().filter(|r| !self.portal.mirrored.contains(r)).collect();
        let playing = self.store.piano().id.clone();
        self.store.mirror(new, gone);
        self.first_piano_gives_way();
        self.save_portal();
        if self.store.piano().id != playing {
            self.client.visit.clear();
        }
        self.client.revision += 1;
        self.visit_changed();
        self.desk_all_again();
    }
    /// Once the tuner's piano is here, the checks made before belong to it, if there is no doubt which one it is.
    fn first_piano_gives_way(&mut self) {
        let (shared, own): (Vec<&Piano>, Vec<&Piano>) = self.store.pianos.iter().partition(|p| self.is_mirrored(&format!("piano/{}", p.id)));
        let Some(to) = shared.first().map(|p| p.id.clone()) else { return };
        let gives_way = |p: &&&Piano| shared.len() == 1 || !p.visits.iter().any(|v| v.check);
        for from in own.iter().filter(gives_way).map(|p| p.id.clone()).collect::<Vec<_>>() {
            self.store.give_way(&from, &to);
        }
    }

    // ---- connecting ----

    /// Someone opened the link their tuner sent. On a tuner's own device it means nothing.
    pub(crate) fn join_open(&mut self, link: String) {
        if self.whose == Whose::Unknown {
            self.choose_role(Whose::Owner.word());
        }
        if self.is_owner() && self.portal.saved.link.is_empty() {
            self.join_set_link(link);
            self.effects.push(Effect::Open(Screen::Join));
        }
    }
    pub(crate) fn join_set_link(&mut self, typed: String) {
        self.portal.saved.typed = typed;
        (self.own.joining, self.portal.refused) = (false, false);
        self.save_portal();
    }
    /// Takes up the invitation. It needs the person to sign in where their tuner's app keeps things.
    pub(crate) fn join_go(&mut self) {
        let typed = Invitation::read(&self.portal.saved.typed);
        if let Some(new) = typed.filter(|t| self.portal.saved.link.is_empty() && self.portal.saved.taken.as_ref() != Some(t)) {
            if self.sync.server() != new.server {
                self.sync.forget_server(&mut self.store);
                self.set_server(new.server.clone());
            }
            self.portal.saved.taken = Some(new);
        }
        if self.portal.saved.taken.is_none() {
            return;
        }
        (self.portal.saved.ended, self.portal.saved.leaving, self.portal.refused, self.own.joining) = (false, false, false, true);
        self.save_portal();
        self.portal.hurry();
        self.sign_in();
    }
    pub(crate) fn join_ask_leave(&mut self, ask: bool) {
        self.own.ask_leave = ask;
        self.desk_changed();
    }
    pub(crate) fn join_leave(&mut self) {
        self.own.ask_leave = false;
        self.portal.saved.leaving = true;
        self.save_portal();
        self.portal.hurry();
    }
    /// The server has let go of the link too. What came from the tuner stays until another one shares something.
    pub(super) fn left(&mut self) {
        self.forget_link();
        self.portal.saved.ended = false;
        self.portal.saved.taken = None;
        self.portal.saved.typed.clear();
        self.save_portal();
        self.sign_out();
    }
    pub(super) fn ended_by_tuner(&mut self) {
        self.forget_link();
        self.portal.saved.ended = true;
        self.save_portal();
    }
    fn forget_link(&mut self) {
        let s = &mut self.portal.saved;
        // the next tuner's pages all count as new
        s.pages.values_mut().for_each(|p| p.rev.clear());
        *s = Saved { pages: std::mem::take(&mut s.pages), person: std::mem::take(&mut s.person), taken: s.taken.take(), typed: std::mem::take(&mut s.typed), ..Saved::default() };
        self.own.joining = false;
    }

    // ---- what goes to the tuner ----

    /// Checks and wishes the server hasn't got yet, part by part, oldest first. A check ends with its first part, which says that all others are there.
    pub(super) fn unsent_letters(&self) -> Vec<String> {
        let saved = &self.portal.saved;
        let mut all = Vec::new();
        for v in self.unsent_checks() {
            let part = |id: &str| format!("check/{}/{id}", v.id);
            all.extend(self.store.in_visit(&v.id).map(|s| part(&s.id)).filter(|p| !saved.parts.contains(p)));
            all.push(format!("check/{}", v.id));
        }
        all.extend(self.store.books.letters.iter().filter(|(id, l)| l.what != CHECK && !self.is_mirrored(&format!("letter/{id}"))).map(|(id, _)| format!("wish/{id}")).filter(|w| !saved.sent.contains(w)));
        all
    }
    fn unsent_checks(&self) -> Vec<&Visit> {
        let running = self.self_check.as_ref().filter(|c| c.key().is_some()).map(|c| c.visit());
        let pianos = self.store.pianos.iter().filter(|p| self.is_mirrored(&format!("piano/{}", p.id)));
        let checks = pianos.flat_map(|p| p.visits.iter()).filter(|v| v.check && running != Some(v.id.as_str()) && self.is_own_check(v));
        let whole = |v: &&Visit| self.store.in_visit(&v.id).next().is_some() && self.store.in_visit(&v.id).all(|s| s.settled);
        checks.filter(|v| !self.portal.saved.sent.contains(&format!("check/{}", v.id))).filter(whole).collect()
    }
    /// It was made here, and the tuner's app hasn't got it yet.
    fn is_own_check(&self, visit: &Visit) -> bool {
        visit.check && !self.is_mirrored(&format!("visit/{}", visit.id))
    }
    pub(super) fn letter_body(&mut self, key: &str) -> Found<String> {
        let parts: Vec<&str> = key.split('/').collect();
        let sound = match parts[..] {
            ["check", _, strike] => match self.store.sound(strike) {
                Found::Here(sound) => Some(sound),
                Found::Coming => return Found::Coming,
                Found::Missing => None,
            },
            _ => None,
        };
        self.letter_text(&parts, sound.as_deref()).map_or(Found::Missing, Found::Here)
    }
    fn letter_text(&self, parts: &[&str], sound: Option<&[u8]>) -> Option<String> {
        let visit = |id: &str| self.store.pianos.iter().find_map(|p| Some((p, p.visit_by_id(id)?)));
        match parts[..] {
            ["check", id] => {
                let strikes = self.store.in_visit(id).map(|s| s.id.clone()).collect();
                Some(json!(CheckHead { piano: visit(id)?.0.id.clone(), strikes }).to_string())
            }
            ["check", id, strike] => Some(Core::check_part(visit(id)?.1, self.store.strike(strike)?, sound)),
            ["wish", id] => {
                let l = self.store.get::<Letter>(id)?;
                Some(json!(Wish { piano: l.piano.clone(), what: l.what.clone(), text: l.text.clone(), day: l.day, at: l.at }).to_string())
            }
            _ => None,
        }
    }
    /// The server has it, or never will.
    pub(super) fn letter_sent(&mut self, key: &str) {
        let s = &mut self.portal.saved;
        if key.split('/').count() > 2 {
            s.parts.insert(key.to_owned());
        } else {
            s.parts.retain(|p| !p.starts_with(key));
            s.sent.insert(key.to_owned());
        }
        self.save_portal();
        self.desk_changed();
    }
    pub(crate) fn wish_kind(&mut self, kind: String) {
        self.own.kind = kind;
        self.desk_changed();
    }
    pub(crate) fn wish_day(&mut self, day: Option<Day>) {
        self.own.day = day;
        self.desk_changed();
    }
    pub(crate) fn wish_text(&mut self, text: String) {
        self.own.text = text;
        self.desk_changed();
    }
    pub(crate) fn wish_send(&mut self) {
        let own = std::mem::take(&mut self.own);
        let what = if own.kind.is_empty() { "tuning" } else { known_wish(&own.kind) };
        let letter = Letter { piano: self.store.piano().id.clone(), what: what.into(), text: own.text.trim().into(), day: own.day, at: self.now, ..Letter::default() };
        let id = self.store.new_id();
        self.store.change(&id, |l| *l = letter);
        self.portal.hurry();
        self.effects.push(Effect::Close);
    }

    // ---- what the owner does here ----

    pub(crate) fn mine_piano(&mut self, id: &str) {
        self.open_piano(id);
        self.desk_changed();
    }
    pub(crate) fn mine_visit(&mut self, id: &str) {
        self.desk.visit = id.to_owned();
        self.client.visit = id.to_owned();
        self.client.heard = None;
        self.client.revision += 1;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::OwnVisit));
    }
    pub(crate) fn mine_photo(&mut self, id: &str) {
        self.desk.photo = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::OwnPhoto));
    }
    pub(crate) fn mine_invoice(&mut self, id: &str) {
        self.desk.invoice = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::OwnInvoice));
    }
    pub(crate) fn mine_pdf(&mut self) {
        let id = self.desk.invoice.clone();
        let Some(i) = self.store.get::<Invoice>(&id).cloned() else { return };
        let name = format!("{}.pdf", self.word(say::invoice_file(&i.number, &i.to)).replace(['/', '\\', ':'], "-"));
        let data = self.print(&id, &i);
        self.effects.push(Effect::Share { files: vec![File { name, data }], cover: Cover::default() });
    }
    /// Venmo with what is left of this invoice, if their tuner takes it.
    fn own_venmo(&self) -> Option<String> {
        let i = self.store.get::<Invoice>(&self.desk.invoice)?;
        let sums = self.sums(&self.desk.invoice, i);
        self.stands(i, &sums).is_open().then(|| self.venmo_link(i, sums.left())).flatten()
    }
    pub(crate) fn mine_venmo(&mut self) {
        if let Some(to) = self.own_venmo() {
            self.effects.push(Effect::Reach(Contact::Web { to }));
        }
    }
    pub(crate) fn mine_reach(&mut self, way: &str) {
        let Some(way) = Way::from_id(way) else { return };
        if let Some(contact) = way.contact(&self.tuner(), String::new(), String::new()) {
            self.effects.push(Effect::Reach(contact));
        }
    }
    /// What the difference is shown of: the last tuning.
    pub(crate) fn mine_hear(&mut self) {
        let shown = self.store.piano().visit_by_id(&self.client.visit).is_some_and(|v| self.is_tuning(v));
        if let Some(id) = self.last_tuning().map(|v| v.id.clone()).filter(|_| !shown) {
            self.client.visit = id;
            self.client.revision += 1;
        }
    }

    // ---- what is shown ----

    /// How to reach the tuner.
    fn tuner(&self) -> Client {
        let Shop { name, phone, email, address, .. } = self.store.books.shop();
        Client { name, phone, email, address, ..Client::default() }
    }
    fn tuner_name(&self) -> String {
        let taken = || self.portal.saved.taken.as_ref().map(|i| i.name.clone()).unwrap_or_default();
        let named = |n: String| Some(n.trim().to_owned()).filter(|n| !n.is_empty());
        named(self.store.books.shop().name).or_else(|| named(taken())).unwrap_or_else(|| self.word(say::own_tuner()))
    }
    fn last_tuning(&self) -> Option<&Visit> {
        self.store.piano().visits.iter().rfind(|v| self.is_tuning(v))
    }
    /// Keys in tune, keys checked, and how far they are off on average. None without a strike.
    fn check_result(&self, visit: &Visit) -> Option<(usize, usize, f64)> {
        let keys = self.compared(&visit.id);
        let near = keys.iter().filter(|k| k.off.abs() < DRIFTED).count();
        let mean = keys.iter().map(|k| k.off.abs()).sum::<f64>() / keys.len() as f64;
        (!keys.is_empty()).then_some((near, keys.len(), mean))
    }
    fn ago(&self, day: Day) -> Say {
        let days = self.today().since(day).max(0) as usize;
        match days {
            0 => say::own_ago("today", 0),
            1 => say::own_ago("yesterday", 1),
            2..=60 => say::own_ago("days", days),
            61..=729 => say::own_ago("months", (days as f64 / 30.44).round() as usize),
            _ => say::own_ago("years", (days as f64 / 365.25).round() as usize),
        }
    }
    /// Visits worth a line, newest first: tunings, checks, and those the tuner left something at.
    fn own_visits(&self) -> Vec<&Visit> {
        let b = &self.store.books;
        let has_more = |v: &Visit| b.services.get(&v.id).is_some_and(|s| !s.told.trim().is_empty()) || b.photos.values().any(|p| p.visit == v.id) || b.invoices.values().any(|i| i.visit == v.id);
        self.store.piano().visits.iter().rev().filter(|v| if v.check { self.struck(&v.id).keys() > 0 } else { self.is_tuning(v) || has_more(v) }).collect()
    }
    fn own_visit_row(&self, v: &Visit) -> Row {
        let told = self.store.books.services.get(&v.id).map_or("", |s| s.told.trim());
        let detail = match self.check_result(v).filter(|_| v.check) {
            Some((near, of, _)) => self.word(say::own_check_line(near, of)),
            None => super::visits::beginning(told),
        };
        let badge = if v.check { say::own_check_badge() } else if self.is_tuning(v) { say::visit_tuned_badge() } else { Say::Nothing };
        Row { id: v.id.clone(), title: self.word(Say::Date(self.at(self.day_of(v)))), detail, badge: self.word(badge), ..Row::default() }
    }
    fn own_state(&self, connected: bool) -> (&'static str, Say, Tone) {
        let piano = self.store.piano();
        let tuned = self.last_tuning();
        let check = piano.visits.iter().rfind(|v| v.check && self.struck(&v.id).keys() > 0).filter(|v| tuned.is_none_or(|t| self.day_of(t) < self.day_of(v) || t.began < v.began));
        if let Some(((near, of, off), v)) = check.and_then(|v| Some((self.check_result(v)?, v))) {
            let (how, tone) = match off {
                OUT.. => ("off", Tone::Off),
                ..DRIFTED if 3 * near >= 2 * of => ("good", Tone::Good),
                _ => ("drifted", Tone::Near),
            };
            return (how, say::own_state_checked(self.at(self.day_of(v)), near, of), tone);
        }
        match (self.last_tuned(piano), self.next_due(piano)) {
            (Some(l), Some(d)) if d <= self.today() => ("due", say::own_state_tuned(self.at(l)), Tone::Near),
            (Some(l), _) => ("good", say::own_state_tuned(self.at(l)), Tone::Good),
            _ => ("unknown", if connected { say::own_state_unknown() } else { say::own_state_apart() }, Tone::Accent),
        }
    }
    pub(super) fn view_mine(&self, s: &mut MineState) {
        let piano = self.store.piano();
        let saved = &self.portal.saved;
        let tuner = self.tuner_name();
        s.connected = !saved.link.is_empty() && !saved.leaving;
        s.apart = !s.connected;
        s.title = piano.name.clone();
        s.subtitle = if s.connected { self.word(say::own_looked_after(&tuner)) } else { String::new() };
        s.piano = piano.id.clone();
        let mut pianos: Vec<&Piano> = self.store.pianos.iter().collect();
        pianos.sort_by_cached_key(|p| super::by_name(&p.name));
        s.pianos = pianos.iter().map(|p| Choice { id: p.id.clone(), title: p.name.clone(), detail: String::new() }).collect();
        s.many = pianos.len() > 1;

        let (how, line, tone) = self.own_state(s.connected);
        (s.headline, s.line, s.tone) = (self.word(say::own_state(how)), self.word(line), tone);
        s.icon = Core::icon_of(tone);
        let checked = piano.visits.iter().rfind(|v| v.check && self.struck(&v.id).keys() > 0);
        s.check_detail = self.word(checked.map_or_else(say::own_check_detail, |v| say::own_check_last(self.at(self.day_of(v)))));
        s.ask_detail = self.word(say::own_ask_detail());
        s.hear_detail = self.word(say::own_hear_detail());
        s.can_hear = self.last_tuning().is_some_and(|v| self.difference(&v.id).has_after);

        let contact = self.tuner();
        s.can_call = !contact.phone.trim().is_empty();
        s.call_detail = contact.phone.trim().to_owned();
        s.tuner = tuner.clone();
        s.ways = self.way_rows(&contact, false);

        let signed_out = !self.sync.is_signed_in() && !self.sync.is_signing_in();
        let waits = !self.unsent_letters().is_empty();
        s.signed_out = s.connected && signed_out;
        s.has_waiting = s.connected && !signed_out && waits;
        s.waiting = self.word(if self.portal.offline { say::own_waiting(&tuner) } else { say::own_sending(&tuner) });

        let last = self.last_tuned(piano);
        s.last_tuned = last.map_or(String::new(), |d| self.word(self.near_day(d)));
        s.last_detail = last.map_or(String::new(), |d| self.word(self.ago(d)));
        // a day they agreed on for anything comes before the next tuning
        let agreed = self.store.books.letters.values().filter(|l| l.piano == piano.id && l.done == 0.0).filter_map(|l| l.agreed).filter(|d| *d >= self.today()).min();
        let next = agreed.into_iter().chain(self.next_due(piano)).min();
        let card = self.card(&piano.id);
        s.next = next.map_or(String::new(), |d| self.word(self.near_day(d)));
        s.next_detail = self.word(match (next, self.next_set(piano, &card)) {
            (None, _) => say::own_next_none(),
            _ if next == agreed => say::own_next_agreed(),
            (_, Some(_)) => say::own_next_agreed(),
            _ => say::every_months(card.every.unwrap_or(self.store.books.shop().every) as usize),
        });

        let visits = self.own_visits();
        s.visits = visits.iter().map(|v| self.own_visit_row(v)).collect();
        s.news = visits.iter().filter(|v| !v.check).take(NEWS).map(|v| self.own_visit_row(v)).collect();
        s.has_news = !s.news.is_empty();
        let invoices = self.invoices(|_| true);
        s.to_pay = invoices.iter().filter(|(_, _, stands)| stands.is_open()).map(|(id, i, _)| self.invoice_row(id, i, false)).collect();
        s.has_to_pay = !s.to_pay.is_empty();
        s.invoices = invoices.iter().map(|(id, i, _)| self.invoice_row(id, i, false)).collect();
        s.how_to_pay = self.store.books.shop().how_to_pay.trim().to_owned();
        s.has_how_to_pay = !s.how_to_pay.is_empty();
        s.can_venmo = self.own_venmo().is_some();
        s.venmo_why = self.word(say::own_venmo_why(if self.store.books.shop().venmo_business { "business" } else { "personal" }));

        let (_, v) = self.visit_on_desk();
        let date = self.at(self.day_of(v));
        s.is_check = v.check;
        s.visit_title = self.word(if v.check { say::own_visit_checked(date) } else if self.is_tuning(v) { say::own_visit_tuned(date) } else { Say::Date(date) });
        s.told = self.store.books.services.get(&v.id).map_or(String::new(), |s| s.told.trim().to_owned());
        s.has_told = !s.told.is_empty();
        s.visit_heard = !v.check && self.is_tuning(v) && self.store.in_visit(&v.id).next().is_some();
        s.photos = self.photo_rows(|p| p.visit == v.id, true);
        s.has_photos = !s.photos.is_empty();
        s.invoice = invoices.iter().filter(|(_, i, _)| i.visit == v.id).map(|(id, i, _)| self.invoice_row(id, i, false)).collect();
        s.has_invoice = !s.invoice.is_empty();
        s.results = if v.check { self.compared_rows(&v.id) } else { Vec::new() };
        s.sent_line = self.word(if !s.connected {
            say::own_check_kept()
        } else if self.is_own_check(v) && !saved.sent.contains(&format!("check/{}", v.id)) {
            say::own_check_waiting(&tuner)
        } else {
            say::own_check_sent(&tuner)
        });
    }
    pub(super) fn view_wish(&self, s: &mut WishState) {
        s.kind = if self.own.kind.is_empty() { "tuning".into() } else { self.own.kind.clone() };
        s.day = self.own.day.map_or(String::new(), String::from);
        s.text = self.own.text.clone();
        let mut all: Vec<(&String, &Letter)> = self.store.books.letters.iter().filter(|(_, l)| l.what != CHECK).collect();
        all.sort_by(|a, b| b.1.at.total_cmp(&a.1.at));
        let sent: &BTreeSet<String> = &self.portal.saved.sent;
        s.sent = all
            .into_iter()
            .map(|(id, l)| {
                let (state, tone) = match () {
                    () if l.agreed.is_some() => (say::wish_planned(l.agreed.map_or(0.0, |d| self.at(d))), Tone::Good),
                    () if self.is_mirrored(&format!("letter/{id}")) => (say::wish_seen(), Tone::Good),
                    () if sent.contains(&format!("wish/{id}")) => (say::wish_sent(), Tone::Plain),
                    () => (say::wish_waiting(), Tone::Near),
                };
                Row { id: id.clone(), title: self.word(say::wish_kind(known_wish(&l.what))), detail: self.word(say::wish_asked(self.at(self.day_at(l.at)))), trailing: self.word(state), tone, ..Row::default() }
            })
            .collect();
        s.has_sent = !s.sent.is_empty();
    }
    pub(super) fn view_join(&self, s: &mut JoinState) {
        let saved = &self.portal.saved;
        let tuner = self.tuner_name();
        let typed = Invitation::read(&saved.typed);
        s.link.clone_from(&saved.typed);
        let (failed, _) = self.sync.sign_in_trouble();
        let connecting = self.own.joining && !failed && !self.portal.refused && saved.taken.is_some() && (self.sync.is_signing_in() || self.sync.is_signed_in());
        let connected = !saved.link.is_empty() && !saved.leaving;
        s.can_join = !connected && !connecting && typed.is_some();
        s.title = if connected { tuner.clone() } else { self.word(say::join_none()) };
        let (line, tone) = match () {
            () if connected && !self.sync.is_signed_in() => (say::own_sign_in(&tuner), Tone::Near),
            () if connected && saved.pages.is_empty() => (say::join_waiting_for_pages(&tuner), Tone::Secondary),
            () if connected => (say::join_connected(&tuner), Tone::Secondary),
            () if self.portal.refused => (say::join_refused(), Tone::Near),
            () if self.own.joining && failed => (say::account_failed(), Tone::Near),
            () if connecting => (say::join_connecting(), Tone::Secondary),
            () if saved.ended => (say::join_ended(&tuner), Tone::Near),
            () => match typed {
                Some(i) => (say::join_from(if i.name.trim().is_empty() { &tuner } else { &i.name }, i.host()), Tone::Good),
                None if saved.typed.trim().is_empty() => (say::join_paste(), Tone::Secondary),
                None => (say::join_no_invitation(), Tone::Near),
            },
        };
        (s.status, s.tone) = (self.word(line), tone);
        s.ask_leave = self.own.ask_leave;
    }
    /// What becomes of a check once it is done, on its own page.
    pub(crate) fn self_check_goes(&self) -> Option<Say> {
        if !self.is_owner() {
            return None;
        }
        let connected = !self.portal.saved.link.is_empty() && !self.portal.saved.leaving;
        let Some(visit) = self.self_check.as_ref().map(|c| c.visit()).filter(|_| connected) else { return Some(say::own_check_kept()) };
        let tuner = self.tuner_name();
        Some(match () {
            () if self.portal.saved.sent.contains(&format!("check/{visit}")) => say::own_check_sent(&tuner),
            () if self.portal.offline => say::own_waiting(&tuner),
            () => say::own_sending(&tuner),
        })
    }
}

