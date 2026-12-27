//! What came in and what is still open, month by month.

use super::books::Invoice;
use super::invoices::Stands;
use super::money::{self, Currency};
use crate::generated::{EarningsState, Row};
use crate::words::say;
use crate::{Core, Effect, File};

/// Months the chart looks back.
pub const MONTHS: usize = 12;

/// What the chart shows: for each month its first day in milliseconds and what came in, and the most of any.
pub struct Months {
    pub all: Vec<(f64, i64)>,
    pub currency: &'static Currency,
}

impl Core {
    /// Money that came in on the days from one to before the other, and how much of it was tax. Only what is in the currency the
    /// business uses now can be added up.
    fn came_in(&self, from: super::Day, to: super::Day) -> (i64, i64) {
        let currency = self.currency().code;
        let books = &self.store.books;
        books.payments.values().filter(|p| p.on.is_some_and(|d| d >= from && d < to)).filter_map(|p| Some((p, books.invoices.get(&p.invoice)?))).filter(|(_, i)| i.currency().code == currency).fold((0, 0), |(all, tax), (p, i)| {
            let sums = self.sums(&p.invoice, i);
            let part = if sums.total == 0 { 0 } else { (i128::from(p.amount) * i128::from(sums.tax) / i128::from(sums.total)) as i64 };
            (all + p.amount, tax + part)
        })
    }
    pub(crate) fn earned(&self) -> Months {
        let (year, month, _) = self.today().date();
        let first = super::Day::from_date(year, month, 1).unwrap_or(self.today());
        let all = (0..MONTHS as i64).rev().map(|back| first.plus_months(-back)).map(|m| (self.at(m), self.came_in(m, m.plus_months(1)).0));
        Months { all: all.collect(), currency: self.currency() }
    }
    /// Invoices, the newest first, with where each stands.
    pub(super) fn invoices(&self, which: impl Fn(&Invoice) -> bool) -> Vec<(&String, &Invoice, Stands)> {
        let mut all: Vec<_> = self.store.books.invoices.iter().filter(|i| which(i.1)).map(|(id, i)| (id, i, self.stands(i, &self.sums(id, i)))).collect();
        all.sort_by(|a, b| b.1.on.cmp(&a.1.on).then_with(|| b.0.cmp(a.0)));
        all
    }
    /// What clients still owe on what they were sent.
    pub(super) fn owed(&self) -> i64 {
        let currency = self.currency().code;
        self.invoices(|i| i.currency().code == currency).into_iter().filter(|i| matches!(i.2, Stands::Open | Stands::Late)).map(|(id, i, _)| self.sums(id, i).left()).sum()
    }
    pub(crate) fn earnings_show(&mut self, all: bool) {
        self.desk.all_invoices = all;
        self.desk_changed();
    }
    pub(super) fn view_earnings(&self, s: &mut EarningsState) {
        let currency = self.currency();
        let money = |amount: i64| self.word(currency.say(amount));
        let today = self.today();
        let (year, month, _) = today.date();
        let first = |y, m| super::Day::from_date(y, m, 1).unwrap_or(today);
        let (this_month, _) = self.came_in(first(year, month), today.plus(1));
        let (this_year, tax) = self.came_in(first(year, 1), today.plus(1));
        let owed = self.owed();
        (s.month, s.year, s.owed) = (money(this_month), money(this_year), money(owed));
        s.year_detail = if tax == 0 { String::new() } else { self.word(say::earnings_of_which_tax(currency.say(tax))) };
        s.year_title = self.word(say::earnings_year(&year.to_string()));
        let all = self.invoices(|_| true);
        (s.none, s.has) = (all.is_empty(), !all.is_empty());
        s.summary = if owed > 0 { self.word(say::earnings_owed(currency.say(owed))) } else { String::new() };
        s.show = if self.desk.all_invoices { "all".into() } else { "open".into() };
        let list = all.into_iter().filter(|i| self.desk.all_invoices || i.2 != Stands::Paid);
        s.list = list.map(|(id, i, _)| self.invoice_row(id, i, true)).collect::<Vec<Row>>();
        s.can_export = !self.store.books.payments.is_empty();
    }

    /// Every payment as a table, for a spreadsheet or whoever does the taxes.
    pub(crate) fn earnings_export(&mut self) {
        let books = &self.store.books;
        let mut rows: Vec<(String, Vec<String>)> = books
            .payments
            .values()
            .filter_map(|p| Some((p, books.invoices.get(&p.invoice)?)))
            .map(|(p, i)| {
                let c = i.currency();
                let sums = self.sums(&p.invoice, i);
                // spreadsheets read plain numbers with a point, whatever the language
                let number = |amount: i64| format!("{:.*}", c.places, c.plain(amount));
                let tax = if sums.total == 0 { 0 } else { (i128::from(p.amount) * i128::from(sums.tax) / i128::from(sums.total)) as i64 };
                let day = p.on.map_or(String::new(), String::from);
                (day.clone(), vec![day, i.number.clone(), self.billed(i), self.word(say::paid_how(super::invoices::known(&p.how))), number(p.amount), number(tax), money::by_code(&i.currency).code.into()])
            })
            .collect();
        rows.sort();
        let head = [say::csv_day(), say::csv_invoice(), say::csv_client(), say::csv_how(), say::csv_amount(), say::csv_tax(), say::csv_currency()].map(|h| self.word(h));
        // words in quotes, with a mark in front of what a spreadsheet would take for a formula
        let cell = |t: &String| {
            let is_formula = t.starts_with(['=', '+', '@']) || t.starts_with('-') && t.parse::<f64>().is_err();
            format!("\"{}{}\"", if is_formula { "'" } else { "" }, t.replace('"', "\"\""))
        };
        let line = |cells: &[String]| cells.iter().map(cell).collect::<Vec<_>>().join(",") + "\r\n";
        // the sign at the start tells spreadsheets that it is UTF-8
        let text = std::iter::once(line(&head)).chain(rows.iter().map(|r| line(&r.1))).fold(String::from("\u{feff}"), |all, l| all + &l);
        let day = String::from(self.today());
        self.effects.push(Effect::Share(vec![File { name: format!("{}.csv", self.word(say::csv_file(&day))), data: text.into_bytes() }]));
    }
}
