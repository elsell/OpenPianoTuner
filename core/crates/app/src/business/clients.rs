//! Clients, their pianos, and what is known of a piano beside its tuning.

use std::collections::HashMap;
use super::activity::About;
use super::books::{Card, Client};
use super::day::Day;
use super::{by_name, finds};
use crate::addresses::Whose;
use crate::generated::{CardState, Choice, ClientsState, PianoState, PianosState, Row, Screen, Tone};
use crate::store::Piano;
use crate::words::say;
use crate::years::{self, Answer, Built};
use crate::{Contact, Core, Effect};

/// From this many pianos on, one is looked for by typing.
const MANY: usize = 9;

/// A way to reach a client, with the device's own apps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Call,
    Text,
    Email,
    Map,
}
impl Way {
    const ALL: [Way; 4] = [Way::Call, Way::Text, Way::Email, Way::Map];
    fn id(self) -> &'static str {
        match self {
            Way::Call => "call",
            Way::Text => "text",
            Way::Email => "email",
            Way::Map => "map",
        }
    }
    pub fn from_id(id: &str) -> Option<Way> {
        Way::ALL.into_iter().find(|w| w.id() == id)
    }
    /// The client's own number or address for it.
    fn to(self, client: &Client) -> &str {
        match self {
            Way::Call | Way::Text => client.phone.trim(),
            Way::Email => client.email.trim(),
            Way::Map => client.address.trim(),
        }
    }
}

impl Core {
    /// Whose piano it is.
    pub(super) fn owner(&self, piano: &str) -> Option<(&str, &Client)> {
        let card = self.store.books.cards.get(piano)?;
        self.store.books.clients.get_key_value(&card.client).map(|(id, c)| (id.as_str(), c))
    }
    pub(super) fn pianos_of(&self, client: &str) -> Vec<&Piano> {
        self.store.pianos.iter().filter(|p| self.store.books.cards.get(&p.id).is_some_and(|c| c.client == client)).collect()
    }
    /// The piano looked at, or the open one when that is gone.
    pub(super) fn piano_on_desk(&self) -> &Piano {
        self.store.piano_by_id(&self.desk.piano).unwrap_or_else(|| self.store.piano())
    }
    /// All clients by name.
    pub(super) fn by_name(&self) -> Vec<(&str, &Client)> {
        let mut all: Vec<(&str, &Client)> = self.store.books.clients.iter().map(|(id, c)| (id.as_str(), c)).collect();
        all.sort_by_cached_key(|c| by_name(&c.1.name));
        all
    }

    // ---- finding and opening ----

    pub(crate) fn clients_search(&mut self, value: String) {
        self.desk.search = value;
        self.desk_changed();
    }
    pub(crate) fn pianos_search(&mut self, value: String) {
        self.desk.piano_search = value;
        self.desk_changed();
    }
    pub(crate) fn client_open(&mut self, id: &str) {
        self.desk.client = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::ClientInfo));
    }
    pub(crate) fn card_open(&mut self, piano: &str) {
        self.desk.piano = piano.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Card));
    }
    pub(crate) fn card_open_client(&mut self) {
        if let Some(id) = self.owner(&self.piano_on_desk().id).map(|o| o.0.to_owned()) {
            self.client_open(&id);
        }
    }
    /// Goes to the piano looked at, with a new visit or as it was left.
    pub(crate) fn card_go(&mut self, start: bool) {
        let id = self.piano_on_desk().id.clone();
        if start { self.begin_at(&id) } else { self.open_piano(&id) }
        self.to_tuning();
        self.effects.push(Effect::Close);
    }
    /// Begins a visit at the piano looked at, or goes on with it, without going to the tuning.
    pub(crate) fn card_visit(&mut self) {
        let id = self.piano_on_desk().id.clone();
        self.begin_at(&id);
        self.today_open_visit();
    }
    pub(crate) fn card_open_self_check(&mut self) {
        self.desk.self_check_of = Some(self.piano_on_desk().id.clone());
        self.desk.past.wants_file = false;
        self.effects.push(Effect::PickFile);
    }
    /// Opens a piano for work. Coming back to it another day is a new visit, without having to say so; nothing done at it, and it is
    /// dropped again.
    pub(crate) fn begin_at(&mut self, piano: &str) {
        if self.store.drop_empty_visit() {
            self.visit_changed();
        }
        self.open_piano(piano);
        if self.store.piano().id != piano {
            return;
        }
        let visit = self.store.visit();
        let strikes = self.struck(&visit.id);
        let is_empty = self.is_empty(&visit.id);
        if self.now - strikes.last.max(visit.began) > super::ANOTHER_DAY {
            if !is_empty {
                self.start_visit();
            } else if self.store.piano().changed > 0.0 {
                // it never got anything, so it begins now
                let (id, now) = (visit.id.clone(), self.now);
                self.store.change_this_piano(|p| p.visits.iter_mut().filter(|v| v.id == id).for_each(|v| v.began = now));
            }
        }
    }
    pub(crate) fn go_on_with_last(&mut self) {
        if self.store.drop_empty_visit() {
            self.client.visit.clear();
            self.visit_changed();
            self.desk_to_open_piano();
        }
        self.effects.push(Effect::Close);
    }

    // ---- a client's details ----

    /// The client being added, or the one looked at.
    pub(crate) fn client_on_form(&self) -> Client {
        self.desk.draft.as_ref().or_else(|| self.store.get(&self.desk.client)).cloned().unwrap_or_default()
    }
    pub(crate) fn client_new(&mut self, for_piano: bool) {
        self.desk.draft = Some(Client::default());
        self.desk.draft_for = for_piano.then(|| self.piano_on_desk().id.clone());
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::ClientEdit));
    }
    pub(crate) fn client_edit(&mut self) {
        self.desk.draft = None;
        self.desk.ask_delete = false;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::ClientEdit));
    }
    /// Changes the client being added, or the one looked at.
    pub(crate) fn client_set(&mut self, change: impl FnOnce(&mut Client)) {
        self.desk_changed();
        if let Some(draft) = &mut self.desk.draft {
            return change(draft);
        }
        let id = self.desk.client.clone();
        if self.store.get::<Client>(&id).is_some() && self.store.change(&id, change) {
            self.log("clientChanged", About { client: &id, ..About::default() });
        }
    }
    pub(crate) fn client_add(&mut self) {
        let Some(draft) = self.desk.draft.take().filter(|d| !d.name.trim().is_empty()) else { return };
        let (id, now) = (self.store.new_id(), self.now);
        self.store.change(&id, |c| *c = Client { name: draft.name.trim().into(), since: now, ..draft });
        self.log("clientAdded", About { client: &id, ..About::default() });
        self.effects.push(Effect::Back);
        match self.desk.draft_for.take() {
            Some(piano) => self.file_under(&piano, &id),
            None => self.client_open(&id),
        }
        self.desk_changed();
    }
    pub(crate) fn client_ask_delete(&mut self, ask: bool) {
        self.desk.ask_delete = ask;
        self.desk_changed();
    }
    pub(crate) fn client_delete(&mut self) {
        let id = std::mem::take(&mut self.desk.client);
        self.desk.ask_delete = false;
        for piano in self.pianos_of(&id).into_iter().map(|p| p.id.clone()).collect::<Vec<_>>() {
            self.store.change(&piano, |c: &mut Card| c.client.clear());
        }
        self.store.remove::<Client>(&id);
        // nothing of them stays behind but what was done for their pianos, and their invoices, which the tuner has to keep
        let about: Vec<String> = self.store.books.entries.iter().filter(|(_, e)| e.client == id && e.piano.is_empty() && e.amount == 0).map(|(id, _)| id.clone()).collect();
        for entry in about {
            self.store.remove::<super::books::Entry>(&entry);
        }
        self.log("clientDeleted", About { client: &id, ..About::default() });
        // the form, and the client's page under it
        self.effects.extend([Effect::Back, Effect::Back]);
    }

    // ---- reaching them ----

    /// Hands a message or a number to the device's own app for it. Nothing is sent by this app.
    pub(super) fn reach(&mut self, client: &str, way: Way, subject: String, text: String) -> bool {
        let Some(to) = self.store.get::<Client>(client).map(|c| way.to(c).to_owned()).filter(|t| !t.is_empty()) else { return false };
        self.effects.push(Effect::Reach(match way {
            Way::Call => Contact::Call { to },
            Way::Text => Contact::Text { to, text },
            Way::Email => Contact::Email { to, subject, text },
            Way::Map => Contact::Map { to: one_line(&to) },
        }));
        true
    }
    pub(crate) fn client_reach(&mut self, way: &str) {
        let client = self.desk.client.clone();
        let Some(way) = Way::from_id(way) else { return };
        if self.reach(&client, way, String::new(), String::new()) && way != Way::Map {
            self.log(if way == Way::Call { "called" } else { "wrote" }, About { client: &client, ..About::default() });
        }
    }
    pub(super) fn way_rows(&self, client: &Client, to_send: bool) -> Vec<Row> {
        let title = |way| match way {
            Way::Call => say::client_call(),
            Way::Text if to_send => say::due_send_text(),
            Way::Text => say::client_text(),
            Way::Email if to_send => say::due_send_email(),
            Way::Email => say::client_email(),
            Way::Map => say::client_map(),
        };
        let row = |w: Way| Row { id: w.id().into(), title: self.word(title(w)), detail: one_line(w.to(client)), tone: Tone::Accent, ..Row::default() };
        let order = if to_send { [Way::Text, Way::Email, Way::Call].as_slice() } else { &Way::ALL };
        order.iter().filter(|w| !w.to(client).is_empty()).map(|w| row(*w)).collect()
    }

    // ---- their pianos ----

    pub(crate) fn client_add_piano(&mut self) {
        self.piano_form.new_name.clear();
        self.desk.new_piano_of = self.desk.client.clone();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::NewPiano));
    }
    pub(crate) fn new_piano_of(&mut self, client: String) {
        self.desk.new_piano_of = client;
        self.desk_changed();
    }
    /// The name a piano gets when none was typed.
    pub(crate) fn name_for_new_piano(&self) -> String {
        self.word(match self.store.books.clients.get(&self.desk.new_piano_of) {
            Some(c) => say::piano_of_client(&c.name),
            None => say::piano_numbered(self.store.pianos.len() + 1),
        })
    }
    /// A piano was added by hand.
    pub(crate) fn piano_added(&mut self, id: &str) {
        let client = std::mem::take(&mut self.desk.new_piano_of);
        if self.store.books.clients.contains_key(&client) {
            self.store.change(id, |c: &mut Card| c.client = client.clone());
        }
        self.log("pianoAdded", About { piano: id, client: &client, ..About::default() });
        // for the business it is one more on the list; whoever is tuning wants to go on with it
        if !self.is_tuning_open() {
            self.card_open(id);
        }
    }
    fn file_under(&mut self, piano: &str, client: &str) {
        if self.store.change(piano, |c: &mut Card| c.client = client.to_owned()) && !client.is_empty() {
            self.log("pianoFiled", About { piano, client, ..About::default() });
        }
    }
    pub(crate) fn card_client(&mut self, client: &str) {
        if client.is_empty() || self.store.books.clients.contains_key(client) {
            let piano = self.piano_on_desk().id.clone();
            self.file_under(&piano, client);
        }
    }
    pub(crate) fn card_set(&mut self, change: impl FnOnce(&mut Card)) {
        let piano = self.piano_on_desk().id.clone();
        if self.store.change(&piano, change) {
            self.log("pianoChanged", About { piano: &piano, ..About::default() });
        }
    }

    pub(crate) fn card_set_next(&mut self, next: Option<Day>) {
        let piano = self.piano_on_desk().id.clone();
        if self.set_next(&piano, next) {
            self.log("pianoChanged", About { piano: &piano, ..About::default() });
        }
    }

    // ---- what is shown ----

    pub(super) fn view_pianos(&self, s: &mut PianoState) {
        let open = self.store.piano();
        // the open one has a place of its own
        s.has_many = self.store.pianos.len() > MANY;
        s.search = self.desk.piano_search.clone();
        s.list = self.piano_rows(if s.has_many { &s.search } else { "" }, |p| p.id != open.id);
        let visit = &self.store.visit().id;
        s.can_go_on = self.is_empty(visit) && open.visits.iter().filter(|v| !v.check).count() > 1;
    }
    pub(super) fn view_all_pianos(&self, s: &mut PianosState) {
        s.has_many = self.store.pianos.len() >= MANY;
        s.search = self.desk.piano_search.clone();
        s.list = self.piano_rows(if s.has_many { &s.search } else { "" }, |_| true);
    }
    /// Pianos, the ones used last first.
    pub(super) fn piano_rows(&self, search: &str, which: impl Fn(&Piano) -> bool) -> Vec<Row> {
        let used = self.store.used();
        let mut pianos: Vec<_> = self.store.pianos.iter().zip(&used).filter(|(p, _)| which(p)).collect();
        pianos.retain(|(p, _)| finds(search, &[&p.name, self.owner(&p.id).map_or("", |o| &o.1.name)]));
        pianos.sort_by(|(_, a), (_, b)| b.0.total_cmp(&a.0));
        pianos
            .into_iter()
            .map(|(p, &(_, strikes))| {
                let tuned = self.last_tuned(p).map_or(say::never_tuned(), |d| say::tuned_on(self.at(d)));
                let line = match self.owner(&p.id) {
                    Some((_, c)) => say::piano_line(&c.name, tuned),
                    None => {
                        let (visits, strikes) = (say::visits(p.visits.iter().filter(|v| !v.check).count()), say::strikes(strikes));
                        if p.lock.is_some() { say::piano_summary_locked(visits, strikes) } else { say::piano_summary(visits, strikes) }
                    }
                };
                Row { id: p.id.clone(), title: p.name.clone(), detail: self.word(line), ..Row::default() }
            })
            .collect()
    }
    pub(super) fn view_clients(&self, s: &mut ClientsState) {
        let today = self.today();
        let all = self.by_name();
        (s.none, s.has) = (all.is_empty(), !all.is_empty());
        s.search = self.desk.search.clone();
        let mut owned: HashMap<&str, Vec<&Piano>> = HashMap::new();
        for p in &self.store.pianos {
            if let Some((id, _)) = self.owner(&p.id) {
                owned.entry(id).or_default().push(p);
            }
        }
        s.list = all
            .into_iter()
            .filter_map(|(id, c)| {
                let pianos = owned.remove(id).unwrap_or_default();
                let mut texts = vec![c.name.as_str(), &c.address, &c.phone, &c.email];
                texts.extend(pianos.iter().map(|p| p.name.as_str()));
                if !finds(&self.desk.search, &texts) {
                    return None;
                }
                let tuned = pianos.iter().filter_map(|p| self.last_tuned(p)).max().map_or(say::never_tuned(), |d| say::tuned_on(self.at(d)));
                let line = match pianos.as_slice() {
                    [] => say::client_line_none(),
                    [one] => say::client_line_one(&one.name, tuned),
                    more => say::client_line(say::pianos(more.len()), tuned),
                };
                let is_due = pianos.iter().any(|p| self.next_due(p).is_some_and(|d| d <= today));
                Some(Row { id: id.into(), title: c.name.clone(), detail: self.word(line), badge: if is_due { self.word(say::client_due()) } else { String::new() }, ..Row::default() })
            })
            .collect();

        let client = self.store.books.clients.get(&self.desk.client).cloned().unwrap_or_default();
        let pianos = self.pianos_of(&self.desk.client);
        s.title = client.name.clone();
        s.note = client.note.trim().to_owned();
        s.ways = self.way_rows(&client, false);
        s.visits = self.visit_rows(&pianos, pianos.len() > 1);
        let invoices = self.invoices(|i| i.client == self.desk.client);
        s.invoices = invoices.into_iter().map(|(id, i, _)| self.invoice_row(id, i, false)).collect();
        s.pianos = pianos.iter().map(|p| Row { id: p.id.clone(), title: p.name.clone(), detail: self.word(self.when_due(p)), ..Row::default() }).collect();

        let form = self.desk.draft.as_ref().unwrap_or(&client);
        s.is_new = self.desk.draft.is_some();
        s.form_title = self.word(if s.is_new { say::client_form_new() } else { say::client_form_edit() });
        s.can_add = !form.name.trim().is_empty();
        (s.name, s.phone, s.email, s.address, s.form_note) = (form.name.clone(), form.phone.clone(), form.email.clone(), form.address.clone(), form.note.clone());
        s.address_rows = self.address_rows(Whose::Client);
        s.can_delete = !s.is_new;
        s.ask_delete = self.desk.ask_delete;
    }
    pub(super) fn view_card(&self, s: &mut CardState) {
        let piano = self.piano_on_desk();
        let card = self.card(&piano.id);
        let owner = self.owner(&piano.id);
        s.title = piano.name.clone();
        s.subtitle = owner.map_or_else(|| self.word(say::client_none()), |o| o.1.name.clone());
        s.due = self.word(self.when_due(piano));
        let is_now = piano.id == self.store.piano().id && self.is_going_on();
        s.start_title = self.word(if is_now && self.struck(&self.store.visit().id).all != 0 { say::tuning_go_on() } else { say::tuning_start() });
        s.visit_title = self.word(if is_now { say::visit_open() } else { say::visit_start() });
        s.can_look = !is_now && piano.visits.iter().any(|v| self.struck(&v.id).all != 0);
        s.client = owner.map_or("", |o| o.0).to_owned();
        s.has_client = owner.is_some();
        s.client_options = vec![Choice { id: String::new(), title: self.word(say::client_none()), detail: String::new() }];
        s.client_options.extend(self.by_name().into_iter().map(|(id, c)| Choice { id: id.into(), title: c.name.clone(), detail: String::new() }));
        s.new_client = self.desk.new_piano_of.clone();
        s.every = card.every.map_or("usual".into(), |m| m.to_string());
        s.every_options = self.every_options();
        let day = |d: Option<Day>| d.map_or(String::new(), String::from);
        (s.tuned_before, s.next) = (day(card.tuned_before), day(self.next_set(piano, &card)));
        s.years.clear();
        s.no_year = String::new();
        match self.years(&card) {
            Answer::Built(all) => s.years = all.iter().map(|b| self.year_row(b, &card.year)).collect(),
            Answer::Nothing => {}
            Answer::NoMaker => s.no_year = self.word(say::years_no_maker()),
            Answer::Letters => s.no_year = self.word(say::years_letters()),
            Answer::NoNumber => s.no_year = self.word(say::years_no_number()),
            Answer::Below(year) => s.no_year = self.word(say::years_below(&year.to_string())),
            Answer::Past(year) => s.no_year = self.word(say::years_past(&year.to_string())),
        }
        (s.has_years, s.has_no_year) = (!s.years.is_empty(), !s.no_year.is_empty());
        (s.maker, s.serial, s.year, s.place) = (card.maker, card.serial, card.year, card.place);
        s.visits = self.visit_rows(&[piano], false);
    }
}
/// The year from the serial number.
impl Core {
    /// When this piano was built, by its serial number. Nothing was built after this year.
    fn years(&self, card: &Card) -> Answer {
        let this_year = self.today().date().0 as i32;
        match years::look_up(&card.maker, &card.serial) {
            Answer::Built(all) => Answer::Built(all.into_iter().map(|b| Built { year: b.year.min(this_year), to: b.to.min(this_year), ..b }).collect()),
            other => other,
        }
    }
    fn year_row(&self, b: &Built, written: &str) -> Row {
        let check = match (b.sources, b.pianos) {
            (false, false) => "none",
            (false, true) => "pianos",
            (true, false) => "sources",
            (true, true) => "both",
        };
        let kind = (b.kind != "only").then(|| self.word(say::years_kind(b.kind)));
        let words = [kind, Some(self.word(say::years_between(&b.from.to_string(), &b.to.to_string()))), Some(self.word(say::years_check(check)))];
        Row {
            id: b.kind.into(),
            title: self.word(say::years_likely(&b.year.to_string())),
            detail: words.into_iter().flatten().collect::<Vec<_>>().join(" "),
            selected: written.trim() == b.year.to_string(),
            ..Row::default()
        }
    }
    pub(crate) fn card_take_year(&mut self, kind: &str) {
        let card = self.card(&self.piano_on_desk().id);
        if let Answer::Built(all) = self.years(&card)
            && let Some(b) = all.iter().find(|b| b.kind == kind)
        {
            let year = b.year.to_string();
            self.card_set(|c| c.year = year);
        }
    }
}
/// An address in a row or for a map.
fn one_line(text: &str) -> String {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(", ")
}
