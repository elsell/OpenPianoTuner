//! A list of work from before the app: each line becomes a visit with its note, and what was charged a paid invoice of that day. It is
//! shown before anything is saved, adds nothing twice, and comes out again in one go.
//!
//! What it makes has ids that follow from the list, so that the same list added on two devices is still one when they meet.

use super::books::{Card, Client, Entry, Invoice, Line, Payment, Service};
use super::day::Day;
use super::table::{self, Headings, Rules, Table};
use super::visits::beginning;
use crate::generated::{PastState, Row, Tone};
use crate::store::{Piano, Visit};
use crate::words::{Choice, Say, Words, say};
use crate::{Core, Effect};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What the activity list calls it.
pub(super) const BROUGHT_IN: &str = "broughtIn";
/// So many lines more at once were pasted, not typed. Some fields hand them over one by one, but faster than anyone types.
const PASTED: usize = 2;
const AT_ONCE: f64 = 400.0;
/// Words between "paid" and how.
const NEAR: usize = 4;
/// The most of what can't be read that is shown of it.
const SHOWN: usize = 24;

/// The list being looked at.
#[derive(Default)]
pub struct Past {
    text: String,
    /// The list was pasted or opened, so its text makes room for what it becomes.
    is_folded: bool,
    /// Lines there were before the text began to change, and when it changed last, until it has been still for a moment.
    changing: Option<(usize, f64)>,
    table: Option<Table>,
    problem: Option<Say>,
    done: Option<Say>,
    /// The entry of the one that may be taken out again.
    undo: String,
    /// The next file that is picked is a list.
    pub(crate) wants_file: bool,
    /// Lists come with English headings everywhere.
    english: Option<Arc<Words>>,
}

/// One line of the list as it will be kept.
struct Planned {
    /// Its place in the table.
    at: usize,
    day: Day,
    amount: i64,
    /// `who` in the plan.
    who: usize,
    visit: String,
    /// It is in the app already.
    is_here: bool,
    tuned: bool,
    how: &'static str,
}
/// One client of the list.
struct Who {
    id: String,
    name: String,
    is_new: bool,
    piano: String,
    /// Its name, where the client has more than one.
    piano_name: String,
    /// The piano has to be made, or only filed under them.
    makes_piano: bool,
    files_piano: bool,
}
#[derive(Default)]
struct Plan {
    who: Vec<Who>,
    lines: Vec<Planned>,
    /// Lines that can't be added, with the reason.
    trouble: Vec<(usize, Say)>,
}
impl Plan {
    fn fresh(&self) -> impl Iterator<Item = &Planned> {
        self.lines.iter().filter(|l| !l.is_here)
    }
}

/// The same name, however it is written.
fn normal(name: &str) -> String {
    table::words(name).to_lowercase()
}
fn is_way(how: &str) -> bool {
    matches!(how, "cash" | "venmo")
}

impl Core {
    // ---- reading it ----

    /// The words of this kind in the person's language and in English.
    fn listed(&self, what: &Say) -> Vec<String> {
        let texts = [Some(&self.words), self.desk.past.english.as_ref()].into_iter().flatten().map(|w| w.say(what));
        let all: Vec<String> = texts.flat_map(|t| t.split(',').map(|w| w.trim().to_lowercase()).collect::<Vec<_>>()).collect();
        all.into_iter().filter(|w| !w.is_empty()).collect()
    }
    fn past_rules(&self) -> Rules {
        let of = |column| self.listed(&say::past_headings(column));
        let months = (1..=12).flat_map(|m| {
            let at = Day::from_date(2026, m, 1).map_or(0.0, |d| self.at(d));
            // three letters are enough in both, and what is written may have a point after them or go on
            self.listed(&Say::Month(at)).into_iter().map(move |w| (w.chars().take(3).collect::<String>(), m))
        });
        Rules { months: months.collect(), month_first: self.writes_month_first(), headings: Headings { day: of("day"), client: of("client"), charge: of("charge"), note: of("note") } }
    }
    pub(crate) fn past_start(&mut self) {
        let english = Choice { language: "en".into(), minutes_from_utc: self.device.minutes_from_utc, ..Choice::default() };
        self.desk.past = Past { english: Some(Arc::new(Words::new(english, self.library.clone()))), ..Past::default() };
        self.desk_changed();
    }
    fn past_read(&mut self, text: String) {
        let table = table::read(&text, &self.past_rules());
        let p = &mut self.desk.past;
        (p.text, p.table, p.problem, p.done) = (text, table, None, None);
        p.undo.clear();
        self.desk_changed();
    }
    pub(crate) fn past_text(&mut self, text: String) {
        if text == self.desk.past.text {
            return; // a field says once more what it holds when it is left
        }
        let before = self.desk.past.changing.map_or(self.desk.past.text.lines().count(), |c| c.0);
        self.past_read(text);
        self.desk.past.changing = Some((before, self.now));
    }
    pub(crate) fn past_tick(&mut self) {
        let now = self.now;
        let p = &mut self.desk.past;
        let Some((before, _)) = p.changing.take_if(|c| now - c.1 > AT_ONCE) else { return };
        if p.text.lines().count() >= before + PASTED {
            p.is_folded = p.table.is_some();
            p.problem = p.table.is_none().then(say::past_nothing);
            self.desk_changed();
            self.stale = true;
        }
    }
    pub(crate) fn past_change(&mut self) {
        self.desk.past.is_folded = false;
        self.desk_changed();
    }
    pub(crate) fn past_pick_file(&mut self) {
        self.desk.past.wants_file = true;
        self.effects.push(Effect::PickFile);
    }
    /// The person picked this file as a list.
    pub(crate) fn past_opened(&mut self, data: &[u8]) {
        match as_text(data) {
            Some(text) => {
                self.past_read(text);
                let p = &mut self.desk.past;
                p.is_folded = p.table.is_some();
                p.problem = p.table.is_none().then(say::past_nothing);
            }
            None => self.desk.past.problem = Some(say::past_not_text()),
        }
        self.desk_changed();
    }

    // ---- what it becomes ----

    /// An id that follows from the list. Something deleted can't come back under its old one, so then it is another.
    fn past_id(&self, kind: &str, parts: &str) -> String {
        let id = |again: usize| {
            let text = format!("{kind}|{parts}|{again}");
            let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
            format!("past{hash:016x}")
        };
        (0..).map(id).find(|id| !self.store.version(&format!("{kind}/{id}")).is_some_and(|v| v.deleted)).expect("one of them")
    }
    /// The client of this name, and the piano of theirs that the visits go to.
    fn past_who(&self, name: &str) -> Who {
        let key = normal(name);
        let id = self.past_id("client", &key);
        let same = || self.by_name().into_iter().filter(|c| normal(&c.1.name) == key).map(|c| c.0.to_owned());
        // someone added from a list before may have another name by now
        let there = same().find(|c| !self.pianos_of(c).is_empty()).or_else(|| same().next()).or_else(|| self.store.get::<Client>(&id).map(|_| id.clone()));
        let used = self.store.used();
        let when = |p: &Piano| self.store.pianos.iter().zip(&used).find(|(q, _)| q.id == p.id).map_or(0.0, |(_, u)| u.0);
        let pianos = there.as_ref().map_or(Vec::new(), |c| self.pianos_of(c));
        let piano = pianos.iter().max_by(|a, b| when(a).total_cmp(&when(b)));
        let new_piano = self.past_id("piano", &key);
        Who {
            is_new: there.is_none(),
            id: there.unwrap_or(id),
            name: name.to_owned(),
            piano_name: piano.filter(|_| pianos.len() > 1).map_or(String::new(), |p| p.name.clone()),
            makes_piano: piano.is_none() && self.store.piano_by_id(&new_piano).is_none(),
            files_piano: piano.is_none() && self.owner(&new_piano).is_none(),
            piano: piano.map_or(new_piano, |p| p.id.clone()),
        }
    }
    /// How a note says that someone paid, if it does: `payment with cash` and `Venmo`, but not `check the pedals`.
    fn past_way(&self, note: &str) -> &'static str {
        let note = note.to_lowercase();
        let words: Vec<&str> = note.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        let ways = ["cash", "venmo", "check", "card", "transfer"].map(|how| (how, self.listed(&say::past_way_words(how))));
        let way = |w: &&str| ways.iter().find(|(_, all)| all.iter().any(|a| a == w)).map(|w| w.0);
        let paid = self.listed(&say::past_paid_words());
        let after = words.iter().position(|w| paid.iter().any(|p| p == w)).and_then(|at| words[at + 1..].iter().take(NEAR).find_map(way));
        after.or_else(|| words.iter().filter_map(way).find(|how| is_way(how))).unwrap_or("")
    }
    fn past_plan(&self) -> Plan {
        let Some(table) = &self.desk.past.table else { return Plan::default() };
        let (today, currency) = (self.today(), self.currency());
        let tunings = self.listed(&say::past_tuning_words());
        let is_tuning = |note: &str| {
            let note = format!(" {}", normal(note).replace(|c: char| !c.is_alphanumeric(), " "));
            note.trim().is_empty() || tunings.iter().any(|w| note.contains(&format!(" {w}")))
        };
        let ids: HashSet<&str> = self.store.pianos.iter().flat_map(|p| &p.visits).map(|v| v.id.as_str()).collect();
        let mut plan = Plan::default();
        let mut known: HashMap<String, usize> = HashMap::new();
        // visits there are for a client on a day, and how many of the list were on it so far
        let mut there: Vec<HashMap<Day, usize>> = Vec::new();
        let mut so_far: HashMap<(usize, Day), usize> = HashMap::new();
        for (at, line) in table.lines.iter().enumerate() {
            let cut = |t: &str| if t.chars().count() > SHOWN { format!("{}…", t.chars().take(SHOWN).collect::<String>()) } else { t.to_owned() };
            let (day, charge) = match (&line.day, &line.charge) {
                (Err(t), _) if t.is_empty() => { plan.trouble.push((at, say::past_no_day())); continue }
                (Err(t), _) => { plan.trouble.push((at, say::past_bad_day(&cut(t)))); continue }
                (Ok(d), _) if *d > today => { plan.trouble.push((at, say::past_future(self.at(*d)))); continue }
                _ if line.client.is_empty() => { plan.trouble.push((at, say::past_no_client())); continue }
                (_, Err(t)) => { plan.trouble.push((at, say::past_bad_amount(&cut(t)))); continue }
                (Ok(d), Ok(c)) => (*d, *c),
            };
            let key = normal(&line.client);
            let who = *known.entry(key.clone()).or_insert_with(|| {
                let who = self.past_who(&line.client);
                let mut days = HashMap::new();
                let pianos = self.store.pianos.iter().filter(|p| p.id == who.piano || self.owner(&p.id).is_some_and(|o| o.0 == who.id));
                for v in pianos.flat_map(|p| &p.visits).filter(|v| !v.check && !self.is_empty(&v.id)) {
                    *days.entry(self.day_of(v)).or_default() += 1;
                }
                there.push(days);
                plan.who.push(who);
                plan.who.len() - 1
            });
            let n = so_far.entry((who, day)).or_default();
            *n += 1;
            let visit = self.past_id("visit", &format!("{key}|{}|{n}", String::from(day)));
            plan.lines.push(Planned {
                is_here: ids.contains(visit.as_str()) || there[who].get(&day).is_some_and(|all| all >= n),
                at, day, who, visit,
                amount: currency.read(charge),
                tuned: is_tuning(&line.note),
                how: self.past_way(&line.note),
            });
        }
        plan
    }

    // ---- adding it ----

    pub(crate) fn past_add(&mut self) {
        let plan = self.past_plan();
        let Some(table) = self.desk.past.table.clone() else { return };
        let count = plan.fresh().count();
        if count == 0 {
            return;
        }
        let (now, currency) = (self.now, self.currency().code);
        let mut made = Vec::new();
        let mut numbers: HashSet<String> = self.store.books.invoices.values().map(|i| i.number.clone()).collect();
        let open = self.store.visit().id.clone();
        for (which, who) in plan.who.iter().enumerate() {
            let lines: Vec<&Planned> = plan.fresh().filter(|l| l.who == which).collect();
            if lines.is_empty() {
                continue;
            }
            if who.is_new {
                self.store.change(&who.id, |c| *c = Client { name: who.name.clone(), since: now, ..Client::default() });
                made.push(format!("client/{}", who.id));
            }
            let visits = lines.iter().map(|l| {
                let began = self.at(l.day);
                Visit { id: l.visit.clone(), began, targets_from: began, ..Visit::default() }
            });
            let visits = visits.collect();
            if who.makes_piano {
                self.store.add_piano_as(&who.piano, &self.words.say(&say::piano_of_client(&who.name)), visits);
                made.push(format!("piano/{}", who.piano));
            } else {
                self.store.add_visits(&who.piano, visits);
            }
            if who.files_piano {
                self.store.change(&who.piano, |c: &mut Card| c.client.clone_from(&who.id));
            }
            for l in lines {
                let note = &table.lines[l.at].note;
                self.store.change(&l.visit, |s| *s = Service { note: note.clone(), tuned: Some(l.tuned), changed: 0.0 });
                made.push(format!("visit/{}", l.visit));
                if l.amount > 0 {
                    self.past_invoice(l, who, currency, &mut numbers);
                }
            }
        }
        let id = self.store.new_id();
        self.store.change(&id, |e| *e = Entry { at: now, what: BROUGHT_IN.into(), made, ..Entry::default() });
        if self.store.visit().id != open {
            self.visit_changed(); // the open piano is one of them, and the newest visit there is another now
        }
        self.desk.past = Past { english: self.desk.past.english.take(), done: Some(say::past_done(count)), ..Past::default() };
        self.desk_changed();
    }
    /// What was charged, as an invoice of that day that is paid. The note stays with the visit, since clients see their invoices.
    fn past_invoice(&mut self, l: &Planned, who: &Who, currency: &str, numbers: &mut HashSet<String>) {
        // the day in place of a number, so that the tuner's own go on from where they are
        let day = String::from(l.day);
        let number = (1..).map(|n| if n == 1 { day.clone() } else { format!("{day}-{n}") }).find(|n| !numbers.contains(n)).expect("one of them");
        numbers.insert(number.clone());
        let text = self.word(if l.tuned { say::invoice_tuning() } else { say::pay_work() });
        let line = Line { text, amount: l.amount, each: l.amount, count: 100, taxed: true, ..Line::default() };
        let invoice = Invoice { number, client: who.id.clone(), piano: who.piano.clone(), visit: l.visit.clone(), on: Some(l.day), due: Some(l.day), lines: vec![line], currency: currency.into(), ..Invoice::default() };
        let payment = Payment { invoice: l.visit.clone(), amount: l.amount, on: Some(l.day), how: l.how.into(), at: self.at(l.day), ..Payment::default() };
        self.store.change(&l.visit, |i| *i = invoice);
        self.store.change(&l.visit, |p| *p = payment);
    }

    // ---- taking it out again ----

    pub(crate) fn past_ask_undo(&mut self, id: &str) {
        self.desk.past.undo = id.to_owned();
        self.desk_changed();
    }
    /// Takes out what one list made. Whatever was worked on since stays, with everything it hangs on.
    pub(crate) fn past_undo(&mut self) {
        let id = std::mem::take(&mut self.desk.past.undo);
        let Some(entry) = self.store.get::<Entry>(&id).filter(|e| e.what == BROUGHT_IN).cloned() else { return };
        // the same list added on two devices is one, with an entry from each
        let same: Vec<(String, f64)> = self.store.books.entries.iter().filter(|e| e.1.what == BROUGHT_IN && e.1.made == entry.made).map(|e| (e.0.clone(), e.1.changed)).collect();
        let added = same.iter().map(|e| e.1).fold(0.0, f64::max);
        let of = |kind: &str| entry.made.iter().filter_map(|k| k.split_once('/')).filter(|k| k.0 == kind).map(|k| k.1.to_owned()).collect::<Vec<_>>();
        let (open, visits) = (self.store.visit().id.clone(), of("visit"));
        let changed = |store: &crate::store::Store, kind: &str, id: &str| store.version(&format!("{kind}/{id}")).is_some_and(|v| v.changed > added);
        let is_used = |v: &str| {
            let (s, b) = (&self.store, &self.store.books);
            ["visit", "service", "invoice", "payment"].iter().any(|kind| changed(s, kind, v))
                || s.in_visit(v).next().is_some()
                || s.checks_in(v).next().is_some()
                || b.inspections.contains_key(v)
                || b.photos.values().any(|p| p.visit == v)
                || b.invoices.iter().any(|(id, i)| i.visit == v && id != v)
                || b.estimates.values().any(|e| e.page.visit == v)
                || b.payments.iter().any(|(id, p)| p.invoice == v && id != v)
        };
        let gone: HashSet<String> = visits.iter().filter(|v| !is_used(v)).cloned().collect();
        for v in &gone {
            self.store.remove::<Payment>(v);
            self.store.remove::<Invoice>(v);
            self.store.remove::<Service>(v);
        }
        let made = of("piano");
        let pianos: Vec<String> = self.store.pianos.iter().filter(|p| p.visits.iter().any(|v| gone.contains(&v.id))).map(|p| p.id.clone()).collect();
        for p in pianos {
            let has_more = self.store.piano_by_id(&p).is_some_and(|p| p.visits.iter().any(|v| !gone.contains(&v.id)));
            let is_own = changed(&self.store, "piano", &p) || changed(&self.store, "card", &p) || self.store.books.photos.values().any(|f| f.piano == p);
            if made.contains(&p) && !has_more && !is_own {
                self.store.remove::<Card>(&p);
                self.store.remove_piano(&p);
            } else {
                self.store.remove_visits(&p, &gone);
            }
        }
        for c in of("client") {
            let is_own = changed(&self.store, "client", &c) || !self.pianos_of(&c).is_empty() || self.store.books.pages().any(|i| i.client == c);
            if !is_own {
                self.store.remove::<Client>(&c);
            }
        }
        for (id, _) in same {
            self.store.remove::<Entry>(&id);
        }
        if self.store.visit().id != open {
            self.visit_changed();
        }
        self.desk.visit.clear(); // what the screens looked at may be gone
        self.desk_to_something();
        self.desk.past.done = Some(match visits.len() - gone.len() {
            0 => say::past_undone(),
            n => say::past_undone_but(n),
        });
        self.desk_changed();
    }

    // ---- what is shown ----

    pub(super) fn view_past(&self, s: &mut PastState) {
        let p = &self.desk.past;
        let plan = self.past_plan();
        let currency = self.currency();
        let line = |at: usize| &p.table.as_ref().expect("what was planned").lines[at];
        (s.asks, s.text) = (!p.is_folded, p.text.clone());
        (s.has_problem, s.problem) = (p.problem.is_some(), self.word(p.problem.clone().unwrap_or_default()));
        (s.has_done, s.done) = (p.done.is_some(), self.word(p.done.clone().unwrap_or_default()));
        s.has = !plan.lines.is_empty();
        s.rows = plan.lines.iter().map(|l| {
            let (who, line) = (&plan.who[l.who], line(l.at));
            let date = Say::Date(self.at(l.day));
            let note = Say::Text(beginning(&line.note));
            let what = match (who.piano_name.is_empty(), line.note.is_empty()) {
                (false, true) => Say::Text(who.piano_name.clone()),
                (false, false) => say::piano_and_more(&who.piano_name, note),
                (true, _) => note,
            };
            let badge = if l.is_here { say::past_here_badge() } else if l.how.is_empty() || l.amount == 0 { Say::Nothing } else { say::paid_how(l.how) };
            Row {
                id: l.at.to_string(),
                title: line.client.clone(),
                detail: self.word(if what == Say::Text(String::new()) { date } else { say::past_line(date, what) }),
                trailing: self.word(currency.say(l.amount)),
                tone: if l.is_here { Tone::Muted } else { Tone::Plain },
                badge: self.word(badge),
                ..Row::default()
            }
        }).collect();
        s.trouble = plan.trouble.iter().map(|(at, why)| {
            let line = line(*at);
            let title = if line.client.is_empty() { say::past_line_number(line.number) } else { Say::Text(line.client.clone()) };
            Row { id: at.to_string(), title: self.word(title), detail: self.word(why.clone()), tone: Tone::Off, ..Row::default() }
        }).collect();
        s.has_trouble = !s.trouble.is_empty();

        let count = plan.fresh().count();
        let clients: HashSet<usize> = plan.fresh().map(|l| l.who).collect();
        let total: i64 = plan.fresh().map(|l| l.amount).sum();
        let (visits, of) = (say::visits(count), say::clients_count(clients.len()));
        s.summary = self.word(match (count, total) {
            (0, _) => say::past_all_here(),
            (_, 0) => say::past_summary_free(visits, of),
            _ => say::past_summary(visits, of, currency.say(total)),
        });
        let known = clients.iter().filter(|w| !plan.who[**w].is_new).count();
        let here = plan.lines.len() - count;
        let left_out = p.table.as_ref().map_or(Vec::new(), |t| t.left_out.iter().cloned().map(Say::Text).collect());
        let more = [(known > 0).then(|| say::past_known(known)), (here > 0 && count > 0).then(|| say::past_here(here)), (!left_out.is_empty()).then(|| say::past_left_out(Say::List(left_out)))];
        let more = more.into_iter().flatten().reduce(say::two_sentences).unwrap_or_default();
        (s.has_more, s.more) = (!more.is_nothing(), self.word(more));
        s.can_add = count > 0;
        s.add = self.word(say::past_add(say::visits(count)));

        let mut before: Vec<_> = self.store.books.entries.iter().filter(|e| e.1.what == BROUGHT_IN).collect();
        before.sort_by(|a, b| a.1.at.total_cmp(&b.1.at));
        let mut seen = HashSet::new();
        before.retain(|e| seen.insert(&e.1.made));
        before.reverse();
        s.before = before.iter().map(|(id, e)| Row { id: (*id).clone(), title: self.word(Say::Date(e.at)), detail: self.word(say::visits(e.visits_made())), ..Row::default() }).collect();
        s.has_before = !s.before.is_empty();
        let undo = self.store.books.entries.get(&p.undo);
        s.ask_undo = undo.is_some();
        s.undo = undo.map_or(String::new(), |e| self.word(say::past_ask_undo(say::visits(e.visits_made()))));
    }
}
impl Entry {
    /// How many visits a list brought in.
    pub(super) fn visits_made(&self) -> usize {
        self.made.iter().filter(|k| k.starts_with("visit/")).count()
    }
}

/// A file as text: UTF-8, what Excel calls Unicode, or an old one with a letter in each byte. None for anything else, a spreadsheet's own
/// file too.
fn as_text(data: &[u8]) -> Option<String> {
    let wide = |of: fn([u8; 2]) -> u16| char::decode_utf16(data[2..].as_chunks::<2>().0.iter().map(|b| of(*b))).map(|c| c.unwrap_or('\u{fffd}')).collect();
    match data {
        [0xff, 0xfe, ..] => Some(wide(u16::from_le_bytes)),
        [0xfe, 0xff, ..] => Some(wide(u16::from_be_bytes)),
        _ if data.contains(&0) || data.starts_with(b"PK") || data.starts_with(b"%PDF") => None,
        _ => Some(std::str::from_utf8(data).map_or_else(|_| data.iter().map(|b| char::from(*b)).collect(), str::to_owned)),
    }
}
