//! Payment plans: an invoice or an estimate that is paid in parts, each with a day of its own. What comes in pays the parts one after
//! the other, so a client who pays more at once is simply further along.

use super::books::{Invoice, Part};
use super::day::Day;
use super::money;
use crate::generated::{Choice, PayPartState, PayPlanState, Row, Screen, Tone};
use crate::words::{Say, say};
use crate::{Core, Effect};

/// Equal parts to choose from.
const PARTS: [usize; 5] = [2, 3, 4, 6, 12];
const MOST: usize = 12;
const DEPOSIT: &str = "deposit";
const WHOLE: &str = "whole";
/// Half of it, in thousandths of a percent.
const HALF: u32 = 50_000;

impl Invoice {
    fn total(&self) -> i64 {
        let (before_tax, tax) = self.worth();
        before_tax + tax
    }
    /// Works out the parts again after the total or one of them changed. The last one takes whatever is left.
    pub(super) fn settle_plan(&mut self) {
        let total = self.total();
        let Some((last, others)) = self.plan.split_last_mut() else { return };
        for p in others.iter_mut().filter(|p| p.rate > 0) {
            p.amount = money::share(total, p.rate);
        }
        (last.rate, last.amount) = (0, total - others.iter().map(|p| p.amount).sum::<i64>());
        // an app that knows nothing of plans waits for the whole until then
        self.due = self.plan.iter().filter_map(|p| p.due).max();
    }
    /// What is left of each part once this much was paid.
    fn left_of_parts(&self, mut paid: i64) -> Vec<i64> {
        let take = |p: &Part| {
            let covers = paid.clamp(0, p.amount.max(0));
            paid -= covers;
            p.amount - covers
        };
        self.plan.iter().map(take).collect()
    }
    /// What is to be paid next and by when, once this much was: a part of the plan, or all that is left.
    pub(super) fn next_part(&self, paid: i64) -> (i64, Option<Day>) {
        let next = self.left_of_parts(paid).into_iter().zip(&self.plan).find(|(left, _)| *left > 0);
        next.map_or((self.total() - paid, self.due), |(left, p)| (left, p.due))
    }
    /// How much should have been paid before this day and wasn't.
    pub(super) fn late(&self, paid: i64, today: Day) -> i64 {
        if self.plan.is_empty() {
            return if self.due.is_some_and(|d| d < today) { self.total() - paid } else { 0 };
        }
        self.left_of_parts(paid).into_iter().zip(&self.plan).filter(|(_, p)| p.due.is_some_and(|d| d < today)).map(|(left, _)| left).sum()
    }
    /// The days on which something is still to be paid.
    pub(super) fn days_open(&self, paid: i64) -> Vec<Day> {
        if self.plan.is_empty() {
            return self.due.into_iter().collect();
        }
        self.left_of_parts(paid).into_iter().zip(&self.plan).filter(|(left, _)| *left > 0).filter_map(|(_, p)| p.due).collect()
    }
    fn has_deposit(&self) -> bool {
        self.plan.len() == 2 && self.plan[0].due <= self.on
    }
    /// The same plan, for a page of another day.
    pub(super) fn move_plan(&mut self, from: Option<Day>) {
        if let (Some(from), Some(to)) = (from, self.on) {
            for p in &mut self.plan {
                p.due = p.due.map(|d| d.plus(to.since(from)));
            }
        }
    }
}

impl Core {
    pub(crate) fn plan_kind(&mut self, kind: &str) {
        let terms = i64::from(self.store.books.shop().terms);
        self.change_invoice(|i| {
            let on = i.on.unwrap_or_default();
            // the days begin where all of it was due, but for a page that has no such day
            let first = if i.plan.is_empty() { i.due } else { i.plan[0].due.filter(|d| *d > on) }.unwrap_or(on.plus(terms));
            i.plan = match kind {
                DEPOSIT => vec![Part { rate: HALF, due: Some(on), ..Part::default() }, Part { due: Some(first), ..Part::default() }],
                WHOLE => Vec::new(),
                count => {
                    let count = count.parse::<usize>().unwrap_or(2).clamp(2, MOST);
                    let rate = (100_000.0 / count as f64).round() as u32;
                    (0..count).map(|n| Part { rate, due: Some(first.plus_months(n as i64)), ..Part::default() }).collect()
                }
            };
            if kind == WHOLE {
                i.due = Some(first);
            }
        });
    }
    /// One more before the last, with half of what that one had.
    pub(crate) fn plan_add(&mut self) {
        self.change_invoice(|i| {
            let Some(last) = i.plan.last_mut() else { return };
            let new = Part { amount: last.amount / 2, rate: 0, due: last.due };
            last.due = last.due.map(|d| d.plus_months(1));
            i.plan.insert(i.plan.len() - 1, new);
        });
        let at = self.invoice().plan.len().saturating_sub(2);
        self.plan_open_part(at);
    }
    pub(crate) fn plan_open_part(&mut self, at: usize) {
        self.desk.plan_part = at;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::PayPart));
    }
    pub(crate) fn plan_part_set(&mut self, change: impl FnOnce(&mut Part)) {
        let at = self.desk.plan_part;
        self.change_invoice(|i| {
            if let Some(p) = i.plan.get_mut(at) {
                change(p);
            }
        });
    }
    pub(crate) fn plan_part_kind(&mut self, kind: &str) {
        let total = self.invoice().total();
        let share = |amount: i64| if total == 0 { HALF } else { (amount as f64 * 100_000.0 / total as f64).round().clamp(1.0, 100_000.0) as u32 };
        self.plan_part_set(|p| p.rate = if kind == "percent" { if p.rate > 0 { p.rate } else { share(p.amount) } } else { 0 });
    }
    pub(crate) fn plan_part_rate(&mut self, percent: f64) {
        self.plan_part_set(|p| p.rate = (percent * 1000.0).round().clamp(1.0, 100_000.0) as u32);
    }
    pub(crate) fn plan_part_amount(&mut self, typed: f64) {
        let amount = self.invoice().currency().read(typed).max(0);
        self.plan_part_set(|p| (p.amount, p.rate) = (amount, 0));
    }
    /// What it was goes to the last part. A plan of one part is none.
    pub(crate) fn plan_part_remove(&mut self) {
        let at = self.desk.plan_part;
        self.change_invoice(|i| {
            if at < i.plan.len() {
                i.plan.remove(at);
            }
            if i.plan.len() < 2 {
                i.plan.clear();
            }
        });
        self.effects.push(Effect::Back);
    }

    /// `All at once`, or `In 3 parts`.
    pub(super) fn plan_word(&self, i: &Invoice) -> Say {
        match i.plan.len() {
            0 => say::payplan_whole(),
            _ if i.has_deposit() => say::payplan_deposit(),
            n => say::payplan_in_parts(n),
        }
    }
    pub(super) fn part_name(i: &Invoice, at: usize) -> Say {
        match at {
            0 if i.has_deposit() => say::payplan_deposit_name(),
            1 if i.has_deposit() => say::payplan_rest(),
            _ => say::payplan_part(at + 1, i.plan.len()),
        }
    }
    /// The parts with their days, or on an estimate how long after the client's yes: its days move to the day the invoice is made.
    pub(super) fn plan_rows(&self, i: &Invoice, paid: i64, is_estimate: bool) -> Vec<Row> {
        let left = i.left_of_parts(paid);
        let when = |p: &Part, is_late: bool| match (p.due, i.on) {
            (Some(d), Some(on)) if is_estimate && d > on => say::payplan_after(d.since(on) as usize),
            _ if is_estimate => say::payplan_accepted(),
            (None, _) => say::terms_at_once(),
            (Some(d), _) if is_late => say::invoice_late(self.at(d)),
            (Some(d), _) => say::invoice_due(self.at(d)),
        };
        let row = |(at, p): (usize, &Part)| {
            let is_paid = left[at] <= 0 && p.amount > 0;
            let is_late = !is_paid && i.sent > 0.0 && p.due.is_some_and(|d| d < self.today());
            Row {
                id: at.to_string(),
                title: self.word(Self::part_name(i, at)),
                detail: self.word(when(p, is_late)),
                trailing: self.word(i.currency().say(p.amount)),
                badge: if is_paid { self.word(say::invoice_paid()) } else { String::new() },
                tone: if is_paid { Tone::Good } else if is_late { Tone::Off } else { Tone::Plain },
                ..Row::default()
            }
        };
        i.plan.iter().enumerate().map(row).collect()
    }
    pub(super) fn view_pay_plan(&self, s: &mut PayPlanState) {
        let i = self.invoice();
        let option = |id: &str, title: Say| Choice { id: id.into(), title: self.word(title), detail: String::new() };
        s.kind = match i.plan.len() {
            0 => WHOLE.into(),
            _ if i.has_deposit() => DEPOSIT.into(),
            n => n.to_string(),
        };
        s.kind_options = vec![option(WHOLE, say::payplan_whole()), option(DEPOSIT, say::payplan_deposit())];
        s.kind_options.extend(PARTS.map(|n| option(&n.to_string(), say::payplan_in_parts(n))));
        let sums = self.sums(&self.desk.invoice, &i);
        s.total = self.word(i.currency().say(sums.total));
        s.is_estimate = self.is_estimate();
        s.parts = self.plan_rows(&i, sums.paid, s.is_estimate);
        s.has_parts = !s.parts.is_empty();
        s.can_add = s.has_parts && i.plan.len() < MOST;
        s.is_over = i.plan.last().is_some_and(|p| p.amount < 0);
    }
    pub(super) fn view_pay_part(&self, s: &mut PayPartState) {
        let i = self.invoice();
        let c = i.currency();
        let at = self.desk.plan_part;
        let p = i.plan.get(at).copied().unwrap_or_default();
        s.title = self.word(Self::part_name(&i, at));
        s.comes_to = self.word(c.say(p.amount));
        s.is_rest = at + 1 >= i.plan.len();
        s.is_own = !s.is_rest;
        s.kind = if p.rate > 0 { "percent" } else { "amount" }.into();
        (s.percent, s.fixed) = (s.is_own && p.rate > 0, s.is_own && p.rate == 0);
        s.rate = f64::from(p.rate) / 1000.0;
        s.amount = c.plain(p.amount);
        (s.unit, s.step) = (c.code.into(), c.step());
        s.due = p.due.map_or(String::new(), String::from);
    }
}
