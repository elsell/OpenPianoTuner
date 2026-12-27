//! An invoice on paper: who it is from and to, what for, what it comes to, and how to pay it. The PDF and the picture of it on the
//! screen are the same page.

use super::books::{Client, Invoice};
use super::invoices::Paper;
use super::day::Day;
use super::invoices::{Stands, places, tax_line};
use super::money;
use super::pdf::{From, Pdf, Type};
use crate::Core;
use crate::ink::Pen;
use crate::words::{Say, number, say};

const TITLE: Type = Type { size: 22.0, bold: true, gray: 0.1 };
const NAME: Type = Type { size: 13.0, bold: true, gray: 0.1 };
const TEXT: Type = Type { size: 10.0, bold: false, gray: 0.15 };
const STRONG: Type = Type { size: 10.0, bold: true, gray: 0.1 };
const SMALL: Type = Type { size: 8.5, bold: false, gray: 0.4 };
const TOTAL: Type = Type { size: 12.5, bold: true, gray: 0.1 };
const STEP: f32 = 14.0;
/// The square for a phone's camera.
const CODE: f32 = 92.0;

impl Core {
    /// What the file is called.
    pub(super) fn file_name(&self, paper: &Paper) -> Say {
        let i = paper.page();
        let to = self.billed(i);
        if matches!(paper, Paper::Estimate(_)) { say::estimate_file(&i.number, &to) } else { say::invoice_file(&i.number, &to) }
    }
    pub(super) fn print(&self, id: &str, paper: &Paper) -> Vec<u8> {
        self.page(id, paper).finish(&self.word(self.file_name(paper)))
    }
    fn page_on_desk(&self) -> Pdf {
        self.page(&self.desk.invoice, &self.paper_by_id(&self.desk.invoice).unwrap_or_else(|| Paper::Invoice(Invoice::default())))
    }
    pub(super) fn pages(&self) -> usize {
        self.page_on_desk().pages()
    }
    /// The next page of the invoice looked at, and the first after the last.
    pub(crate) fn turn_page(&mut self) {
        self.desk.page = (self.desk.page + 1) % self.pages();
        self.desk_changed();
    }
    pub(crate) fn draw_invoice(&self, pen: &mut Pen) {
        let page = self.page_on_desk();
        page.draw(self.desk.page % page.pages(), pen);
    }

    fn page(&self, id: &str, paper: &Paper) -> Pdf {
        let shop = self.store.books.shop();
        let mut i = paper.page().clone();
        let mut until = None;
        match paper {
            Paper::Invoice(_) => {}
            Paper::Estimate(e) => until = Some(e.until),
            // the one that comes next
            Paper::Repeat(r) => (i.on, i.due) = (r.next, r.next.map(|d| d.plus(i64::from(shop.terms)))),
        }
        let i = &i;
        let is_estimate = until.is_some();
        let sums = self.sums(id, i);
        let stands = self.stands(i, &sums);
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
        let title = match stands {
            _ if is_estimate => say::estimate_word(),
            Stands::Cancelled => say::invoice_word_cancelled(),
            Stands::Paid => say::receipt_word(),
            _ => say::invoice_word(),
        };
        p.words(right, y, From::Right, TITLE, &word(title));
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
        let last = self.payments_of(id).filter(|p| p.1.back_of.is_empty()).filter_map(|p| p.1.on).max();
        let when = match until {
            Some(until) => (word(say::estimate_fact_until()), date(until)),
            None if stands == Stands::Paid => (word(say::invoice_paid()), date(last)),
            None => (word(say::invoice_fact_due()), date(i.next_part(sums.paid).1)),
        };
        let facts = [(word(say::invoice_fact_number()), Some(i.number.clone())), (word(say::invoice_fact_date()), date(i.on)), when];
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
            let more = match () {
                () if line.off && line.rate > 0 => word(money::percent(line.rate)),
                () if line.count > 0 && line.count != 100 => word(say::line_times(number(f64::from(line.count) / 100.0, places(line.count)), i.currency().say(line.each))),
                () => String::new(),
            };
            if y + STEP * (text.len() + 1) as f32 > bottom {
                p.new_page();
                y = head(&mut p, 72.0);
            }
            p.words(right, y, From::Right, TEXT, &money(line.amount));
            y = text.iter().fold(y, |y, line| {
                p.words(left, y, From::Left, TEXT, line);
                y + STEP
            });
            if !more.is_empty() {
                p.words(left, y - 1.0, From::Left, SMALL, &more);
                y += STEP - 2.0;
            }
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
        let tips: i64 = self.payments_of(id).map(|p| p.1.tip).sum();
        if stands == Stands::Cancelled {
            sum(&mut p, TEXT, word(say::invoice_total()), money(sums.total));
        } else if sums.paid == 0 {
            sum(&mut p, TOTAL, word(say::invoice_total()), money(sums.total));
        } else {
            sum(&mut p, TEXT, word(say::invoice_total()), money(sums.total));
            sum(&mut p, TEXT, word(say::invoice_paid_so_far()), money(-sums.paid));
            sum(&mut p, TOTAL, word(say::invoice_left()), money(sums.left().max(0)));
            if tips > 0 {
                sum(&mut p, SMALL, word(say::tip_received()), money(tips));
            }
            if sums.back > 0 {
                sum(&mut p, SMALL, word(say::invoice_given_back()), money(sums.back));
            }
        }
        y += 18.0;

        // the parts it is paid in
        if !i.plan.is_empty() && stands != Stands::Cancelled {
            if y + 40.0 + 16.0 * i.plan.len() as f32 > bottom {
                p.new_page();
                y = 72.0;
            }
            p.words(left, y, From::Left, SMALL, &word(say::payplan_title()));
            p.rule(left, y + 7.0, right, 0.8, 0.3);
            y += 22.0;
            for part in self.plan_rows(i, sums.paid, is_estimate) {
                p.words(left, y, From::Left, TEXT, &part.title);
                p.words(middle, y, From::Left, TEXT, if part.badge.is_empty() { &part.detail } else { &part.badge });
                p.words(right, y, From::Right, TEXT, &part.trailing);
                y += 16.0;
            }
            y += 14.0;
        }

        // how to pay it, with a square for a phone's camera where that can be done
        let is_owed = sums.left() > 0 && stands != Stands::Cancelled && !is_estimate;
        let now = i.next_part(sums.paid).0;
        if let Some(link) = self.venmo_link(i, now).filter(|_| is_owed) {
            if y + CODE + 24.0 > bottom {
                p.new_page();
                y = 72.0;
            }
            p.code(left, y, CODE, &link);
            let (x, width) = (left + CODE + 18.0, right - left - CODE - 18.0);
            let name = self.venmo(i.currency()).unwrap_or_default();
            let mut foot = block(&mut p, x, y + 14.0, width, STRONG, &word(say::venmo_to(&name, i.currency().say(now))));
            foot = block(&mut p, x, foot, width, TEXT, &word(say::venmo_scan()));
            if !shop.venmo_business {
                block(&mut p, x, foot, width, TEXT, &word(say::venmo_mark()));
            }
            p.link(left, y, right - left, CODE, &link);
            y += CODE + 26.0;
        }
        // in the tuner's own words
        for (title, text) in [(say::invoice_how_to_pay(), if is_owed { shop.how_to_pay.trim() } else { "" }), (say::invoice_note(), i.note.trim())] {
            if text.is_empty() {
                continue;
            }
            if y + 60.0 > bottom {
                p.new_page();
                y = 72.0;
            }
            p.words(left, y, From::Left, SMALL, &word(title));
            y = block(&mut p, left, y + STEP, right - left, TEXT, text) + 12.0;
        }
        p
    }
}
