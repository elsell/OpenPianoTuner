//! Invoices: made from a visit with a tap or two, handed over as a PDF, and what was paid for them.

use super::activity::About;
use super::books::{Client, Invoice, Line, MAIN, Payment, Price, Shop};
use super::day::Day;
use super::money::{self, Currency};
use super::pdf::{From, Pdf, Type};
use crate::addresses::Whose;
use crate::generated::{Choice, InvoiceState, LineState, PaymentState, Row, Screen, Tone};
use crate::words::{Say, say};
use crate::{Core, Effect, File};

/// The first invoice's number.
const FIRST: u64 = 1001;
pub const WAYS_TO_PAY: [&str; 5] = ["cash", "check", "card", "transfer", "other"];
/// The choice that begins a line of its own.
const OWN: &str = "own";

/// What an invoice comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sums {
    pub before_tax: i64,
    pub tax: i64,
    pub total: i64,
    pub paid: i64,
}
impl Sums {
    pub fn left(&self) -> i64 {
        self.total - self.paid
    }
}
/// Where an invoice stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stands {
    NotSent,
    Open,
    Late,
    Paid,
}

impl Invoice {
    pub fn currency(&self) -> &'static Currency {
        money::by_code(&self.currency)
    }
}

impl Core {
    pub(super) fn invoice(&self) -> Invoice {
        self.store.get(&self.desk.invoice).cloned().unwrap_or_default()
    }
    pub(super) fn payments_of<'a>(&'a self, invoice: &'a str) -> impl Iterator<Item = (&'a String, &'a Payment)> {
        self.store.books.payments.iter().filter(move |p| p.1.invoice == invoice)
    }
    pub(super) fn sums(&self, id: &str, i: &Invoice) -> Sums {
        let before_tax = i.lines.iter().map(|l| l.amount).sum();
        let tax = money::share(i.lines.iter().filter(|l| l.taxed).map(|l| l.amount).sum(), i.tax_rate);
        Sums { before_tax, tax, total: before_tax + tax, paid: self.payments_of(id).map(|p| p.1.amount).sum() }
    }
    pub(super) fn stands(&self, i: &Invoice, sums: &Sums) -> Stands {
        match () {
            () if sums.left() <= 0 && (sums.paid > 0 || i.sent > 0.0) => Stands::Paid,
            () if i.sent == 0.0 => Stands::NotSent,
            () if i.due.is_some_and(|d| d < self.today()) => Stands::Late,
            () => Stands::Open,
        }
    }
    fn change_invoice(&mut self, change: impl FnOnce(&mut Invoice)) {
        let id = self.desk.invoice.clone();
        if self.store.get::<Invoice>(&id).is_some() {
            self.store.change(&id, change);
        }
    }

    // ---- making one ----

    pub(crate) fn invoice_open(&mut self, id: &str) {
        self.desk.invoice = id.to_owned();
        (self.desk.ask_delete, self.desk.line) = (false, 0);
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Invoice));
    }
    /// The invoice of the visit looked at: the one there is, or a new one with what is usually charged.
    pub(crate) fn invoice_of_visit(&mut self) {
        let (piano, visit) = self.visit_on_desk();
        let (piano, visit, tuned) = (piano.id.clone(), visit.id.clone(), self.is_tuning(visit));
        let there = self.store.books.invoices.iter().find(|i| i.1.visit == visit).map(|i| i.0.clone());
        if let Some(id) = there {
            return self.invoice_open(&id);
        }
        let client = self.owner(&piano).map_or(String::new(), |o| o.0.to_owned());
        self.invoice_new(Invoice { client, piano, visit, ..Invoice::default() }, tuned);
    }
    pub(crate) fn invoice_of_client(&mut self) {
        let client = self.desk.client.clone();
        self.invoice_new(Invoice { client, ..Invoice::default() }, false);
    }
    fn invoice_new(&mut self, about: Invoice, tuned: bool) {
        let shop = self.store.books.shop();
        let today = self.today();
        let last = self.store.books.invoices.values().filter_map(|i| i.number.trim().parse::<u64>().ok()).max();
        // what was charged for this piano last time, or the first thing on the price list
        let before = self.store.books.invoices.values().filter(|i| tuned && i.piano == about.piano && !i.lines.is_empty()).max_by_key(|i| i.on);
        let lines = match (before, self.prices().first()) {
            (Some(i), _) => i.lines[..1].to_vec(),
            (None, Some((_, p))) if tuned => vec![Line { text: p.name.clone(), amount: p.amount, taxed: p.taxed }],
            (None, _) if tuned => vec![Line { text: self.word(say::invoice_tuning()), amount: 0, taxed: true }],
            _ => Vec::new(),
        };
        let invoice = Invoice {
            number: last.map_or(FIRST, |l| l + 1).to_string(),
            on: Some(today),
            due: Some(today.plus(i64::from(shop.terms))),
            lines,
            tax: shop.tax,
            tax_rate: shop.tax_rate,
            currency: self.currency().code.into(),
            ..about
        };
        let id = self.store.new_id();
        self.store.change(&id, |i| *i = invoice);
        self.invoice_open(&id);
    }
    pub(crate) fn invoice_set(&mut self, change: impl FnOnce(&mut Invoice)) {
        self.change_invoice(change);
    }
    pub(crate) fn invoice_ask_delete(&mut self, ask: bool) {
        self.desk.ask_delete = ask;
        self.desk_changed();
    }
    pub(crate) fn invoice_delete(&mut self) {
        let id = std::mem::take(&mut self.desk.invoice);
        for payment in self.payments_of(&id).map(|p| p.0.clone()).collect::<Vec<_>>() {
            self.store.remove::<Payment>(&payment);
        }
        self.store.remove::<Invoice>(&id);
        self.invoice_ask_delete(false);
        self.effects.push(Effect::Back);
    }

    // ---- its lines ----

    /// Adds something from the price list, or a line of its own to fill in.
    pub(crate) fn invoice_add(&mut self, price: &str) {
        let new = match self.store.get::<Price>(price) {
            Some(p) => Line { text: p.name.clone(), amount: p.amount, taxed: p.taxed },
            None if price == OWN => Line { taxed: true, ..Line::default() },
            None => return,
        };
        let at = self.invoice().lines.len();
        self.change_invoice(|i| i.lines.push(new));
        if price == OWN {
            self.line_open(at);
        }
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
    pub(crate) fn line_amount(&mut self, typed: f64) {
        let amount = self.invoice().currency().read(typed);
        self.line_set(|l| l.amount = amount);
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
        self.store.change(&id, |p: &mut Price| (p.name, p.amount, p.taxed) = (line.text.trim().into(), line.amount, line.taxed));
    }

    // ---- handing it over, and being paid ----

    pub(crate) fn invoice_share(&mut self) {
        let (id, now) = (self.desk.invoice.clone(), self.now);
        let Some(i) = self.store.get::<Invoice>(&id).cloned() else { return };
        let to = self.store.get::<Client>(&i.client).cloned();
        self.change_invoice(|i| {
            i.sent = now;
            if let Some(c) = to {
                (i.to, i.to_address) = (c.name, c.address);
            }
        });
        if i.sent == 0.0 {
            let money = Some((self.sums(&id, &i).total, i.currency()));
            self.log("invoiced", About { client: &i.client, piano: &i.piano, money, ..About::default() });
        }
        let i = self.invoice();
        let name = format!("{}.pdf", self.word(say::invoice_file(&i.number, &i.to)).replace(['/', '\\', ':'], "-"));
        let data = self.print(&id, &i);
        self.effects.push(Effect::Share(vec![File { name, data }]));
    }
    /// Notes that all that is left was paid, this way and today.
    pub(crate) fn invoice_pay(&mut self, how: &str) {
        if !WAYS_TO_PAY.contains(&how) {
            return;
        }
        let i = self.invoice();
        let left = self.sums(&self.desk.invoice, &i).left();
        let payment = Payment { invoice: self.desk.invoice.clone(), amount: left, on: Some(self.today()), how: how.into(), at: self.now, changed: 0.0 };
        let id = self.store.new_id();
        self.store.change(&id, |p| *p = payment);
    }
    pub(crate) fn payment_open(&mut self, id: &str) {
        self.desk.payment = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Payment));
    }
    pub(crate) fn payment_set(&mut self, change: impl FnOnce(&mut Payment)) {
        let id = self.desk.payment.clone();
        if self.store.get::<Payment>(&id).is_some() {
            self.store.change(&id, change);
        }
    }
    pub(crate) fn payment_amount(&mut self, typed: f64) {
        let amount = self.invoice().currency().read(typed);
        self.payment_set(|p| p.amount = amount);
    }
    pub(crate) fn payment_remove(&mut self) {
        let id = std::mem::take(&mut self.desk.payment);
        self.store.remove::<Payment>(&id);
        self.effects.push(Effect::Back);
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
        let (badge, detail) = if stands == Stands::NotSent { (word, say::invoice_number(&i.number)) } else { (Say::Nothing, word) };
        let amount = if stands == Stands::Paid { sums.total } else { sums.left() };
        Row { id: id.into(), title: self.word(title), detail: self.word(detail), badge: self.word(badge), trailing: self.word(i.currency().say(amount)), tone, selected: false, heading: false }
    }
    fn standing(&self, id: &str, i: &Invoice, sums: &Sums, stands: Stands) -> (Say, Tone) {
        let due = i.due.map_or(self.today(), |d| d);
        match stands {
            Stands::NotSent => (say::invoice_not_sent(), Tone::Plain),
            Stands::Open if sums.paid > 0 => (say::invoice_part_paid(i.currency().say(sums.paid), self.at(due)), Tone::Plain),
            Stands::Open => (say::invoice_due(self.at(due)), Tone::Plain),
            Stands::Late => (say::invoice_late(self.at(due)), Tone::Off),
            Stands::Paid => {
                let last = self.payments_of(id).filter_map(|p| p.1.on).max();
                (last.map_or(say::invoice_paid(), |d| say::invoice_paid_on(self.at(d))), Tone::Good)
            }
        }
    }
    pub(super) fn view_invoice(&self, s: &mut InvoiceState) {
        let id = &self.desk.invoice;
        let i = self.invoice();
        let currency = i.currency();
        let sums = self.sums(id, &i);
        let stands = self.stands(&i, &sums);
        let money = |amount: i64| self.word(currency.say(amount));
        s.title = self.word(say::invoice_number(&i.number));
        s.subtitle = self.billed(&i);
        s.no_client = s.subtitle.is_empty();
        s.nameless = self.store.books.shop().name.trim().is_empty();
        s.lines = i.lines.iter().enumerate().map(|(at, l)| Row { id: at.to_string(), title: if l.text.trim().is_empty() { self.word(say::invoice_line_empty()) } else { l.text.clone() }, trailing: money(l.amount), ..Row::default() }).collect();
        s.add = String::new();
        s.add_options = vec![Choice { id: String::new(), title: self.word(say::invoice_add()), detail: String::new() }];
        s.add_options.extend(self.prices().into_iter().map(|(id, p)| Choice { id: id.into(), title: self.word(say::price_and_amount(&p.name, currency.say(p.amount))), detail: String::new() }));
        s.add_options.push(Choice { id: OWN.into(), title: self.word(say::invoice_add_own()), detail: String::new() });
        s.has_tax = sums.tax != 0;
        s.before_tax = money(sums.before_tax);
        s.tax_name = self.word(tax_line(&i));
        s.tax = money(sums.tax);
        s.total = money(sums.total);
        s.has_paid = sums.paid != 0;
        s.left = money(sums.left());
        let (standing, tone) = self.standing(id, &i, &sums, stands);
        (s.standing, s.tone) = (self.word(standing), tone);
        s.can_share = !i.lines.is_empty();
        s.can_pay = sums.left() > 0;
        s.pay = String::new();
        s.pay_options = vec![Choice { id: String::new(), title: self.word(say::pay_not_yet()), detail: String::new() }];
        s.pay_options.extend(self.ways_to_pay());
        let mut payments: Vec<_> = self.payments_of(id).collect();
        payments.sort_by_key(|p| p.1.on);
        s.payments = payments.into_iter().map(|(id, p)| Row { id: id.clone(), title: self.word(say::paid_how(known(&p.how))), detail: p.on.map_or(String::new(), |d| self.word(Say::Date(self.at(d)))), trailing: money(p.amount), ..Row::default() }).collect();
        s.number = i.number.clone();
        let day = |d: Option<Day>| d.map_or(String::new(), String::from);
        (s.on, s.due) = (day(i.on), day(i.due));
        s.note = i.note.clone();
        s.ask_delete = self.desk.ask_delete;
    }
    fn ways_to_pay(&self) -> impl Iterator<Item = Choice> + '_ {
        WAYS_TO_PAY.into_iter().map(|w| Choice { id: w.into(), title: self.word(say::paid_how(w)), detail: String::new() })
    }
    pub(super) fn view_line(&self, s: &mut LineState) {
        let i = self.invoice();
        let line = i.lines.get(self.desk.line).cloned().unwrap_or_default();
        s.amount = i.currency().plain(line.amount);
        s.unit = i.currency().code.into();
        s.step = i.currency().step();
        s.has_tax = i.tax_rate > 0;
        s.taxed = line.taxed;
        let is_kept = |p: &Price| p.name.trim() == line.text.trim() && p.amount == line.amount && p.taxed == line.taxed;
        s.can_keep = !line.text.trim().is_empty() && line.amount != 0 && !self.store.books.prices.values().any(is_kept);
        s.text = line.text;
    }
    pub(super) fn view_payment(&self, s: &mut PaymentState) {
        let currency = self.invoice().currency();
        let p = self.store.get::<Payment>(&self.desk.payment).cloned().unwrap_or_default();
        s.amount = currency.plain(p.amount);
        s.unit = currency.code.into();
        s.step = currency.step();
        s.how = known(&p.how).into();
        s.how_options = self.ways_to_pay().collect();
        s.on = p.on.map_or(String::new(), String::from);
    }

    // ---- on paper ----

    pub(super) fn print(&self, id: &str, i: &Invoice) -> Vec<u8> {
        const TITLE: Type = Type { size: 22.0, bold: true, gray: 0.1 };
        const NAME: Type = Type { size: 13.0, bold: true, gray: 0.1 };
        const TEXT: Type = Type { size: 10.0, bold: false, gray: 0.15 };
        const STRONG: Type = Type { size: 10.0, bold: true, gray: 0.1 };
        const SMALL: Type = Type { size: 8.5, bold: false, gray: 0.4 };
        const TOTAL: Type = Type { size: 12.5, bold: true, gray: 0.1 };
        const STEP: f32 = 14.0;
        let shop = self.store.books.shop();
        let sums = self.sums(id, i);
        let word = |s: Say| self.word(s);
        let money = |amount: i64| word(i.currency().say(amount));
        let mut p = Pdf::new(self.paper());
        let (left, right, bottom) = (54.0, p.width - 54.0, p.height - 60.0);
        let middle = left + (right - left) * 0.52;
        let block = |p: &mut Pdf, x: f32, mut y: f32, width: f32, t: Type, text: &str| {
            for line in Pdf::lines(text, t, width) {
                p.words(x, y, From::Left, t, &line);
                y += STEP;
            }
            y
        };

        // who it is from, and what it is
        let mut y = 72.0;
        p.words(right, y, From::Right, TITLE, &word(say::invoice_word()));
        let mut ours = y - 4.0;
        if !shop.name.trim().is_empty() {
            for line in Pdf::lines(shop.name.trim(), NAME, middle - left) {
                p.words(left, ours, From::Left, NAME, &line);
                ours += 17.0;
            }
        }
        let contact = [shop.address.trim(), shop.phone.trim(), shop.email.trim(), shop.tax_number.trim()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
        ours = block(&mut p, left, ours, middle - left, TEXT, &contact);
        let date = |d: Option<Day>| d.map(|d| word(Say::Date(self.at(d))));
        let facts = [(word(say::invoice_fact_number()), Some(i.number.clone())), (word(say::invoice_fact_date()), date(i.on)), (word(say::invoice_fact_due()), date(i.due))];
        let mut theirs = y + 24.0;
        for (name, value) in facts.into_iter().filter_map(|(n, v)| Some((n, v.filter(|v| !v.is_empty())?))) {
            p.words(right - 90.0, theirs, From::Right, SMALL, &name);
            p.words(right, theirs, From::Right, TEXT, &value);
            theirs += STEP;
        }
        y = ours.max(theirs) + 22.0;

        // who it is to, and for which piano
        let client = self.store.get::<Client>(&i.client);
        let (to, address) = client.map_or((i.to.as_str(), i.to_address.as_str()), |c| (c.name.as_str(), c.address.as_str()));
        let mut foot = y;
        if !to.is_empty() {
            p.words(left, y, From::Left, SMALL, &word(say::invoice_to()));
            foot = block(&mut p, left, y + STEP, middle - left - 12.0, STRONG, to);
            foot = block(&mut p, left, foot, middle - left - 12.0, TEXT, address.trim());
        }
        if let Some(piano) = self.store.piano_by_id(&i.piano) {
            let card = self.card(&i.piano);
            let serial = if card.serial.trim().is_empty() { String::new() } else { word(say::invoice_serial(card.serial.trim())) };
            let about = [piano.name.trim(), card.maker.trim(), &serial].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            p.words(middle, y, From::Left, SMALL, &word(say::invoice_piano()));
            foot = foot.max(block(&mut p, middle, y + STEP, right - middle, TEXT, &about));
        }
        y = foot + 24.0;

        // what it is for
        let head = |p: &mut Pdf, y: f32| {
            p.words(left, y, From::Left, SMALL, &word(say::invoice_what()));
            p.words(right, y, From::Right, SMALL, &word(say::invoice_amount()));
            p.rule(left, y + 7.0, right, 0.8, 0.3);
            y + 24.0
        };
        y = head(&mut p, y);
        for line in &i.lines {
            let text = Pdf::lines(line.text.trim(), TEXT, right - left - 110.0);
            if y + STEP * text.len() as f32 > bottom {
                p.new_page();
                y = head(&mut p, 72.0);
            }
            p.words(right, y, From::Right, TEXT, &money(line.amount));
            y = text.iter().fold(y, |y, line| {
                p.words(left, y, From::Left, TEXT, line);
                y + STEP
            });
            p.rule(left, y - 4.0, right, 0.4, 0.8);
            y += 10.0;
        }

        // what it comes to
        if y + 120.0 > bottom {
            p.new_page();
            y = 72.0;
        }
        y += 4.0;
        let mut sum = |p: &mut Pdf, t: Type, name: String, amount: String| {
            p.words(right - 110.0, y, From::Right, t, &name);
            p.words(right, y, From::Right, t, &amount);
            y += if t.size > 11.0 { 20.0 } else { 16.0 };
        };
        if sums.tax != 0 {
            sum(&mut p, TEXT, word(say::invoice_before_tax()), money(sums.before_tax));
            sum(&mut p, TEXT, word(tax_line(i)), money(sums.tax));
        }
        if sums.paid != 0 {
            sum(&mut p, TEXT, word(say::invoice_total()), money(sums.total));
            sum(&mut p, TEXT, word(say::invoice_paid_so_far()), money(-sums.paid));
        }
        let last = if sums.paid == 0 { say::invoice_total() } else { say::invoice_left() };
        sum(&mut p, TOTAL, word(last), money(sums.left()));
        y += 18.0;

        // in the tuner's own words
        for (title, text) in [(say::invoice_how_to_pay(), shop.how_to_pay.trim()), (say::invoice_note(), i.note.trim())] {
            if text.is_empty() || title == say::invoice_how_to_pay() && sums.left() <= 0 {
                continue;
            }
            if y + 60.0 > bottom {
                p.new_page();
                y = 72.0;
            }
            p.words(left, y, From::Left, SMALL, &word(title));
            y = block(&mut p, left, y + STEP, right - left, TEXT, text) + 12.0;
        }
        p.finish(&word(say::invoice_file(&i.number, to)))
    }
}

/// `Sales tax, 8.875%`.
fn tax_line(i: &Invoice) -> Say {
    let rate = money::percent(i.tax_rate);
    if i.tax.trim().is_empty() { say::invoice_tax(rate) } else { say::two_facts(Say::Text(i.tax.trim().into()), rate) }
}
/// A way this app has words for.
pub(super) fn known(how: &str) -> &'static str {
    WAYS_TO_PAY.into_iter().find(|w| *w == how).unwrap_or("other")
}

// ---- the business itself, and its prices ----

impl Core {
    pub(super) fn prices(&self) -> Vec<(&str, &Price)> {
        let mut all: Vec<(&str, &Price)> = self.store.books.prices.iter().map(|(id, p)| (id.as_str(), p)).collect();
        // ids grow with time, so what was added first stays first
        all.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.0.cmp(b.0)));
        all
    }
    pub(crate) fn shop_set(&mut self, change: impl FnOnce(&mut Shop)) {
        self.store.change(MAIN, change);
    }
    pub(crate) fn price_open(&mut self, id: &str) {
        self.desk.price = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Price));
    }
    pub(crate) fn price_add(&mut self) {
        let id = self.store.new_id();
        self.store.change(&id, |_: &mut Price| {});
        self.price_open(&id);
    }
    pub(crate) fn price_set(&mut self, change: impl FnOnce(&mut Price)) {
        let id = self.desk.price.clone();
        if self.store.get::<Price>(&id).is_some() {
            self.store.change(&id, change);
        }
    }
    pub(crate) fn price_amount(&mut self, typed: f64) {
        let amount = self.currency().read(typed);
        self.price_set(|p| p.amount = amount);
    }
    pub(crate) fn price_remove(&mut self) {
        let id = std::mem::take(&mut self.desk.price);
        self.store.remove::<Price>(&id);
        self.effects.push(Effect::Back);
    }
    pub(super) fn view_shop(&self, s: &mut crate::generated::ShopState) {
        let shop = self.store.books.shop();
        let currency = self.currency();
        s.prices = self.prices().into_iter().map(|(id, p)| Row { id: id.into(), title: if p.name.trim().is_empty() { self.word(say::invoice_line_empty()) } else { p.name.clone() }, trailing: self.word(currency.say(p.amount)), ..Row::default() }).collect();
        s.currency = currency.code.into();
        s.currency_options = money::currencies().map(|c| Choice { id: c.code.into(), title: c.code.into(), detail: String::new() }).collect();
        s.tax_rate = f64::from(shop.tax_rate) / 1000.0;
        s.has_tax = shop.tax_rate > 0;
        s.terms = shop.terms.to_string();
        s.terms_options = [0, 7, 14, 30, 45, 60].map(|d: usize| Choice { id: d.to_string(), title: self.word(if d == 0 { say::terms_at_once() } else { say::terms_days(d) }), detail: String::new() }).into();
        (s.name, s.address, s.phone, s.email) = (shop.name, shop.address, shop.phone, shop.email);
        s.address_rows = self.address_rows(Whose::Own);
        (s.tax_number, s.tax, s.how_to_pay) = (shop.tax_number, shop.tax, shop.how_to_pay);
        let p = self.store.get::<Price>(&self.desk.price).cloned().unwrap_or_default();
        (s.price_name, s.price_amount, s.price_taxed) = (p.name, currency.plain(p.amount), p.taxed);
        s.price_unit = currency.code.into();
        s.price_step = currency.step();
    }
}
