//! Estimates: what some work would cost, handed over like an invoice. When the client says yes, one tap makes the invoice of it.
//! The tuner notes the answer: the app can't know it.

use super::activity::About;
use super::books::{Client, Estimate, Invoice};
use super::invoices::Paper;
use super::{Asked, finds};
use crate::generated::{EstimateState, EstimatesState, Row, Screen, Tone};
use crate::words::{Say, say};
use crate::{Core, Effect};

const FIRST: u64 = 1;
/// Days that one holds, unless the tuner sets another day.
const HOLDS: i64 = 30;
/// Estimates from which on there is a field to look for one.
const MANY: usize = 8;

/// Where an estimate stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    Accepted,
    Waiting,
    /// Nobody answered in time.
    Over,
    NotSent,
    Declined,
    /// There is an invoice for it.
    Invoiced,
}
impl Answer {
    /// Something is still to come of it.
    pub fn is_open(self) -> bool {
        !matches!(self, Answer::Declined | Answer::Invoiced)
    }
}

impl Core {
    pub(super) fn answer(&self, e: &Estimate) -> Answer {
        match () {
            () if self.store.books.invoices.contains_key(&e.invoice) => Answer::Invoiced,
            () if e.accepted > 0.0 => Answer::Accepted,
            () if e.declined > 0.0 => Answer::Declined,
            () if e.page.sent == 0.0 => Answer::NotSent,
            () if e.until.is_some_and(|d| d < self.today()) => Answer::Over,
            () => Answer::Waiting,
        }
    }
    /// Those that wait for something first, and the newest first among each other.
    pub(super) fn estimates(&self, which: impl Fn(&Estimate) -> bool) -> Vec<(&String, &Estimate, Answer)> {
        let mut all: Vec<_> = self.store.books.estimates.iter().filter(|e| which(e.1)).map(|(id, e)| (id, e, self.answer(e))).collect();
        all.sort_by(|a, b| a.2.cmp(&b.2).then(b.1.page.on.cmp(&a.1.page.on)).then_with(|| b.0.cmp(a.0)));
        all
    }
    fn estimate(&self) -> Estimate {
        match self.paper_by_id(&self.desk.invoice) {
            Some(Paper::Estimate(e)) => e,
            _ => Estimate::default(),
        }
    }
    fn change_estimate(&mut self, change: impl FnOnce(&mut Estimate)) {
        self.change_paper(|p| {
            if let Paper::Estimate(e) = p {
                change(e);
            }
        });
    }

    // ---- making one ----

    fn estimate_new(&mut self, about: Invoice) {
        let page = Invoice { number: Self::next_number(self.store.books.estimates.values().map(|e| &e.page), FIRST), due: None, ..self.invoice_from(about, false) };
        let until = page.on.map(|d| d.plus(HOLDS));
        self.paper_new(Paper::Estimate(Estimate { page, until, ..Estimate::default() }));
    }
    pub(crate) fn estimate_of_nobody(&mut self) {
        self.estimate_new(Invoice::default());
        self.effects.push(Effect::Open(Screen::Estimate));
    }
    pub(crate) fn estimate_of_client(&mut self) {
        let client = self.desk.client.clone();
        self.estimate_new(Invoice { client, ..Invoice::default() });
        self.effects.push(Effect::Open(Screen::Estimate));
    }
    pub(crate) fn estimate_of_visit(&mut self) {
        let (piano, visit) = self.visit_on_desk();
        let (piano, visit) = (piano.id.clone(), visit.id.clone());
        let client = self.owner(&piano).map_or(String::new(), |o| o.0.to_owned());
        self.estimate_new(Invoice { client, piano, visit, ..Invoice::default() });
        self.effects.push(Effect::Open(Screen::Estimate));
    }
    pub(crate) fn estimate_open(&mut self, id: &str) {
        self.look_at_invoice(id);
        self.effects.push(Effect::Open(Screen::Estimate));
    }
    /// The same again as a new one of today.
    pub(crate) fn estimate_copy(&mut self) {
        let old = self.estimate().page;
        let mut page = Invoice { client: old.client, piano: old.piano, lines: old.lines, note: old.note, plan: old.plan, on: Some(self.today()), ..Invoice::default() };
        page.move_plan(old.on);
        self.estimate_new(page);
        self.turn_to(Screen::Estimate);
    }
    pub(crate) fn estimate_until(&mut self, day: &str) {
        let until = super::Day::read(day);
        self.change_estimate(|e| e.until = until);
    }

    // ---- handing it over, and the answer ----

    pub(crate) fn estimate_share(&mut self) {
        let e = self.estimate();
        if e.page.lines.is_empty() {
            return;
        }
        let (now, i) = (self.now, &e.page);
        let to = self.store.get::<Client>(&i.client).cloned();
        let total = self.sums("", i).total;
        self.change_invoice(|i| {
            (i.sent, i.sent_total) = (now, Some(total));
            if let Some(c) = to {
                (i.to, i.to_address) = (c.name, c.address);
            }
        });
        if i.sent == 0.0 {
            self.log("estimated", About { client: &i.client, piano: &i.piano, money: Some((total, i.currency())), ..About::default() });
        }
        let money = i.currency().say(total);
        let text = self.word(match e.until.filter(|d| *d >= self.today()) {
            Some(d) => say::estimate_letter(self.greeting(i), money, self.at(d)),
            None => say::estimate_letter_no_date(self.greeting(i), money),
        });
        self.send_page(text);
    }
    pub(crate) fn estimate_accept(&mut self) {
        let now = self.now;
        self.change_estimate(|e| (e.accepted, e.declined) = (now, 0.0));
        let i = self.invoice();
        let total = self.sums("", &i).total;
        self.log("estimateAccepted", About { client: &i.client, piano: &i.piano, money: Some((total, i.currency())), ..About::default() });
    }
    pub(crate) fn estimate_decline(&mut self) {
        let now = self.now;
        self.change_estimate(|e| (e.accepted, e.declined) = (0.0, now));
        let i = self.invoice();
        self.log("estimateDeclined", About { client: &i.client, piano: &i.piano, ..About::default() });
    }
    /// There was no answer after all.
    pub(crate) fn estimate_reopen(&mut self) {
        self.change_estimate(|e| (e.accepted, e.declined) = (0.0, 0.0));
    }
    /// The invoice of it: the one there is, or a new one of today with the prices and the tax that were promised.
    pub(crate) fn estimate_invoice(&mut self) {
        let (id, e, now) = (self.desk.invoice.clone(), self.estimate(), self.now);
        if self.store.get::<Invoice>(&e.invoice).is_some() {
            self.look_at_invoice(&e.invoice);
            return self.turn_to(Screen::Invoice);
        }
        if e.page.lines.is_empty() {
            return;
        }
        let old = e.page;
        let about = Invoice { client: old.client, piano: old.piano, lines: old.lines, note: old.note, plan: old.plan, on: Some(self.today()), ..Invoice::default() };
        let mut page = self.invoice_from(about, false);
        (page.tax, page.tax_rate, page.currency) = (old.tax, old.tax_rate, old.currency);
        page.move_plan(old.on);
        self.paper_new(Paper::Invoice(page));
        let invoice = self.desk.invoice.clone();
        self.store.change(&id, |e: &mut Estimate| {
            (e.invoice, e.declined) = (invoice, 0.0);
            if e.accepted == 0.0 {
                e.accepted = now;
            }
        });
        self.turn_to(Screen::Invoice);
    }
    pub(crate) fn estimates_search(&mut self, text: String) {
        self.desk.estimate_search = text;
        self.desk_changed();
    }

    // ---- what the screens show ----

    fn answer_word(&self, e: &Estimate, answer: Answer) -> (Say, Tone) {
        let on = |at: f64| self.at(self.day_at(at));
        match answer {
            Answer::Accepted => (say::estimate_accepted(on(e.accepted)), Tone::Good),
            Answer::Declined => (say::estimate_declined(on(e.declined)), Tone::Muted),
            Answer::NotSent => (say::invoice_not_sent(), Tone::Plain),
            Answer::Over => (e.until.map_or(Say::Nothing, |d| say::estimate_over(self.at(d))), Tone::Near),
            Answer::Waiting => (e.until.map_or_else(say::estimate_waiting, |d| say::estimate_until(self.at(d))), Tone::Plain),
            Answer::Invoiced => (self.store.get::<Invoice>(&e.invoice).map_or(Say::Nothing, |i| say::invoice_number(&i.number)), Tone::Muted),
        }
    }
    pub(super) fn estimate_row(&self, id: &str, e: &Estimate, with_client: bool) -> Row {
        let answer = self.answer(e);
        let (word, tone) = self.answer_word(e, answer);
        let (who, number) = (self.billed(&e.page), say::estimate_number(&e.page.number));
        let title = if with_client && !who.is_empty() { Say::Text(who) } else { number.clone() };
        let (badge, detail) = if answer == Answer::NotSent { (word, number) } else { (Say::Nothing, word) };
        Row { id: id.into(), title: self.word(title), detail: self.word(detail), badge: self.word(badge), trailing: self.word(e.page.currency().say(self.sums("", &e.page).total)), tone, ..Row::default() }
    }
    pub(super) fn view_estimates(&self, s: &mut EstimatesState) {
        let mut all = self.estimates(|_| true);
        (s.none, s.has) = (all.is_empty(), !all.is_empty());
        let open = all.iter().filter(|e| e.2.is_open()).count();
        s.summary = if open > 0 { self.word(say::estimates_open(open)) } else { String::new() };
        s.has_many = all.len() >= MANY;
        s.search = self.desk.estimate_search.clone();
        all.retain(|(_, e, _)| !s.has_many || finds(&s.search, &[&self.billed(&e.page), &e.page.number]));
        let rows = |open: bool| all.iter().filter(|e| e.2.is_open() == open).map(|(id, e, _)| self.estimate_row(id, e, true)).collect::<Vec<_>>();
        (s.open, s.over) = (rows(true), rows(false));
        s.has_over = !s.over.is_empty();
    }
    pub(super) fn view_estimate(&self, s: &mut EstimateState) {
        let e = self.estimate();
        let answer = self.answer(&e);
        let i = &e.page;
        s.title = self.word(say::estimate_number(&i.number));
        s.total = self.word(i.currency().say(self.sums("", i).total));
        let (word, tone) = self.answer_word(&e, answer);
        (s.standing, s.tone) = (self.word(if answer == Answer::Invoiced { say::estimate_accepted(self.at(self.day_at(e.accepted))) } else { word }), tone);
        s.until = e.until.map_or(String::new(), String::from);
        let has_lines = !i.lines.is_empty();
        s.is_changed = answer == Answer::Waiting && i.sent_total.is_some_and(|t| t != self.sums("", i).total);
        s.can_edit = answer != Answer::Invoiced;
        s.can_send = has_lines && answer == Answer::NotSent;
        s.can_send_again = has_lines && matches!(answer, Answer::Waiting | Answer::Over);
        // the client may have said yes without having been sent anything
        (s.can_accept, s.can_decline, s.can_accept_early) = (s.can_send_again, s.can_send_again, s.can_send);
        s.can_reopen = matches!(answer, Answer::Accepted | Answer::Declined);
        s.can_invoice = answer == Answer::Accepted;
        s.is_invoiced = answer == Answer::Invoiced;
        s.invoice = if s.is_invoiced { self.word(self.answer_word(&e, answer).0) } else { String::new() };
        let is_saved = self.store.get::<Estimate>(&self.desk.invoice).is_some();
        s.ask_delete = self.desk.asked == Asked::Delete;
        s.can_delete = is_saved && !s.ask_delete;
    }
}
