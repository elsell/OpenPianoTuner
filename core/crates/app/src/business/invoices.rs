//! Invoices: made from a visit with a tap or two, handed over as a PDF with a message, asked for again, or cancelled. What was paid
//! for them is in pay.rs, and how they look on paper in page.rs. Estimates (estimates.rs) and repeating invoices (repeats.rs) are pages
//! of the same kind, so the same screens put work on all three.

use super::activity::About;
use super::books::{Client, Estimate, Invoice, Line, Payment, Price, Repeat};
use super::clients::Way;
use super::day::Day;
use super::money::{self, Currency};
use super::{Asked, finds};
use crate::generated::{Choice, InvoiceState, ItemsState, LineState, NudgeState, Row, Screen, Tone};
use crate::words::{Say, number, say};
use crate::{Core, Cover, Effect, File};

/// The first invoice's number.
const FIRST: u64 = 1001;
/// Prices on the list from which on there is a field to look for one.
const MANY: usize = 8;

/// What an invoice comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sums {
    pub before_tax: i64,
    pub tax: i64,
    pub total: i64,
    /// What was paid of it, without tips.
    pub paid: i64,
    /// What was given back of that, and is not owed again.
    pub back: i64,
}
impl Sums {
    pub fn left(&self) -> i64 {
        self.total - self.paid
    }
}
/// What the screens for one page of work look at.
#[derive(Clone, Debug)]
pub enum Paper {
    Invoice(Invoice),
    Estimate(Estimate),
    Repeat(Repeat),
}
impl Paper {
    pub fn page(&self) -> &Invoice {
        match self {
            Paper::Invoice(i) => i,
            Paper::Estimate(e) => &e.page,
            Paper::Repeat(r) => &r.page,
        }
    }
    fn page_mut(&mut self) -> &mut Invoice {
        match self {
            Paper::Invoice(i) => i,
            Paper::Estimate(e) => &mut e.page,
            Paper::Repeat(r) => &mut r.page,
        }
    }
}
/// Where an invoice stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stands {
    NotSent,
    Open,
    Late,
    Paid,
    Cancelled,
}
impl Stands {
    /// Money is still to come.
    pub fn is_open(self) -> bool {
        matches!(self, Stands::Open | Stands::Late)
    }
}

impl Invoice {
    pub fn currency(&self) -> &'static Currency {
        money::by_code(&self.currency)
    }
    /// Before tax, and the tax on it. What is taken off is taken off everything alike, so it lowers the tax by its share.
    pub fn worth(&self) -> (i64, i64) {
        let sum = |which: &dyn Fn(&Line) -> bool| self.lines.iter().filter(|l| which(l)).map(|l| l.amount).sum::<i64>();
        let (all, taxed, off) = (sum(&|l| !l.off), sum(&|l| !l.off && l.taxed), sum(&|l| l.off));
        let part = if all == 0 { 0 } else { money::part(off, taxed, all) };
        (all + off, money::share(taxed + part, self.tax_rate))
    }
    /// Works out again what follows from other things: so many times a price, and percents of the rest.
    fn settle(&mut self) {
        for l in self.lines.iter_mut().filter(|l| l.count > 0) {
            l.amount = money::part(l.each, i64::from(l.count), 100);
        }
        let all: i64 = self.lines.iter().filter(|l| !l.off).map(|l| l.amount).sum();
        let taxed = self.lines.iter().any(|l| !l.off && l.taxed);
        for l in self.lines.iter_mut().filter(|l| l.off) {
            l.taxed = taxed;
            if l.rate > 0 {
                l.amount = -money::share(all, l.rate);
            }
        }
        self.settle_plan();
    }
}
/// A line for one thing at this price.
fn line_of(p: &Price) -> Line {
    Line { text: p.name.clone(), amount: p.amount, taxed: p.taxed, count: 100, each: p.amount, ..Line::default() }
}

impl Core {
    /// The page of work with this id. One that nothing was put on yet isn't saved.
    pub(super) fn paper_by_id(&self, id: &str) -> Option<Paper> {
        let fresh = || self.desk.fresh.as_ref().filter(|f| f.0 == id).map(|f| f.1.clone());
        let invoice = self.store.get(id).cloned().map(Paper::Invoice);
        invoice.or_else(|| self.store.get(id).cloned().map(Paper::Estimate)).or_else(|| self.store.get(id).cloned().map(Paper::Repeat)).or_else(fresh)
    }
    /// The invoice looked at, or the page of the estimate or repeating invoice.
    pub(super) fn invoice(&self) -> Invoice {
        self.paper_by_id(&self.desk.invoice).map_or_else(Invoice::default, |p| p.page().clone())
    }
    pub(super) fn is_estimate(&self) -> bool {
        matches!(self.paper_by_id(&self.desk.invoice), Some(Paper::Estimate(_)))
    }
    pub(super) fn payments_of<'a>(&'a self, invoice: &'a str) -> impl Iterator<Item = (&'a String, &'a Payment)> {
        self.store.books.payments.iter().filter(move |p| p.1.invoice == invoice)
    }
    pub(super) fn sums(&self, id: &str, i: &Invoice) -> Sums {
        let (before_tax, tax) = i.worth();
        let sum = |back: bool| self.payments_of(id).filter(|p| p.1.back_of.is_empty() != back).map(|p| p.1.amount).sum::<i64>();
        Sums { before_tax, tax, total: before_tax + tax, paid: sum(false), back: -sum(true) }
    }
    pub(super) fn stands(&self, i: &Invoice, sums: &Sums) -> Stands {
        match () {
            () if i.cancelled > 0.0 => Stands::Cancelled,
            () if sums.left() <= 0 && (sums.paid > 0 || i.sent > 0.0) => Stands::Paid,
            () if i.sent == 0.0 && sums.paid == 0 => Stands::NotSent,
            () if i.late(sums.paid, self.today()) > 0 => Stands::Late,
            () => Stands::Open,
        }
    }
    pub(super) fn change_invoice(&mut self, change: impl FnOnce(&mut Invoice)) {
        self.change_paper(|p| change(p.page_mut()));
    }
    /// Changes what is looked at and saves it, also when it is the first thing put on it.
    pub(super) fn change_paper(&mut self, change: impl FnOnce(&mut Paper)) {
        let id = self.desk.invoice.clone();
        let Some(mut paper) = self.paper_by_id(&id) else { return };
        change(&mut paper);
        paper.page_mut().settle();
        self.desk.fresh.take_if(|f| f.0 == id);
        match paper {
            Paper::Invoice(new) => self.store.change(&id, |i| *i = new),
            Paper::Estimate(new) => self.store.change(&id, |e| *e = new),
            Paper::Repeat(new) => self.store.change(&id, |r| *r = new),
        };
    }
    /// Looks at something new. An empty one is saved once there is something on it, so that looking at it leaves nothing behind.
    pub(super) fn paper_new(&mut self, paper: Paper) {
        let id = self.store.new_id();
        let is_empty = paper.page().lines.is_empty();
        self.desk.fresh = Some((id.clone(), paper));
        self.look_at_invoice(&id);
        if !is_empty {
            self.change_invoice(|_| {});
        }
    }
    /// Goes on to another page of work in place of the one that shows, since the screens look at one at a time.
    pub(super) fn turn_to(&mut self, screen: Screen) {
        self.effects.extend([Effect::Back, Effect::Open(screen)]);
    }

    // ---- making one ----

    pub(super) fn look_at_invoice(&mut self, id: &str) {
        self.desk.invoice = id.to_owned();
        (self.desk.asked, self.desk.line, self.desk.page, self.desk.nudge) = (Asked::Nothing, 0, 0, None);
        self.desk_changed();
    }
    pub(crate) fn invoice_open(&mut self, id: &str) {
        self.look_at_invoice(id);
        self.effects.push(Effect::Open(Screen::Invoice));
    }
    /// The invoice of the visit looked at: the one there is, or a new one with what is usually charged.
    pub(super) fn find_invoice_of_visit(&mut self) {
        let (piano, visit) = self.visit_on_desk();
        let (piano, visit, tuned) = (piano.id.clone(), visit.id.clone(), self.is_tuning(visit));
        let there = self.invoices(|i| i.visit == visit).into_iter().filter(|i| i.2 != Stands::Cancelled).map(|i| i.0.clone()).next();
        if let Some(id) = there {
            return self.look_at_invoice(&id);
        }
        let client = self.owner(&piano).map_or(String::new(), |o| o.0.to_owned());
        self.invoice_new(Invoice { client, piano, visit, ..Invoice::default() }, tuned);
    }
    pub(crate) fn invoice_of_visit(&mut self) {
        self.find_invoice_of_visit();
        self.effects.push(Effect::Open(Screen::Invoice));
    }
    pub(crate) fn invoice_of_client(&mut self) {
        let client = self.desk.client.clone();
        self.invoice_new(Invoice { client, ..Invoice::default() }, false);
        self.effects.push(Effect::Open(Screen::Invoice));
    }
    pub(crate) fn invoice_of_nobody(&mut self) {
        self.invoice_new(Invoice::default(), false);
        self.effects.push(Effect::Open(Screen::Invoice));
    }
    pub(super) fn invoice_new(&mut self, about: Invoice, tuned: bool) {
        let invoice = self.invoice_from(about, tuned);
        self.paper_new(Paper::Invoice(invoice));
    }
    /// The number after the highest there is.
    pub(super) fn next_number<'a>(all: impl Iterator<Item = &'a Invoice>, first: u64) -> String {
        all.filter_map(|i| i.number.trim().parse::<u64>().ok()).max().map_or(first, |l| l.saturating_add(1)).to_string()
    }
    /// An invoice of today, with what is usual.
    pub(super) fn invoice_from(&self, about: Invoice, tuned: bool) -> Invoice {
        let shop = self.store.books.shop();
        let today = self.today();
        // what was charged for this piano last time, or what a tuning usually costs
        let before = self.store.books.invoices.values().filter(|i| tuned && i.piano == about.piano && i.cancelled == 0.0 && !i.lines.is_empty()).max_by_key(|i| i.on);
        let lines = match (before, self.usual_price()) {
            (Some(i), _) => i.lines[..1].to_vec(),
            (None, Some((_, p))) if tuned => vec![line_of(p)],
            (None, _) if tuned => vec![Line { text: self.word(say::invoice_tuning()), taxed: true, count: 100, ..Line::default() }],
            _ => about.lines.clone(),
        };
        Invoice {
            number: Self::next_number(self.store.books.invoices.values(), FIRST),
            on: Some(today),
            due: Some(today.plus(i64::from(shop.terms))),
            lines,
            tax: shop.tax,
            tax_rate: shop.tax_rate,
            currency: self.currency().code.into(),
            ..about
        }
    }
    /// The same again as a new invoice of today.
    pub(crate) fn invoice_copy(&mut self) {
        let i = self.invoice();
        self.invoice_new(Invoice { client: i.client, piano: i.piano, lines: i.lines, note: i.note, ..Invoice::default() }, false);
        self.turn_to(Screen::Invoice);
    }
    pub(crate) fn invoice_set(&mut self, change: impl FnOnce(&mut Invoice)) {
        self.change_invoice(change);
    }
    pub(crate) fn invoice_client(&mut self, client: String) {
        if client.is_empty() || self.store.books.clients.contains_key(&client) {
            self.change_invoice(|i| i.client = client);
        }
    }
    pub(crate) fn invoice_ask(&mut self, what: Asked) {
        self.desk.asked = what;
        self.desk_changed();
    }
    /// It stays with its number and payments, and nobody owes anything for it.
    pub(crate) fn invoice_cancel(&mut self) {
        let now = self.now;
        self.change_invoice(|i| i.cancelled = now);
        let i = self.invoice();
        self.log("cancelled", About { client: &i.client, piano: &i.piano, ..About::default() });
        self.invoice_ask(Asked::Nothing);
    }
    pub(crate) fn invoice_restore(&mut self) {
        self.change_invoice(|i| i.cancelled = 0.0);
    }
    /// For one that nobody has seen and nobody paid.
    pub(crate) fn invoice_delete(&mut self) {
        let id = std::mem::take(&mut self.desk.invoice);
        if self.payments_of(&id).next().is_none() {
            self.store.remove::<Invoice>(&id);
        }
        self.store.remove::<Estimate>(&id);
        self.store.remove::<Repeat>(&id);
        self.invoice_ask(Asked::Nothing);
        self.effects.push(Effect::Back);
    }

    // ---- its lines ----

    pub(crate) fn items_search(&mut self, text: String) {
        self.desk.item_search = text;
        self.desk_changed();
    }
    /// Adds something from the price list, or one more of it.
    pub(crate) fn invoice_add(&mut self, price: &str) {
        let Some(new) = self.store.get::<Price>(price).map(line_of) else { return };
        self.change_invoice(|i| match i.lines.iter_mut().find(|l| l.count > 0 && Line { count: 100, amount: l.each, ..Line::clone(l) } == new) {
            Some(there) => there.count += 100,
            None => i.push(new),
        });
        self.effects.push(Effect::Back);
    }
    /// A line of its own to fill in.
    pub(crate) fn invoice_add_own(&mut self) {
        self.add_and_open(Line { taxed: true, count: 100, ..Line::default() });
    }
    pub(crate) fn invoice_add_off(&mut self) {
        let text = self.word(say::invoice_discount());
        self.add_and_open(Line { text, off: true, rate: 10_000, ..Line::default() });
    }
    fn add_and_open(&mut self, line: Line) {
        self.change_invoice(|i| i.push(line.clone()));
        let at = self.invoice().lines.iter().rposition(|l| l.text == line.text && l.off == line.off).unwrap_or(0);
        self.effects.push(Effect::Back);
        self.line_open(at);
    }
    pub(crate) fn line_open(&mut self, at: usize) {
        self.desk.line = at;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::InvoiceLine));
    }
    pub(crate) fn line_set(&mut self, change: impl FnOnce(&mut Line)) {
        let at = self.desk.line;
        self.change_invoice(|i| {
            if let Some(line) = i.lines.get_mut(at) {
                change(line);
            }
        });
    }
    /// What one of it costs.
    pub(crate) fn line_each(&mut self, typed: f64) {
        let each = self.invoice().currency().read(typed);
        self.line_set(|l| (l.each, l.count) = (each, if l.count == 0 { 100 } else { l.count }));
    }
    pub(crate) fn line_count(&mut self, typed: f64) {
        self.line_set(|l| {
            if l.count == 0 {
                l.each = l.amount;
            }
            l.count = (typed * 100.0).round().clamp(1.0, 1e6) as u32;
        });
    }
    pub(crate) fn line_off_kind(&mut self, kind: &str) {
        self.line_set(|l| l.rate = if kind == "percent" { l.rate.max(10_000) } else { 0 });
    }
    pub(crate) fn line_off_rate(&mut self, percent: f64) {
        self.line_set(|l| l.rate = (percent * 1000.0).round().clamp(1.0, 100_000.0) as u32);
    }
    pub(crate) fn line_off_amount(&mut self, typed: f64) {
        let amount = self.invoice().currency().read(typed);
        self.line_set(|l| l.amount = -amount.abs());
    }
    pub(crate) fn line_remove(&mut self) {
        let at = self.desk.line;
        self.change_invoice(|i| {
            if at < i.lines.len() {
                i.lines.remove(at);
            }
        });
        self.effects.push(Effect::Back);
    }
    /// Puts this line on the price list, for the next time.
    pub(crate) fn line_keep(&mut self) {
        let Some(line) = self.invoice().lines.get(self.desk.line).cloned() else { return };
        let there = self.store.books.prices.iter().find(|p| p.1.name.trim() == line.text.trim()).map(|p| p.0.clone());
        let id = there.unwrap_or_else(|| self.store.new_id());
        self.store.change(&id, |p: &mut Price| (p.name, p.amount, p.taxed) = (line.text.trim().into(), line.one(), line.taxed));
    }

    // ---- handing it over ----

    /// The PDF, with a message beside it: the invoice, or a receipt once it is paid.
    pub(crate) fn invoice_share(&mut self) {
        let (id, now) = (self.desk.invoice.clone(), self.now);
        let i = self.invoice();
        if i.lines.is_empty() {
            return;
        }
        let to = self.store.get::<Client>(&i.client).cloned();
        let sums = self.sums(&id, &i);
        self.change_invoice(|i| {
            (i.sent, i.sent_total) = (now, Some(sums.total));
            if let Some(c) = to {
                (i.to, i.to_address) = (c.name, c.address);
            }
        });
        if i.sent == 0.0 {
            self.log("invoiced", About { client: &i.client, piano: &i.piano, money: Some((sums.total, i.currency())), ..About::default() });
        }
        let text = self.word(if self.stands(&i, &sums) == Stands::Paid {
            say::receipt_letter(self.greeting(&i), &i.number, i.currency().say(sums.paid - sums.back))
        } else {
            let left = i.currency().say(sums.left());
            let (part, due) = i.next_part(sums.paid);
            match due.filter(|d| *d > self.today()) {
                Some(d) if part < sums.left() => say::invoice_letter_parts(self.greeting(&i), &i.number, left, i.currency().say(part), self.at(d)),
                None if part < sums.left() => say::invoice_letter_parts_now(self.greeting(&i), &i.number, left, i.currency().say(part)),
                Some(d) => say::invoice_letter(self.greeting(&i), &i.number, left, self.at(d)),
                None => say::invoice_letter_no_date(self.greeting(&i), &i.number, left),
            }
        });
        let text = self.with_link(text, &id, &self.invoice());
        self.send_page(text);
    }
    pub(super) fn greeting(&self, i: &Invoice) -> Say {
        let name = self.billed(i);
        if name.is_empty() { say::letter_hello() } else { say::letter_hello_name(&name) }
    }
    /// `Invoice 1001`, or what else is looked at.
    pub(super) fn paper_name(&self, paper: &Paper) -> Say {
        match paper {
            Paper::Invoice(i) => say::invoice_number(&i.number),
            Paper::Estimate(e) => say::estimate_number(&e.page.number),
            Paper::Repeat(_) => say::repeat_name(),
        }
    }
    /// Shares the PDF of what is looked at, with this message beside it.
    pub(super) fn send_page(&mut self, text: String) {
        let id = self.desk.invoice.clone();
        let Some(paper) = self.paper_by_id(&id) else { return };
        let i = paper.page().clone();
        let is_estimate = matches!(paper, Paper::Estimate(_));
        let title = self.word(self.file_name(&paper));
        let data = self.print(&id, &paper);
        let subject = self.word(match self.store.books.shop().name.trim() {
            "" => self.paper_name(&paper),
            shop if is_estimate => say::estimate_subject(&i.number, shop),
            shop => say::invoice_subject(&i.number, shop),
        });
        let to = self.store.get::<Client>(&i.client).map_or(String::new(), |c| c.email.trim().to_owned());
        let file = File { name: format!("{}.pdf", title.trim().replace(['/', '\\', ':'], "-")), data };
        self.effects.push(Effect::Share { files: vec![file], cover: Cover { to, subject, text } });
    }
    /// The message with a line under it that opens Venmo with what is left filled in, where the tuner takes it.
    fn with_link(&self, text: String, id: &str, i: &Invoice) -> String {
        let sums = self.sums(id, i);
        match self.venmo_link(i, i.next_part(sums.paid).0).filter(|_| self.stands(i, &sums) != Stands::Cancelled) {
            Some(link) => format!("{text}\n\n{}\n{link}", self.word(self.venmo_line())),
            None => text,
        }
    }

    // ---- asking for the money again ----

    pub(crate) fn nudge_open(&mut self) {
        self.desk.nudge = None;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Nudge));
    }
    pub(crate) fn nudge_letter(&mut self, text: String) {
        self.desk.nudge = Some(text);
        self.desk_changed();
    }
    fn nudge(&self) -> String {
        if let Some(l) = &self.desk.nudge {
            return l.clone();
        }
        let (id, i) = (&self.desk.invoice, self.invoice());
        let sums = self.sums(id, &i);
        let (part, due) = i.next_part(sums.paid);
        // every part that is late by now, or else the next one
        let left = i.currency().say(part.max(i.late(sums.paid, self.today())));
        let is_part = !i.plan.is_empty();
        let text = self.word(match due {
            Some(d) if d < self.today() && is_part => say::nudge_letter_part_late(self.greeting(&i), &i.number, left, self.at(d)),
            Some(d) if is_part => say::nudge_letter_part(self.greeting(&i), &i.number, left, self.at(d)),
            Some(d) if d < self.today() => say::nudge_letter_late(self.greeting(&i), &i.number, left, self.at(d)),
            Some(d) => say::nudge_letter(self.greeting(&i), &i.number, left, self.at(d)),
            None => say::nudge_letter_no_date(self.greeting(&i), &i.number, left),
        });
        self.with_link(text, id, &i)
    }
    fn nudged(&mut self) {
        let now = self.now;
        self.change_invoice(|i| i.reminded = now);
        let i = self.invoice();
        self.log("askedToPay", About { client: &i.client, piano: &i.piano, ..About::default() });
    }
    pub(crate) fn nudge_send(&mut self, way: &str) {
        let Some(way) = Way::from_id(way) else { return };
        let i = self.invoice();
        let (subject, text) = if way == Way::Call { Default::default() } else { (self.word(say::invoice_number(&i.number)), self.nudge()) };
        if self.reach(&i.client, way, subject, text) {
            self.nudged();
        }
    }
    pub(crate) fn nudge_share(&mut self) {
        let text = self.nudge();
        self.send_page(text);
        self.nudged();
    }

    // ---- what the screens show ----

    /// Who an invoice is for, also once that client is gone.
    pub(super) fn billed(&self, i: &Invoice) -> String {
        self.store.books.clients.get(&i.client).map_or_else(|| i.to.clone(), |c| c.name.clone())
    }
    pub(super) fn invoice_row(&self, id: &str, i: &Invoice, with_client: bool) -> Row {
        let sums = self.sums(id, i);
        let stands = self.stands(i, &sums);
        let (word, tone) = self.standing(id, i, &sums, stands);
        let who = self.billed(i);
        let title = if with_client && !who.is_empty() { Say::Text(who) } else { say::invoice_number(&i.number) };
        let (badge, detail) = match stands {
            Stands::NotSent => (word, say::invoice_number(&i.number)),
            _ if stands.is_open() && i.reminded > 0.0 => (say::due_asked_badge(), word),
            _ => (Say::Nothing, word),
        };
        let amount = if stands.is_open() || stands == Stands::NotSent { sums.left() } else { sums.total };
        Row { id: id.into(), title: self.word(title), detail: self.word(detail), badge: self.word(badge), trailing: self.word(i.currency().say(amount)), tone, selected: false, heading: false }
    }
    pub(super) fn standing(&self, id: &str, i: &Invoice, sums: &Sums, stands: Stands) -> (Say, Tone) {
        let (part, day) = i.next_part(sums.paid);
        let due = day.map(|d| self.at(d));
        let paid = || i.currency().say(sums.paid);
        let next = || i.currency().say(part);
        match (stands, due) {
            (Stands::Open, Some(d)) if !i.plan.is_empty() => (say::invoice_next_part(next(), d), Tone::Plain),
            (Stands::Late, Some(d)) if !i.plan.is_empty() => (say::invoice_next_part_late(i.currency().say(i.late(sums.paid, self.today())), d), Tone::Off),
            (Stands::Cancelled, _) => (say::invoice_cancelled(self.at(self.day_at(i.cancelled))), Tone::Muted),
            (Stands::NotSent, _) => (say::invoice_not_sent(), Tone::Plain),
            (Stands::Open, Some(d)) if sums.paid > 0 => (say::invoice_part_paid(paid(), d), Tone::Plain),
            (Stands::Open, None) if sums.paid > 0 => (say::invoice_part_paid_no_date(paid()), Tone::Plain),
            (Stands::Late, Some(d)) if sums.paid > 0 => (say::invoice_part_paid_late(paid(), d), Tone::Off),
            (Stands::Late, Some(d)) => (say::invoice_late(d), Tone::Off),
            (_, Some(d)) if stands != Stands::Paid => (say::invoice_due(d), Tone::Plain),
            (Stands::Paid, _) if sums.back > 0 && sums.back >= sums.paid => (say::invoice_all_back(), Tone::Muted),
            (Stands::Paid, _) if sums.back > 0 => (say::invoice_some_back(i.currency().say(sums.back)), Tone::Good),
            (Stands::Paid, _) => {
                let last = self.payments_of(id).filter_map(|p| p.1.on).max();
                (last.map_or(say::invoice_paid(), |d| say::invoice_paid_on(self.at(d))), Tone::Good)
            }
            _ => (say::invoice_open(), Tone::Plain),
        }
    }
    pub(super) fn client_options(&self) -> Vec<Choice> {
        let mut all = vec![Choice { id: String::new(), title: self.word(say::client_none()), detail: String::new() }];
        all.extend(self.by_name().into_iter().map(|(id, c)| Choice { id: id.into(), title: c.name.clone(), detail: String::new() }));
        all
    }
    fn line_row(&self, at: usize, l: &Line, currency: &Currency) -> Row {
        let detail = match () {
            () if l.off && l.rate > 0 => money::percent(l.rate),
            () if l.count > 0 && l.count != 100 => say::line_times(number(f64::from(l.count) / 100.0, places(l.count)), currency.say(l.each)),
            () => Say::Nothing,
        };
        let title = if l.text.trim().is_empty() { self.word(say::invoice_line_empty()) } else { l.text.clone() };
        Row { id: at.to_string(), title, detail: self.word(detail), trailing: self.word(currency.say(l.amount)), ..Row::default() }
    }
    pub(super) fn view_invoice(&self, s: &mut InvoiceState) {
        let id = &self.desk.invoice;
        let paper = self.paper_by_id(id).unwrap_or_else(|| Paper::Invoice(Invoice::default()));
        let i = paper.page().clone();
        let currency = i.currency();
        let sums = self.sums(id, &i);
        let stands = self.stands(&i, &sums);
        let money = |amount: i64| self.word(currency.say(amount));
        s.title = self.word(self.paper_name(&paper));
        s.subtitle = self.billed(&i);
        s.client = if self.store.books.clients.contains_key(&i.client) { i.client.clone() } else { String::new() };
        s.client_options = self.client_options();
        s.nameless = self.store.books.shop().name.trim().is_empty();
        s.lines = i.lines.iter().enumerate().map(|(at, l)| self.line_row(at, l, currency)).collect();

        let is_part = sums.paid != 0 && sums.left() > 0;
        s.big = money(if is_part { sums.left() } else { sums.total });
        s.big_title = self.word(if is_part { say::invoice_left() } else { say::invoice_total() });
        let (standing, tone) = self.standing(id, &i, &sums, stands);
        (s.standing, s.tone) = (self.word(standing), tone);
        s.is_changed = !matches!(stands, Stands::Paid | Stands::Cancelled) && i.sent > 0.0 && i.sent_total.is_some_and(|t| t != sums.total);

        let row = |id: &str, title: Say, amount: i64| Row { id: id.into(), title: self.word(title), trailing: money(amount), ..Row::default() };
        s.sums = Vec::new();
        if sums.tax != 0 {
            s.sums.extend([row("before", say::invoice_before_tax(), sums.before_tax), row("tax", tax_line(&i), sums.tax)]);
        }
        if s.sums.len() + i.lines.len() > 1 || sums.paid != 0 {
            s.sums.push(row("total", say::invoice_total(), sums.total));
        }
        if sums.paid != 0 {
            s.sums.push(row("paid", say::invoice_paid_so_far(), -sums.paid));
            if sums.left() != 0 {
                s.sums.push(row("left", if sums.left() > 0 { say::invoice_left() } else { say::invoice_too_much() }, sums.left().abs()));
            }
        }
        s.has_sums = !s.sums.is_empty();
        s.plan = self.plan_rows(&i, sums.paid, self.is_estimate());
        (s.has_plan, s.no_plan) = (!s.plan.is_empty(), s.plan.is_empty());
        s.plan_detail = self.word(self.plan_word(&i));
        s.repeat_title = self.word(if i.repeat.is_empty() || !self.store.books.repeats.contains_key(&i.repeat) { say::repeat_this() } else { say::repeat_open() });
        s.can_repeat = !i.lines.is_empty();
        s.has_paid = self.payments_of(id).next().is_some();
        s.payments = self.payment_rows(id, &i);

        let is_live = stands != Stands::Cancelled;
        s.can_edit = is_live;
        s.can_share = !i.lines.is_empty() && is_live;
        s.share_title = self.word(match stands {
            Stands::Paid => say::invoice_send_receipt(),
            _ if i.sent > 0.0 => say::invoice_send_again(),
            _ => say::invoice_send(),
        });
        s.can_pay = is_live && sums.left() > 0;
        s.can_remind = stands.is_open() && i.sent > 0.0;
        s.number = i.number.clone();
        let day = |d: Option<Day>| d.map_or(String::new(), String::from);
        (s.on, s.due) = (day(i.on), day(i.due));
        s.note = i.note.clone();

        // one that nobody has seen can go; any other is cancelled, so that no number goes missing
        let is_saved = self.store.get::<Invoice>(id).is_some();
        s.can_delete = is_saved && !s.has_paid && (i.sent == 0.0 || !is_live);
        s.can_cancel = is_saved && is_live && !s.can_delete;
        s.is_cancelled = !is_live;
        s.can_delete &= self.desk.asked != Asked::Delete;
        s.can_cancel &= self.desk.asked != Asked::Cancel;
        s.ask_delete = self.desk.asked == Asked::Delete;
        s.ask_cancel = self.desk.asked == Asked::Cancel;
        s.page_title = self.word(match self.pages() {
            1 => Say::Text(s.title.clone()),
            all => say::invoice_page(self.desk.page % all + 1, all),
        });
    }
    pub(super) fn view_items(&self, s: &mut ItemsState) {
        s.title = self.word(if self.is_estimate() { say::estimate_add() } else { say::invoice_add() });
        let i = self.invoice();
        let all = self.prices();
        s.has_many = all.len() >= MANY;
        s.search = self.desk.item_search.clone();
        let shown = all.into_iter().filter(|(_, p)| !s.has_many || finds(&s.search, &[&p.name]));
        s.list = shown.map(|(id, p)| Row { id: id.into(), title: p.name.clone(), trailing: self.word(i.currency().say(p.amount)), ..Row::default() }).collect();
        s.can_take_off = !i.lines.is_empty() && !i.lines.iter().any(|l| l.off);
    }
    pub(super) fn view_line(&self, s: &mut LineState) {
        let i = self.invoice();
        let c = i.currency();
        let line = i.lines.get(self.desk.line).cloned().unwrap_or_default();
        s.title = self.word(if line.off { say::invoice_discount() } else if self.is_estimate() { say::estimate_line() } else { say::invoice_line() });
        (s.is_off, s.is_item) = (line.off, !line.off);
        s.count = if line.count == 0 { 1.0 } else { f64::from(line.count) / 100.0 };
        s.each = c.plain(line.one());
        s.amount = self.word(c.say(line.amount));
        s.unit = c.code.into();
        s.step = c.step();
        s.has_tax = i.tax_rate > 0 && !line.off;
        s.taxed = line.taxed;
        s.off_kind = if line.rate > 0 { "percent" } else { "amount" }.into();
        (s.off_percent, s.off_fixed) = (line.off && line.rate > 0, line.off && line.rate == 0);
        s.off_rate = f64::from(line.rate) / 1000.0;
        s.off_amount = c.plain(line.amount.abs());
        let is_kept = |p: &Price| p.name.trim() == line.text.trim() && p.amount == line.one() && p.taxed == line.taxed;
        s.can_keep = !line.off && !line.text.trim().is_empty() && line.amount != 0 && !self.store.books.prices.values().any(is_kept);
        s.text = line.text;
    }
    pub(super) fn view_nudge(&self, s: &mut NudgeState) {
        let id = &self.desk.invoice;
        let i = self.invoice();
        let sums = self.sums(id, &i);
        let (standing, _) = self.standing(id, &i, &sums, self.stands(&i, &sums));
        s.title = self.word(say::invoice_number(&i.number));
        s.subtitle = self.billed(&i);
        s.text = self.word(if i.reminded > 0.0 { say::nudge_asked(standing, i.reminded) } else { standing });
        s.letter = self.nudge();
        s.ways = self.store.books.clients.get(&i.client).map_or(Vec::new(), |c| self.way_rows(c, true));
    }
}
impl Invoice {
    /// What is taken off stays last.
    fn push(&mut self, line: Line) {
        let at = if line.off { self.lines.len() } else { self.lines.iter().rposition(|l| !l.off).map_or(0, |at| at + 1) };
        self.lines.insert(at, line);
    }
}
impl Line {
    /// What one of it costs.
    fn one(&self) -> i64 {
        if self.count == 0 { self.amount } else { self.each }
    }
}
/// Digits after the mark of so many hundredths: 2, 1.5 or 0.25.
pub(super) fn places(hundredths: u32) -> usize {
    match hundredths {
        h if h % 100 == 0 => 0,
        h if h % 10 == 0 => 1,
        _ => 2,
    }
}
/// `Sales tax, 8.875%`.
pub(super) fn tax_line(i: &Invoice) -> Say {
    let rate = money::percent(i.tax_rate);
    if i.tax.trim().is_empty() { say::invoice_tax(rate) } else { say::two_facts(Say::Text(i.tax.trim().into()), rate) }
}
