//! What was done, newest first. Visits and tunings are read from the strikes, and payments from their own records; the rest is written down when it happens.

use super::books::Entry;
use super::money::{Currency, by_code};
use crate::generated::{ActivityState, Row, Screen};
use crate::{Core, Effect};
use crate::words::{Say, say};

/// The same thing done again within this time is still the same one: a name being typed is one change.
const SAME: f64 = 10.0 * 60_000.0;
/// What a line is about, before its id: a visit from a list has the same id as what was paid for it.
const VISIT: &str = "visit";
const PAYMENT: &str = "payment";
const ENTRY: &str = "entry";
/// Most lines shown.
const MOST: usize = 300;

/// What an entry is about.
#[derive(Clone, Copy, Default)]
pub struct About<'a> {
    pub client: &'a str,
    pub piano: &'a str,
    pub visit: &'a str,
    pub money: Option<(i64, &'static Currency)>,
}

impl Core {
    pub(crate) fn activity_of_all(&mut self) {
        self.desk.of_client = false;
        self.desk_changed();
    }
    pub(crate) fn activity_of_client(&mut self) {
        self.desk.of_client = true;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Activity));
    }
    /// What a line is about: the visit, the payment, or whoever something was done for. Nothing when that is gone.
    pub(crate) fn activity_open(&mut self, line: &str) {
        match line.split_once('/') {
            Some((VISIT, id)) => self.service_open(id),
            Some((PAYMENT, id)) => self.payment_open(id),
            Some((_, id)) => {
                let Some(e) = self.store.get::<Entry>(id).cloned() else { return };
                let is_known = |client: &str| self.store.books.clients.contains_key(client);
                if e.what == super::past::BROUGHT_IN {
                    self.effects.push(Effect::Open(Screen::PastWork));
                } else if self.store.pianos.iter().any(|p| p.visits.iter().any(|v| v.id == e.visit)) {
                    self.service_open(&e.visit);
                } else if is_known(&e.client) {
                    self.client_open(&e.client);
                } else if self.store.piano_by_id(&e.piano).is_some() {
                    self.card_open(&e.piano);
                }
            }
            None => {}
        }
    }
    /// Writes down that something was done.
    pub(super) fn log(&mut self, what: &str, about: About) {
        let same = |e: &Entry| (e.client.as_str(), e.piano.as_str(), e.visit.as_str()) == (about.client, about.piano, about.visit) && self.now - e.at < SAME;
        // a client's details filled in right after adding them are part of adding them
        let part_of = |e: &Entry| e.what == what || what == "clientChanged" && e.what == "clientAdded" || what == "pianoChanged" && e.what == "pianoAdded";
        // each payment and each invoice is one of its own
        if about.money.is_none() && self.store.books.entries.values().any(|e| same(e) && part_of(e)) {
            return;
        }
        let entry = Entry { at: self.now, what: what.into(), client: about.client.into(), piano: about.piano.into(), visit: about.visit.into(), amount: about.money.map_or(0, |m| m.0), currency: about.money.map_or(String::new(), |m| m.1.code.into()), ..Entry::default() };
        let id = self.store.new_id();
        self.store.change(&id, |e| *e = entry);
    }
    fn did(&self, e: &Entry) -> Option<Say> {
        let client = || self.store.books.clients.get(&e.client).map_or_else(|| self.word(say::someone_deleted()), |c| c.name.clone());
        let piano = || self.store.piano_by_id(&e.piano).map_or_else(String::new, |p| p.name.clone());
        Some(match e.what.as_str() {
            "clientAdded" => say::did_client_added(&client()),
            "clientChanged" => say::did_client_changed(&client()),
            "clientDeleted" => say::did_client_deleted(),
            "pianoAdded" => say::did_piano_added(&piano()),
            "pianoFiled" => say::did_piano_filed(&piano(), &client()),
            "pianoChanged" => say::did_piano_changed(&piano()),
            "note" => say::did_note(&piano()),
            "inspected" => say::did_inspect(&piano()),
            "photo" => say::did_photo(&piano()),
            "invoiced" => say::did_invoice(&client()),
            "cancelled" => say::did_cancel(&client()),
            "askedToPay" => say::did_ask_to_pay(&client()),
            super::pay::GAVE_BACK => say::did_give_back(&client()),
            "called" => say::did_call(&client()),
            "wrote" => say::did_write(&client()),
            "reminded" => say::did_remind(&client()),
            "putOff" => say::did_put_off(&piano()),
            super::past::BROUGHT_IN => say::did_bring_in(say::visits(e.visits_made())),
            _ => return None, // from a newer app
        })
    }
    /// What was done, for everyone or for one client.
    pub(super) fn activity_rows(&self, only: Option<&str>, most: usize) -> Vec<Row> {
        let owner = |piano: &str| self.store.books.cards.get(piano).map_or("", |c| c.client.as_str());
        let name = |client: &str| self.store.books.clients.get(client).map_or("", |c| c.name.as_str());
        let mut lines: Vec<(f64, Row)> = Vec::new();
        for p in self.store.pianos.iter().filter(|p| only.is_none_or(|c| owner(&p.id) == c)) {
            for v in &p.visits {
                let struck = self.struck(&v.id);
                if struck.all == 0 && self.store.books.is_untouched(&v.id) {
                    continue; // nothing was done
                }
                let what = if v.check { say::did_self_check(&p.name) } else if self.is_tuning(v) { say::did_tune(&p.name) } else { say::did_visit(&p.name) };
                let keys = say::keys(struck.keys());
                let detail = match (name(owner(&p.id)), struck.all) {
                    ("", 0) => Say::Nothing,
                    ("", _) => keys,
                    (client, 0) => Say::Text(client.into()),
                    (client, _) => say::two_facts(Say::Text(client.into()), keys),
                };
                lines.push((struck.last.max(v.began), Row { id: format!("{VISIT}/{}", v.id), title: self.word(what), detail: self.word(detail), ..Row::default() }));
            }
        }
        for (id, e) in &self.store.books.entries {
            if only.is_some_and(|c| e.client != c && (e.piano.is_empty() || owner(&e.piano) != c)) {
                continue;
            }
            if let Some(what) = self.did(e) {
                let detail = if e.amount == 0 { String::new() } else { self.word(by_code(&e.currency).say(e.amount)) };
                lines.push((e.at, Row { id: format!("{ENTRY}/{id}"), title: self.word(what), detail, ..Row::default() }));
            }
        }
        for (id, p) in self.store.books.payments.iter().filter(|p| p.1.back_of.is_empty()) {
            let Some(i) = self.store.books.invoices.get(&p.invoice).filter(|i| only.is_none_or(|c| i.client == c)) else { continue };
            lines.push((p.at, Row { id: format!("{PAYMENT}/{id}"), title: self.word(say::did_pay(&Some(self.billed(i)).filter(|w| !w.is_empty()).unwrap_or_else(|| self.word(say::invoice_number(&i.number))))), detail: self.word(i.currency().say(p.amount + p.tip)), ..Row::default() }));
        }
        lines.sort_by(|a, b| b.0.total_cmp(&a.0));
        lines.into_iter().take(most).map(|(at, row)| Row { trailing: self.word(self.near(at)), ..row }).collect()
    }
    pub(super) fn view_activity(&self, s: &mut ActivityState) {
        let only = self.desk.of_client.then_some(self.desk.client.as_str());
        let name = only.and_then(|c| self.store.books.clients.get(c)).map(|c| c.name.clone()).filter(|n| !n.is_empty());
        s.title = name.unwrap_or_else(|| self.word(say::activity_everything()));
        s.list = self.activity_rows(only, MOST);
    }
    /// The time for today, the day for this year, and the date before.
    pub(super) fn near(&self, at: f64) -> Say {
        let (day, today) = (self.day_at(at), self.today());
        match () {
            () if day == today => Say::Time(at),
            () if day.date().0 == today.date().0 => Say::Day(at),
            () => Say::Date(at),
        }
    }
}
