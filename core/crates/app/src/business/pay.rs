//! Being paid: noting what came in and how, with a tip and change, giving money back, and Venmo.
//!
//! The app moves no money and never hears whether any arrived. With Venmo it only writes a link that opens there with the amount filled in;
//! the person looks in Venmo and says themselves that it is there.

use super::activity::About;
use super::books::{Client, Entry, Invoice, Line, Payment, Price};
use super::invoices::{Stands, places};
use super::money::{self, Currency};
use crate::generated::{Choice, PayState, PaymentState, RefundState, Row, Screen, Tone};
use crate::words::{Number, Say, number, say};
use crate::{Contact, Core, Cover, Effect};
use std::fmt::Write;

pub const WAYS: [&str; 6] = ["cash", "venmo", "check", "card", "transfer", "other"];
/// What is written down when money is given back.
pub(super) const GAVE_BACK: &str = "gaveBack";
/// A choice that goes on to a field to type in.
const OWN: &str = "own";
/// The tips there are to offer, in percent.
const TIPS: [[u32; 3]; 4] = [[5, 10, 15], [10, 15, 20], [15, 20, 25], [18, 20, 25]];
/// Notes that a client hands over, in the currency's own money. One without coins counts in hundreds.
const NOTES: [i64; 6] = [1, 5, 10, 20, 50, 100];
const NOTES_SHOWN: usize = 3;

/// A payment being taken: nothing of it is saved until it is noted.
#[derive(Clone, Debug, Default)]
pub struct Till {
    /// What is paid of the invoice now, if not all that is left.
    amount: Option<i64>,
    /// The tip: empty for none, a percentage, or `OWN` with an amount.
    tip: String,
    own_tip: i64,
    how: String,
    /// The cash that was handed over: empty for just enough, an amount, or `OWN` with one.
    given: String,
    own_given: i64,
    note: String,
    /// For work without an invoice: what it was for is picked here.
    quick: bool,
    /// The payment that was noted.
    done: String,
}
/// Money being given back.
#[derive(Clone, Debug, Default)]
pub struct Refund {
    amount: i64,
    how: String,
    note: String,
}

/// A way this app has words for.
pub(super) fn known(how: &str) -> &'static str {
    WAYS.into_iter().find(|w| *w == how).unwrap_or("other")
}

/// The same for a payment that was noted, where it may be that nobody knows any more.
pub(super) fn noted(how: &str) -> &'static str {
    if how.is_empty() { "none" } else { known(how) }
}

// ---- Venmo ----

/// The name in what was typed: `@your-piano-service`, or the address of a profile. None when no name on Venmo looks like that.
fn venmo_name(typed: &str) -> Option<&str> {
    // words-ok: parts of an address
    let after = |t: &'static str| typed.find(t).map(|at| &typed[at + t.len()..]);
    let name = after("venmo.com/u/").or_else(|| after("venmo.com/")).unwrap_or(typed).trim();
    let name = name.strip_prefix('@').unwrap_or(name).split(['?', '/', '#']).next()?;
    let is_right = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (!name.is_empty() && name.len() <= 40 && name.chars().all(is_right)).then_some(name)
}
/// For an address: everything but letters and digits as codes.
fn coded(text: &str) -> String {
    text.bytes().fold(String::new(), |mut all, b| {
        let _ = if b.is_ascii_alphanumeric() { write!(all, "{}", b as char) } else { write!(all, "%{b:02X}") };
        all
    })
}

impl Core {
    /// The tuner's name there, where clients can be asked to use it: Venmo is only for dollars of the United States.
    pub(super) fn venmo(&self, currency: &Currency) -> Option<String> {
        let shop = self.store.books.shop();
        // words-ok: the code of a currency
        (currency.code == "USD").then(|| venmo_name(&shop.venmo).map(str::to_owned)).flatten()
    }
    /// Opens Venmo to pay the tuner this much, with the invoice's number as the note. The note says nothing else, since others may see it there.
    pub(super) fn venmo_link(&self, i: &Invoice, amount: i64) -> Option<String> {
        let (c, name) = (i.currency(), self.venmo(i.currency())?);
        let note = self.word(say::invoice_number(&i.number));
        // words-ok: an address
        (amount > 0).then(|| format!("https://venmo.com/u/{name}?txn=pay&amount={:.*}&note={}", c.places, c.plain(amount), coded(&note)))
    }
    /// What stands over that link. Venmo wants payments for work to go to a business profile, or to be marked by the one who pays.
    pub(super) fn venmo_line(&self) -> Say {
        if self.store.books.shop().venmo_business { say::venmo_pay() } else { say::venmo_pay_marked() }
    }
    pub(crate) fn venmo_try(&mut self) {
        if let Some(name) = venmo_name(&self.store.books.shop().venmo).map(str::to_owned) {
            // words-ok: an address
            self.effects.push(Effect::Reach(Contact::Web { to: format!("https://venmo.com/u/{name}") }));
        }
    }
    pub(super) fn view_venmo(&self, s: &mut crate::generated::ShopState) {
        let shop = self.store.books.shop();
        let name = venmo_name(&shop.venmo);
        s.venmo_business = shop.venmo_business;
        s.has_venmo = name.is_some();
        s.venmo_wrong = name.is_none() && !shop.venmo.trim().is_empty();
        // words-ok: the code of a currency
        s.can_venmo = self.currency().code == "USD";
        s.venmo = shop.venmo;
        s.tips = shop.tips.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
        s.tips_options = vec![Choice { id: String::new(), title: self.word(say::tips_off()), detail: String::new() }];
        s.tips_options.extend(TIPS.map(|t| Choice { id: t.map(|p| p.to_string()).join(" "), title: self.word(Say::Series(t.map(|p| money::percent(p * 1000)).into())), detail: String::new() }));
        let ways = [s.has_venmo && s.can_venmo].into_iter().filter(|on| *on).map(|_| say::paid_how("venmo"));
        let tips = (!shop.tips.is_empty()).then(say::tips_on);
        s.paying = self.word(Say::Series(ways.chain(tips).collect()));
    }
    pub(crate) fn shop_tips(&mut self, value: &str) {
        let tips = TIPS.into_iter().find(|t| t.map(|p| p.to_string()).join(" ") == value).map_or(Vec::new(), Vec::from);
        self.shop_set(|s| s.tips = tips);
    }
}

// ---- taking a payment ----

impl Core {
    fn till_open(&mut self, quick: bool) {
        self.desk.till = Till { quick, ..Till::default() };
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Pay));
    }
    pub(crate) fn pay_open(&mut self) {
        self.till_open(false);
    }
    pub(crate) fn pay_of_visit(&mut self) {
        self.find_invoice_of_visit();
        self.till_open(false);
    }
    /// For work without an invoice. One is made on the way, so that the client can have a receipt.
    pub(crate) fn pay_quick(&mut self) {
        self.invoice_new(Invoice::default(), false);
        self.till_open(true);
    }
    /// The payment is for this invoice after all.
    pub(crate) fn pay_for(&mut self, invoice: &str) {
        self.look_at_invoice(invoice);
        self.desk.till = Till::default();
    }
    pub(crate) fn pay_set(&mut self, change: impl FnOnce(&mut Till)) {
        change(&mut self.desk.till);
        self.desk_changed();
    }
    fn typed(&self, typed: f64) -> i64 {
        self.invoice().currency().read(typed).max(0)
    }
    pub(crate) fn pay_amount(&mut self, typed: f64) {
        let amount = self.typed(typed);
        self.pay_set(|t| t.amount = Some(amount));
    }
    pub(crate) fn pay_tip(&mut self, tip: String) {
        self.pay_set(|t| t.tip = tip);
    }
    pub(crate) fn pay_own_tip(&mut self, typed: f64) {
        let amount = self.typed(typed);
        self.pay_set(|t| t.own_tip = amount);
    }
    pub(crate) fn pay_how(&mut self, how: &str) {
        self.pay_set(|t| t.how = known(how).into());
    }
    pub(crate) fn pay_given(&mut self, given: String) {
        self.pay_set(|t| t.given = given);
    }
    pub(crate) fn pay_own_given(&mut self, typed: f64) {
        let amount = self.typed(typed);
        self.pay_set(|t| t.own_given = amount);
    }
    pub(crate) fn pay_note(&mut self, note: String) {
        self.pay_set(|t| t.note = note);
    }
    /// What the work was, from the price list, or something else at an amount to type.
    pub(crate) fn pay_item(&mut self, price: &str) {
        let line = match self.store.get::<Price>(price) {
            Some(p) => Line { text: p.name.clone(), amount: p.amount, each: p.amount, count: 100, taxed: p.taxed, ..Line::default() },
            None => Line { text: self.word(say::pay_work()), count: 100, taxed: self.store.books.shop().tax_rate > 0, ..Line::default() },
        };
        self.change_fresh(|i| i.lines = vec![line]);
        self.pay_set(|t| t.amount = None);
    }
    pub(crate) fn pay_price(&mut self, typed: f64) {
        let each = self.typed(typed);
        self.change_fresh(|i| {
            if let Some(l) = i.lines.first_mut() {
                (l.each, l.amount) = (each, each);
            }
        });
    }
    pub(crate) fn pay_client(&mut self, client: String) {
        self.change_fresh(|i| i.client = client);
    }
    /// Changes an invoice that is only saved once it is paid.
    fn change_fresh(&mut self, change: impl FnOnce(&mut Invoice)) {
        if let Some((_, i)) = self.desk.fresh.as_mut().filter(|f| f.0 == self.desk.invoice) {
            change(i);
        }
        self.desk_changed();
    }

    /// What is left of the invoice, what is paid of it now, and the tip.
    fn till(&self, i: &Invoice) -> (i64, i64, i64) {
        let t = &self.desk.till;
        let sums = self.sums(&self.desk.invoice, i);
        let left = sums.left().max(0);
        let amount = t.amount.unwrap_or(left);
        let tip = match t.tip.as_str() {
            OWN => t.own_tip,
            // on the work, not on the tax
            percent => percent.parse().map_or(0, |p: u32| money::share(if sums.total == 0 { amount } else { money::part(amount, sums.before_tax, sums.total) }, p * 1000)),
        };
        (left, amount, tip)
    }
    /// Cash that was handed over, when it is more than enough.
    fn change_due(&self, all: i64) -> i64 {
        let t = &self.desk.till;
        let given = if t.given == OWN { t.own_given } else { t.given.parse().unwrap_or(all) };
        if t.how == "cash" { (given - all).max(0) } else { 0 }
    }
    pub(crate) fn pay_done(&mut self) {
        let i = self.invoice();
        let (_, amount, tip) = self.till(&i);
        let t = self.desk.till.clone();
        if t.how.is_empty() || !t.done.is_empty() || amount + tip <= 0 {
            return;
        }
        // one made on the way is saved now, with whose it is
        let to = self.store.get::<Client>(&i.client).cloned();
        self.change_invoice(|i| {
            if let Some(c) = to {
                (i.to, i.to_address) = (c.name, c.address);
            }
        });
        let payment = Payment { invoice: self.desk.invoice.clone(), amount, on: Some(self.today()), how: t.how, tip, note: t.note.trim().into(), at: self.now, ..Payment::default() };
        let id = self.store.new_id();
        self.store.change(&id, |p| *p = payment);
        self.pay_set(|t| t.done = id);
    }
    /// Takes back what was just noted.
    pub(crate) fn pay_undo(&mut self) {
        let id = std::mem::take(&mut self.desk.till.done);
        self.store.remove::<Payment>(&id);
        self.desk_changed();
    }
    pub(crate) fn pay_close(&mut self) {
        self.effects.push(Effect::Back);
    }
    /// The link for a client who isn't here, or whose phone won't read the code.
    pub(crate) fn pay_send_link(&mut self) {
        let i = self.invoice();
        let (_, amount, tip) = self.till(&i);
        let Some(link) = self.venmo_link(&i, amount + tip) else { return };
        let text = format!("{}\n{link}", self.word(self.venmo_line()));
        match self.store.get::<Client>(&i.client).map(|c| c.phone.trim().to_owned()).filter(|p| !p.is_empty()) {
            Some(to) => self.effects.push(Effect::Reach(Contact::Text { to, text })),
            None => self.effects.push(Effect::Share { files: Vec::new(), cover: Cover { subject: self.word(say::invoice_number(&i.number)), text, ..Cover::default() } }),
        }
    }
    /// What the code on the screen says now.
    pub(crate) fn pay_code(&self) -> Option<String> {
        let i = self.invoice();
        let (_, amount, tip) = self.till(&i);
        self.venmo_link(&i, amount + tip)
    }

    fn how_options(&self, currency: &Currency) -> Vec<Choice> {
        // words-ok: the code of a currency
        let here = |w: &&&str| **w != "venmo" || currency.code == "USD";
        WAYS.iter().filter(here).map(|w| Choice { id: (*w).into(), title: self.word(say::paid_how(w)), detail: String::new() }).collect()
    }
    /// Amounts of cash that a client is likely to hand over for this one.
    fn notes(currency: &Currency, all: i64) -> Vec<i64> {
        let unit = if currency.places == 0 { 100 } else { 10i64.pow(currency.places as u32) };
        let mut notes: Vec<i64> = NOTES.iter().map(|n| n * unit).map(|n| (all + n - 1) / n * n).filter(|n| *n > all).collect();
        notes.sort_unstable();
        notes.dedup();
        notes.truncate(NOTES_SHOWN);
        notes
    }
    pub(super) fn view_pay(&self, s: &mut PayState) {
        let t = &self.desk.till;
        let i = self.invoice();
        let c = i.currency();
        let money = |amount: i64| self.word(c.say(amount));
        let option = |id: String, title: Say, detail: Say| Choice { id, title: self.word(title), detail: self.word(detail) };
        let (left, amount, tip) = self.till(&i);
        let all = amount + tip;
        let who = self.billed(&i);
        let number = || say::invoice_number(&i.number);
        s.subtitle = self.word(if t.quick { Say::Text(who) } else if who.is_empty() { number() } else { say::two_facts(Say::Text(who), number()) });
        (s.unit, s.step) = (c.code.into(), c.step());
        s.total = money(all);
        s.total_detail = self.word(match i.worth().1 {
            _ if tip > 0 => say::pay_with_tip(c.say(amount), c.say(tip)),
            tax if t.quick && tax > 0 => say::pay_with_tax(c.say(tax)),
            _ => Say::Nothing,
        });

        s.is_done = !t.done.is_empty();
        s.is_open = !s.is_done;
        s.is_quick = s.is_open && t.quick;
        let has_item = !i.lines.is_empty();
        s.is_part = s.is_open && !t.quick;
        s.item = i.lines.first().map_or(String::new(), |l| self.prices().into_iter().find(|p| p.1.name == l.text).map_or(OWN.into(), |p| p.0.to_owned()));
        s.item_options = self.prices().into_iter().map(|(id, p)| option(id.into(), Say::Text(p.name.clone()), c.say(p.amount))).collect();
        s.item_options.push(option(OWN.into(), say::invoice_add_own(), Say::Nothing));
        s.has_price = s.is_quick && has_item;
        s.price = c.plain(i.lines.first().map_or(0, |l| l.each));
        (s.client, s.client_options) = (i.client.clone(), self.client_options());
        let open = self.invoices(|_| true).into_iter().filter(|i| i.2.is_open());
        s.open_invoices = open.map(|(id, i, _)| self.invoice_row(id, i, true)).collect();
        s.has_open_invoices = s.is_quick && !has_item && !s.open_invoices.is_empty();

        s.amount = c.plain(amount);
        s.rest = self.word(match left - amount {
            0 => Say::Nothing,
            r if r > 0 => say::pay_rest(c.say(r)),
            r => say::pay_too_much(c.say(-r)),
        });
        let is_ready = s.is_open && amount > 0;
        let tips = &self.store.books.shop().tips;
        s.has_tips = is_ready && !tips.is_empty();
        s.tip = t.tip.clone();
        s.tip_options = vec![option(String::new(), say::tip_none(), Say::Nothing)];
        let sums = self.sums(&self.desk.invoice, &i);
        let base = if sums.total == 0 { amount } else { money::part(amount, sums.before_tax, sums.total) };
        s.tip_options.extend(tips.iter().map(|p| option(p.to_string(), money::percent(p * 1000), c.say(money::share(base, p * 1000)))));
        s.tip_options.push(option(OWN.into(), say::tip_own(), Say::Nothing));
        s.has_own_tip = s.has_tips && t.tip == OWN;
        s.own_tip = c.plain(t.own_tip);

        s.can_pick_way = is_ready;
        s.how = t.how.clone();
        s.how_options = self.how_options(c);
        s.has_cash = is_ready && t.how == "cash";
        s.given = t.given.clone();
        s.given_options = vec![option(String::new(), say::cash_exact(), Say::Nothing)];
        s.given_options.extend(Self::notes(c, all).into_iter().map(|n| option(n.to_string(), c.say(n), Say::Nothing)));
        s.given_options.push(option(OWN.into(), say::tip_own(), Say::Nothing));
        if t.given != OWN && !s.given_options.iter().any(|o| o.id == t.given) {
            s.given = String::new(); // the amount was changed since
        }
        s.has_own_given = s.has_cash && t.given == OWN;
        s.own_given = c.plain(t.own_given);
        let change = self.change_due(all);
        s.has_change = s.has_cash && change > 0;
        s.change = self.word(say::cash_change(c.say(change)));

        let venmo = self.venmo(c);
        s.has_code = is_ready && t.how == "venmo" && venmo.is_some();
        s.needs_venmo = is_ready && t.how == "venmo" && venmo.is_none();
        s.code_title = self.word(say::venmo_to(venmo.as_deref().unwrap_or_default(), c.say(all)));
        s.has_note = is_ready && matches!(t.how.as_str(), "check" | "other" | "transfer");
        s.note = t.note.clone();
        s.can_done = is_ready && !t.how.is_empty();
        s.done_title = self.word(say::pay_mark(c.say(all)));

        // what was noted, once it is
        let paid = self.store.books.payments.get(&t.done).cloned().unwrap_or_default();
        s.done_word = self.word(say::pay_marked(c.say(paid.amount + paid.tip), say::paid_how(known(&paid.how))));
        let change = self.change_due(paid.amount + paid.tip);
        s.done_text = self.word(match (change, self.stands(&i, &sums)) {
            (1.., _) => say::cash_change(c.say(change)),
            (_, Stands::Paid) => say::pay_all_paid(),
            _ => say::pay_rest(c.say(sums.left())),
        });
    }

    // ---- one that was noted ----

    /// From its invoice, or from a list of payments, where the invoice comes with it.
    pub(crate) fn payment_open(&mut self, id: &str) {
        let Some(invoice) = self.store.get::<Payment>(id).map(|p| p.invoice.clone()) else { return };
        if invoice != self.desk.invoice {
            self.look_at_invoice(&invoice);
        }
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
    /// Money given back is written down as less than nothing, and shown as an amount.
    fn payment_read(&self, typed: f64) -> i64 {
        let amount = self.invoice().currency().read(typed);
        if self.payment().back_of.is_empty() { amount } else { -amount.abs() }
    }
    pub(crate) fn payment_on_desk(&self) -> &str {
        &self.desk.payment
    }
    fn payment(&self) -> Payment {
        self.store.get::<Payment>(&self.desk.payment).cloned().unwrap_or_default()
    }
    pub(crate) fn payment_amount(&mut self, typed: f64) {
        let amount = self.payment_read(typed);
        self.payment_set(|p| p.amount = amount);
    }
    pub(crate) fn payment_tip(&mut self, typed: f64) {
        let tip = self.payment_read(typed);
        self.payment_set(|p| p.tip = tip);
    }
    pub(crate) fn payment_fee(&mut self, typed: f64) {
        let fee = self.typed(typed);
        self.payment_set(|p| p.fee = fee);
    }
    /// Lets go of a payment that was a mistake, with what was given back of it. Nothing says any more that it was given back, either.
    pub(crate) fn payment_remove(&mut self) {
        let id = std::mem::take(&mut self.desk.payment);
        let books = &self.store.books;
        // without one, every payment would look like money given back of it
        if !books.payments.contains_key(&id) {
            return;
        }
        let gone: Vec<(String, Payment)> = books.payments.iter().filter(|p| *p.0 == id || p.1.back_of == id).map(|p| (p.0.clone(), p.1.clone())).collect();
        let is_about = |e: &Entry| e.what == GAVE_BACK && gone.iter().any(|(_, p)| !p.back_of.is_empty() && p.at == e.at && p.amount + p.tip == -e.amount);
        let entries: Vec<String> = books.entries.iter().filter(|e| is_about(e.1)).map(|e| e.0.clone()).collect();
        for (one, _) in &gone {
            self.store.remove::<Payment>(one);
        }
        for one in &entries {
            self.store.remove::<Entry>(one);
        }
        self.desk_changed();
        self.effects.push(Effect::Back);
    }
    /// What it means to delete the payment looked at.
    pub(crate) fn what_goes(&self) -> Say {
        let (p, i) = (self.payment(), self.invoice());
        let money = |amount: i64| i.currency().say(amount);
        if !p.back_of.is_empty() {
            return say::ask_refund_text(money(-p.amount - p.tip));
        }
        let mut sums = self.sums(&p.invoice, &i);
        sums.paid -= p.amount;
        let number = &i.number;
        let then = match self.stands(&i, &sums) {
            Stands::Cancelled => None,
            Stands::Paid => Some(say::ask_payment_still_paid(number)),
            Stands::NotSent => Some(say::ask_payment_not_sent(number)),
            Stands::Open | Stands::Late => Some(say::ask_payment_owed(number, money(sums.left()))),
        };
        let has_backs = self.store.books.payments.values().any(|b| b.back_of == self.desk.payment);
        let more = [has_backs.then(say::ask_payment_with_refunds), then];
        more.into_iter().flatten().fold(say::ask_payment_text(money(p.amount + p.tip)), say::two_sentences)
    }
    /// What can still be given back of a payment: of the invoice, and of the tip.
    fn returnable(&self, id: &str, p: &Payment) -> (i64, i64) {
        let backs = || self.store.books.payments.values().filter(|b| b.back_of == id);
        let of = |all: i64, back: i64| (all + back).max(0);
        (of(p.amount, backs().map(|b| b.amount).sum()), of(p.tip, backs().map(|b| b.tip).sum()))
    }
    pub(super) fn payment_rows(&self, id: &str, i: &Invoice) -> Vec<Row> {
        let mut payments: Vec<_> = self.payments_of(id).collect();
        payments.sort_by(|a, b| a.1.on.cmp(&b.1.on).then(a.1.at.total_cmp(&b.1.at)));
        payments.into_iter().map(|(id, p)| self.payment_row(id, p, i, false)).collect()
    }
    /// One payment in a list, under who paid it or, on its invoice, under how.
    pub(super) fn payment_row(&self, id: &str, p: &Payment, i: &Invoice, with_client: bool) -> Row {
        let how = say::paid_how(noted(&p.how));
        let is_back = !p.back_of.is_empty();
        let how = if is_back { say::given_back(how) } else { how };
        let day = p.on.map(|d| Say::Date(self.at(d)));
        let how_and_when = || day.clone().map_or(how.clone(), |d| say::two_facts(how.clone(), d));
        let who = self.billed(i);
        let (title, detail) = match () {
            () if !with_client => (how.clone(), day.clone().unwrap_or_default()),
            () if who.is_empty() => (say::invoice_number(&i.number), how_and_when()),
            () => (Say::Text(who), how_and_when()),
        };
        Row {
            id: id.to_owned(),
            title: self.word(title),
            detail: self.word(if p.tip > 0 { say::two_facts(detail, say::with_tip(i.currency().say(p.tip))) } else { detail }),
            trailing: self.word(i.currency().say(p.amount + p.tip)),
            tone: if is_back { Tone::Muted } else { Tone::Plain },
            ..Row::default()
        }
    }
    pub(super) fn view_payment(&self, s: &mut PaymentState) {
        let i = self.invoice();
        let c = i.currency();
        let p = self.payment();
        let who = self.billed(&i);
        let number = say::invoice_number(&i.number);
        s.subtitle = self.word(if who.is_empty() { number } else { say::two_facts(Say::Text(who), number) });
        let is_back = !p.back_of.is_empty();
        s.is_in = !is_back;
        s.title = self.word(if is_back { say::payment_back() } else { say::payment_in() });
        // an old one can stand below 0 without having been given back
        let shown = |amount: i64| c.plain(if is_back { amount.abs() } else { amount });
        (s.amount, s.tip, s.fee) = (shown(p.amount), shown(p.tip), c.plain(p.fee));
        (s.unit, s.step) = (c.code.into(), c.step());
        s.how = noted(&p.how).into();
        s.how_options = self.how_options(c);
        s.how_options.extend(p.how.is_empty().then(|| Choice { id: "none".into(), title: self.word(say::paid_how("none")), detail: String::new() }));
        s.on = p.on.map_or(String::new(), String::from);
        s.note = p.note.clone();
        s.can_give_back = s.is_in && self.returnable(&self.desk.payment, &p) != (0, 0);
        s.remove_title = self.word(if is_back { say::payment_remove_back() } else { say::payment_remove() });
        s.remove_why = if is_back { String::new() } else { self.word(say::payment_remove_why()) };
    }

    // ---- giving money back ----

    pub(crate) fn refund_open(&mut self) {
        self.refund_start();
        self.effects.push(Effect::Open(Screen::Refund));
    }
    /// It begins with all that can be given back, the way it came.
    pub(crate) fn refund_start(&mut self) {
        let p = self.payment();
        let (amount, tip) = self.returnable(&self.desk.payment, &p);
        self.desk.refund = Refund { amount: amount + tip, how: known(&p.how).into(), note: String::new() };
        self.desk_changed();
    }
    pub(crate) fn refund_set(&mut self, change: impl FnOnce(&mut Refund)) {
        change(&mut self.desk.refund);
        self.desk_changed();
    }
    pub(crate) fn refund_amount(&mut self, typed: f64) {
        let amount = self.typed(typed);
        self.refund_set(|r| r.amount = amount);
    }
    pub(crate) fn refund_how(&mut self, how: &str) {
        self.refund_set(|r| r.how = known(how).into());
    }
    pub(crate) fn refund_note(&mut self, note: String) {
        self.refund_set(|r| r.note = note);
    }
    pub(crate) fn refund_done(&mut self) {
        let of = self.desk.payment.clone();
        let p = self.payment();
        let (amount, tip) = self.returnable(&of, &p);
        let r = std::mem::take(&mut self.desk.refund);
        if r.amount <= 0 || r.amount > amount + tip {
            return;
        }
        // the work first, and the tip only when that isn't enough
        let from_work = r.amount.min(amount);
        let back = Payment { invoice: p.invoice, amount: -from_work, tip: from_work - r.amount, on: Some(self.today()), how: r.how, note: r.note.trim().into(), at: self.now, back_of: of, ..Payment::default() };
        let id = self.store.new_id();
        self.store.change(&id, |p| *p = back);
        let i = self.invoice();
        self.log(GAVE_BACK, About { client: &i.client, piano: &i.piano, money: Some((r.amount, i.currency())), ..About::default() });
        // the payment under it too: what counts now is the invoice
        self.effects.extend([Effect::Back, Effect::Back]);
    }
    pub(super) fn view_refund(&self, s: &mut RefundState) {
        let c = self.invoice().currency();
        let (r, p) = (&self.desk.refund, self.payment());
        let (amount, tip) = self.returnable(&self.desk.payment, &p);
        s.amount = c.plain(r.amount);
        (s.unit, s.step) = (c.code.into(), c.step());
        (s.how, s.how_options, s.note) = (r.how.clone(), self.how_options(c), r.note.clone());
        s.most = self.word(say::refund_most(c.say(amount + tip)));
        s.can_done = r.amount > 0 && r.amount <= amount + tip;
        s.done_title = self.word(say::refund_mark(c.say(r.amount)));
    }
}

/// `2 payments`, for the reports.
pub(super) fn times(count: usize) -> Say {
    say::payments(count)
}
/// So many of a thing, in hundredths.
pub(super) fn count_of(hundredths: i64) -> Number {
    number(hundredths as f64 / 100.0, places((hundredths % 100) as u32))
}
