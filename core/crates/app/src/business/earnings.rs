//! What came in and what is still open: the invoices, the last twelve months, and a report of any stretch of time.

use super::books::{Invoice, Payment};
use super::invoices::Stands;
use super::money::{self, Currency};
use super::pay::{count_of, noted, times};
use super::{Day, finds};
use crate::generated::{Choice, EarningsState, ReportState, Row, Screen};
use crate::words::{Say, say};
use crate::{Core, Cover, Effect, File};
use std::collections::BTreeMap;

/// Months the chart looks back.
pub const MONTHS: usize = 12;
/// Invoices from which on there is a field to look for one.
const MANY: usize = 8;
/// Things the report names.
const MOST_ITEMS: usize = 30;
const MOST_PAYMENTS: usize = 300;
const PERIODS: [&str; 6] = ["month", "lastMonth", "quarter", "year", "lastYear", "all"];

/// What the chart shows: for each month its first day in milliseconds and what came in, and the most of any.
pub struct Months {
    pub all: Vec<(f64, i64)>,
    pub currency: &'static Currency,
}

/// Money of some stretch of time.
#[derive(Clone, Copy, Debug, Default)]
struct Taken {
    /// For the work, and on top of it.
    work: i64,
    tips: i64,
    back: i64,
    /// What whoever carried it kept.
    fees: i64,
    /// How much of the work is tax, less what of it was given back.
    tax: i64,
}
impl Taken {
    /// Everything that came in, less what was given back.
    fn all(&self) -> i64 {
        self.work + self.tips - self.back
    }
}
/// The days from one to before the other, and what they are called.
#[derive(Clone, Copy)]
struct Span {
    from: Option<Day>,
    to: Day,
    /// How many months one of it has, or 0 for all of time.
    months: i64,
}
impl Span {
    /// One without a day is in all of them, so that nothing is left out.
    fn has(&self, day: Option<Day>) -> bool {
        day.is_none_or(|d| self.from.is_none_or(|f| d >= f) && d < self.to)
    }
}

impl Core {
    /// Payments of these days with their invoices. Only what is in the currency the business uses now can be added up.
    fn payments_in(&self, from: Option<Day>, to: Day) -> impl Iterator<Item = (&Payment, &Invoice)> {
        let currency = self.currency().code;
        let books = &self.store.books;
        let in_time = move |p: &&Payment| p.on.is_some_and(|d| from.is_none_or(|f| d >= f) && d < to);
        books.payments.values().filter(in_time).filter_map(|p| Some((p, books.invoices.get(&p.invoice)?))).filter(move |(_, i)| i.currency().code == currency)
    }
    fn tax_in(p: &Payment, i: &Invoice) -> i64 {
        let (before_tax, tax) = i.worth();
        if before_tax + tax == 0 { 0 } else { money::part(p.amount, tax, before_tax + tax) }
    }
    fn taken(&self, from: Option<Day>, to: Day) -> Taken {
        self.payments_in(from, to).fold(Taken::default(), |mut all, (p, i)| {
            if p.back_of.is_empty() {
                (all.work, all.tips) = (all.work + p.amount, all.tips + p.tip);
            } else {
                all.back -= p.amount + p.tip;
            }
            (all.fees, all.tax) = (all.fees + p.fee, all.tax + Self::tax_in(p, i));
            all
        })
    }
    fn first_of(&self, year: i64, month: i64) -> Day {
        Day::from_date(year, month, 1).unwrap_or(self.today())
    }
    pub(crate) fn earned(&self) -> Months {
        let (year, month, _) = self.today().date();
        let first = self.first_of(year, month);
        let all = (0..MONTHS as i64).rev().map(|back| first.plus_months(-back)).map(|m| (self.at(m), self.taken(Some(m), m.plus_months(1)).all()));
        Months { all: all.collect(), currency: self.currency() }
    }
    /// Invoices, the newest first, with where each stands.
    pub(super) fn invoices(&self, which: impl Fn(&Invoice) -> bool) -> Vec<(&String, &Invoice, Stands)> {
        let mut all: Vec<_> = self.store.books.invoices.iter().filter(|i| which(i.1)).map(|(id, i)| (id, i, self.stands(i, &self.sums(id, i)))).collect();
        all.sort_by(|a, b| b.1.on.cmp(&a.1.on).then_with(|| b.0.cmp(a.0)));
        all
    }
    /// What clients still owe on what they were sent, and how much of it is late.
    fn owed(&self) -> (i64, i64) {
        let currency = self.currency().code;
        let open = self.invoices(|i| i.currency().code == currency).into_iter().filter(|i| i.2.is_open());
        open.map(|(id, i, stands)| (self.sums(id, i).left(), stands)).fold((0, 0), |(all, late), (left, stands)| (all + left, if stands == Stands::Late { late + left } else { late }))
    }

    pub(crate) fn earnings_show(&mut self, which: String) {
        self.desk.invoices_shown = which;
        self.desk_changed();
    }
    pub(crate) fn earnings_search(&mut self, text: String) {
        self.desk.invoice_search = text;
        self.desk_changed();
    }
    /// A tap on a month of the chart opens its report.
    pub(crate) fn earnings_month(&mut self, x: f64) {
        let back = MONTHS as i64 - 1 - (x * MONTHS as f64).floor().clamp(0.0, MONTHS as f64 - 1.0) as i64;
        let (year, month, _) = self.today().date();
        self.desk.period = match back {
            0 => "month".into(),
            1 => "lastMonth".into(),
            _ => String::from(self.first_of(year, month).plus_months(-back)),
        };
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Report));
    }
    pub(super) fn view_earnings(&self, s: &mut EarningsState) {
        let currency = self.currency();
        let money = |amount: i64| self.word(currency.say(amount));
        let today = self.today();
        let (year, month, _) = today.date();
        let this_year = self.taken(Some(self.first_of(year, 1)), today.plus(1));
        let (owed, late) = self.owed();
        (s.month, s.year, s.owed) = (money(self.taken(Some(self.first_of(year, month)), today.plus(1)).all()), money(this_year.all()), money(owed));
        s.year_title = self.word(say::earnings_year(&year.to_string()));
        s.owed_detail = if late > 0 { self.word(say::earnings_of_which_late(currency.say(late))) } else { String::new() };
        s.owed_tone = if late > 0 { crate::generated::Tone::Off } else { crate::generated::Tone::Plain };
        let mut all = self.invoices(|_| true);
        (s.none, s.has) = (all.is_empty(), !all.is_empty());
        s.summary = if owed > 0 { self.word(say::earnings_owed(currency.say(owed))) } else { String::new() };

        s.has_many = all.len() >= MANY;
        s.search = self.desk.invoice_search.clone();
        s.show = match self.desk.invoices_shown.as_str() {
            "draft" | "paid" | "all" => self.desk.invoices_shown.clone(),
            _ => "open".into(),
        };
        all.retain(|(_, i, stands)| {
            let fits = match s.show.as_str() {
                "open" => stands.is_open(),
                "draft" => *stands == Stands::NotSent,
                "paid" => *stands == Stands::Paid,
                _ => true,
            };
            fits && (!s.has_many || finds(&s.search, &[&self.billed(i), &i.number]))
        });
        if s.show == "open" {
            all.sort_by_key(|i| (i.1.due.is_none(), i.1.due)); // what has waited longest first
        }
        s.list = all.into_iter().map(|(id, i, _)| self.invoice_row(id, i, true)).collect();
        s.empty = self.word(match s.show.as_str() {
            _ if s.has_many && !s.search.trim().is_empty() => say::earnings_none_found(),
            "open" => say::earnings_none_open(),
            _ => say::earnings_none_here(),
        });
        s.can_remind = self.device.reminds;
        s.remind = self.store.settings.remind_money;
        s.refused = self.desk.reminders_refused;
    }

    // ---- the report ----

    pub(crate) fn report_period(&mut self, period: String) {
        self.desk.period = period;
        self.desk_changed();
    }
    fn period(&self) -> &str {
        if self.desk.period.is_empty() { "month" } else { &self.desk.period }
    }
    fn span(&self) -> Span {
        let tomorrow = self.today().plus(1);
        let (year, month, _) = self.today().date();
        let of = |from: Day, months: i64| Span { from: Some(from), to: from.plus_months(months).min(tomorrow), months };
        match self.period() {
            "month" => of(self.first_of(year, month), 1),
            "lastMonth" => of(self.first_of(year, month).plus_months(-1), 1),
            "quarter" => of(self.first_of(year, (month - 1) / 3 * 3 + 1), 3),
            "year" => of(self.first_of(year, 1), 12),
            "lastYear" => of(self.first_of(year - 1, 1), 12),
            "all" => Span { from: None, to: tomorrow, months: 0 },
            other => Day::read(other).map_or(of(self.first_of(year, month), 1), |first| of(first, 1)),
        }
    }
    pub(super) fn view_report(&self, s: &mut ReportState) {
        let c = self.currency();
        let money = |amount: i64| self.word(c.say(amount));
        let span = self.span();
        let taken = self.taken(span.from, span.to);
        let period = self.period();
        s.period = period.into();
        s.period_options = PERIODS.map(|p| Choice { id: p.into(), title: self.word(say::report_period(p)), detail: String::new() }).into();
        if !PERIODS.contains(&period) {
            let title = span.from.map_or(Say::Nothing, |d| say::report_month(Say::Month(self.at(d)), &d.date().0.to_string()));
            s.period_options.push(Choice { id: period.into(), title: self.word(title), detail: String::new() });
        }
        s.taken = money(taken.all());
        // beside as many days of the time before, so that half a month isn't held against a whole one
        s.before = self.word(match span.from {
            Some(from) => {
                let start = from.plus_months(-span.months);
                let whole = from.plus_months(span.months);
                let end = if span.to < whole { start.plus(span.to.since(from)).min(from) } else { from };
                let before = c.say(self.taken(Some(start), end).all());
                let kind = match span.months { 1 => "month", 3 => "quarter", _ => "year" };
                if span.to < whole { say::report_before_so_far(before, kind) } else { say::report_before(before, kind) }
            }
            None => Say::Nothing,
        });

        let row = |id: &str, title: Say, detail: Say, amount: i64| Row { id: id.into(), title: self.word(title), detail: self.word(detail), trailing: money(amount), ..Row::default() };
        s.sums = vec![row("work", say::report_work(), Say::Nothing, taken.work)];
        s.sums.extend((taken.tips != 0).then(|| row("tips", say::report_tips(), Say::Nothing, taken.tips)));
        s.sums.extend((taken.back != 0).then(|| row("back", say::invoice_given_back(), Say::Nothing, -taken.back)));
        if taken.fees != 0 {
            s.sums.push(row("fees", say::report_fees(), Say::Nothing, -taken.fees));
            s.sums.push(row("kept", say::report_kept(), Say::Nothing, taken.all() - taken.fees));
        }
        s.sums.extend((taken.tax != 0).then(|| row("tax", say::report_tax(), Say::Nothing, taken.tax)));

        let mut ways: BTreeMap<&str, (usize, i64)> = BTreeMap::new();
        for (p, _) in self.payments_in(span.from, span.to) {
            let way = ways.entry(noted(&p.how)).or_default();
            *way = (way.0 + usize::from(p.back_of.is_empty()), way.1 + p.amount + p.tip);
        }
        let mut ways: Vec<_> = ways.into_iter().collect();
        ways.sort_by_key(|w| std::cmp::Reverse(w.1.1));
        s.ways = ways.into_iter().map(|(how, (count, amount))| row(how, say::paid_how(how), times(count), amount)).collect();

        // each of them, the newest first, also those in another currency
        let books = &self.store.books;
        let mut each: Vec<_> = books.payments.iter().filter(|p| span.has(p.1.on)).filter_map(|(id, p)| Some((id, p, books.invoices.get(&p.invoice)?))).collect();
        each.sort_by(|a, b| b.1.on.cmp(&a.1.on).then(b.1.at.total_cmp(&a.1.at)));
        s.payments = each.into_iter().take(MOST_PAYMENTS).map(|(id, p, i)| self.payment_row(id, p, i, true)).collect();
        s.has_payments = !s.payments.is_empty();

        // what the invoices of these days were for, whether they are paid or not
        let mut items: BTreeMap<String, (String, i64, i64)> = BTreeMap::new();
        let mut invoiced = 0;
        let in_time = |i: &Invoice| i.currency().code == c.code && i.on.is_some_and(|d| span.from.is_none_or(|f| d >= f) && d < span.to);
        for (_, i, _) in self.invoices(in_time).into_iter().filter(|i| !matches!(i.2, Stands::NotSent | Stands::Cancelled)) {
            invoiced += i.worth().0;
            for l in &i.lines {
                let item = items.entry(l.text.trim().to_lowercase()).or_insert_with(|| (l.text.trim().to_owned(), 0, 0));
                (item.1, item.2) = (item.1 + if l.count == 0 { 100 } else { i64::from(l.count) }, item.2 + l.amount);
            }
        }
        let mut items: Vec<_> = items.into_values().collect();
        items.sort_by_key(|i| std::cmp::Reverse(i.2));
        s.items = items.into_iter().take(MOST_ITEMS).enumerate().map(|(at, (name, count, amount))| row(&at.to_string(), if name.is_empty() { say::invoice_line_empty() } else { Say::Text(name) }, if amount < 0 { Say::Nothing } else { say::report_count(count_of(count)) }, amount)).collect();
        s.invoiced = self.word(say::report_invoiced(c.say(invoiced)));
        s.has_items = !s.items.is_empty();
        s.can_export = !s.ways.is_empty();
    }

    /// Every payment of the time looked at as a table, for a spreadsheet or whoever does the taxes.
    pub(crate) fn report_export(&mut self) {
        let span = self.span();
        let books = &self.store.books;
        let mut rows: Vec<(String, Vec<String>)> = books
            .payments
            .values()
            .filter(|p| span.has(p.on))
            .filter_map(|p| Some((p, books.invoices.get(&p.invoice)?)))
            .map(|(p, i)| {
                let c = i.currency();
                // spreadsheets read plain numbers with a point, whatever the language
                let number = |amount: i64| format!("{:.*}", c.places, c.plain(amount));
                let day = p.on.map_or(String::new(), String::from);
                let what = i.lines.iter().map(|l| l.text.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("; ");
                (day.clone(), vec![day, i.number.clone(), self.billed(i), self.word(say::paid_how(noted(&p.how))), number(p.amount), number(Self::tax_in(p, i)), c.code.into(), number(p.tip), number(p.fee), what, p.note.clone()])
            })
            .collect();
        rows.sort();
        let head = [say::csv_day(), say::csv_invoice(), say::csv_client(), say::csv_how(), say::csv_amount(), say::csv_tax(), say::csv_currency(), say::csv_tip(), say::csv_fee(), say::csv_what(), say::csv_note()].map(|h| self.word(h));
        // words in quotes, with a mark in front of what a spreadsheet would take for a formula
        let cell = |t: &String| {
            let is_formula = t.starts_with(['=', '+', '@']) || t.starts_with('-') && t.parse::<f64>().is_err();
            format!("\"{}{}\"", if is_formula { "'" } else { "" }, t.replace('"', "\"\""))
        };
        let line = |cells: &[String]| cells.iter().map(cell).collect::<Vec<_>>().join(",") + "\r\n";
        // the sign at the start tells spreadsheets that it is UTF-8
        let text = std::iter::once(line(&head)).chain(rows.iter().map(|r| line(&r.1))).fold(String::from("\u{feff}"), |all, l| all + &l);
        let last = String::from(span.to.plus(-1));
        let name = self.word(match span.from {
            Some(from) => say::csv_file_span(&String::from(from), &last),
            None => say::csv_file(&last),
        });
        self.effects.push(Effect::Share { files: vec![File { name: format!("{name}.csv"), data: text.into_bytes() }], cover: Cover::default() });
    }
}
