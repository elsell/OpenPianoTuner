//! Repeating invoices: the same work for the same client every so often. The app sends nothing by itself and may be closed on the
//! day, so nothing is made then either: the invoice waits, a reminder can say so, and one tap makes it, ready to be sent.

use super::books::{Invoice, Repeat};
use super::day::Day;
use super::invoices::Paper;
use super::Asked;
use crate::generated::{Choice, RepeatState, RepeatsState, Row, Screen, Tone};
use crate::words::{Say, say};
use crate::{Core, Effect};

/// How often: after so many weeks or months.
const EVERY: [&str; 7] = ["w1", "w2", "m1", "m2", "m3", "m6", "m12"];
const USUAL: &str = "m1";

/// The day so many times after the first one. All are counted from the first, so that the 31st stays the end of a month.
fn day_after(first: Day, every: &str, times: i64) -> Day {
    let known = if EVERY.contains(&every) { every } else { USUAL };
    let (unit, count) = known.split_at(1);
    let count = count.parse::<i64>().unwrap_or(1) * times;
    if unit == "w" { first.plus(7 * count) } else { first.plus_months(count) }
}
/// More of them than fit into the years that a day can have, for the shortest.
const MOST: i64 = 60_000;
/// The first of its days after this one.
fn next_after(first: Day, every: &str, day: Day) -> Day {
    (0..MOST).map(|times| day_after(first, every, times)).find(|d| *d > day).unwrap_or(day)
}
impl Repeat {
    fn first(&self) -> Day {
        self.page.on.or(self.next).unwrap_or_default()
    }
    /// The day of the one that comes next, if there is one.
    pub(super) fn coming(&self) -> Option<Day> {
        self.next.filter(|d| self.stopped == 0.0 && self.until.is_none_or(|u| *d <= u))
    }
    /// Goes on to the one after.
    fn step(&mut self) {
        self.next = self.next.map(|d| next_after(self.first(), &self.every, d));
    }
}

impl Core {
    /// Those whose day has come, the longest ago first.
    pub(super) fn repeats_ready(&self) -> Vec<(&String, &Repeat, Day)> {
        let today = self.today();
        let mut all: Vec<_> = self.store.books.repeats.iter().filter(|r| !r.1.page.lines.is_empty()).filter_map(|(id, r)| Some((id, r, r.coming().filter(|d| *d <= today)?))).collect();
        all.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(b.0)));
        all
    }
    fn repeat(&self) -> Repeat {
        match self.paper_by_id(&self.desk.invoice) {
            Some(Paper::Repeat(r)) => r,
            _ => Repeat::default(),
        }
    }
    pub(crate) fn repeat_set(&mut self, change: impl FnOnce(&mut Repeat)) {
        self.change_paper(|p| {
            if let Paper::Repeat(r) = p {
                change(r);
            }
        });
        self.desk.asked = Asked::Nothing;
    }

    // ---- making one ----

    pub(crate) fn repeat_new(&mut self) {
        let first = self.today();
        let page = Invoice { on: Some(first), number: String::new(), due: None, ..self.invoice_from(Invoice::default(), false) };
        self.paper_new(Paper::Repeat(Repeat { page, every: USUAL.into(), next: Some(first), ..Repeat::default() }));
        self.effects.push(Effect::Open(Screen::Repeat));
    }
    pub(crate) fn repeat_open(&mut self, id: &str) {
        self.look_at_invoice(id);
        self.effects.push(Effect::Open(Screen::Repeat));
    }
    /// Makes the invoice looked at the first of many, or opens the repeating one that it came from.
    pub(crate) fn repeat_of_invoice(&mut self) {
        let (id, i) = (self.desk.invoice.clone(), self.invoice());
        if self.store.get::<Repeat>(&i.repeat).is_some() {
            self.look_at_invoice(&i.repeat);
            return self.turn_to(Screen::Repeat);
        }
        if i.lines.is_empty() {
            return;
        }
        let first = i.on.unwrap_or(self.today());
        let next = next_after(first, USUAL, first.max(self.today().plus(-1)));
        let page = Invoice { client: i.client, piano: i.piano, lines: i.lines, note: i.note, on: Some(first), number: String::new(), due: None, ..self.invoice_from(Invoice::default(), false) };
        self.paper_new(Paper::Repeat(Repeat { page, every: USUAL.into(), next: Some(next), ..Repeat::default() }));
        let repeat = self.desk.invoice.clone();
        self.store.change(&id, |i: &mut Invoice| i.repeat = repeat);
        self.turn_to(Screen::Repeat);
    }
    pub(crate) fn repeat_every(&mut self, every: &str) {
        let today = self.today();
        if EVERY.contains(&every) {
            self.repeat_set(|r| {
                every.clone_into(&mut r.every);
                // one whose day has come still waits
                if r.next.is_some_and(|d| d > today) {
                    r.next = Some(next_after(r.first(), every, today));
                }
            });
        }
    }
    /// All the days after it are counted from this one.
    pub(crate) fn repeat_next(&mut self, day: &str) {
        if let Some(day) = Day::read(day) {
            self.repeat_set(|r| (r.next, r.page.on) = (Some(day), Some(day)));
        }
    }
    pub(crate) fn repeat_until(&mut self, day: &str) {
        let until = Day::read(day);
        self.repeat_set(|r| r.until = until);
    }
    pub(crate) fn repeat_skip(&mut self) {
        self.repeat_set(Repeat::step);
    }
    pub(crate) fn repeat_stop(&mut self) {
        let now = self.now;
        self.repeat_set(|r| r.stopped = now);
    }
    /// Goes on with the first day from today on: nobody is billed for the time between.
    pub(crate) fn repeat_go_on(&mut self) {
        let today = self.today();
        self.repeat_set(|r| {
            r.stopped = 0.0;
            if r.next.is_none_or(|d| d < today) {
                r.next = Some(next_after(r.first(), &r.every, today.plus(-1)));
            }
            if r.until.is_some_and(|u| r.next.is_some_and(|n| n > u)) {
                r.until = None;
            }
        });
    }

    // ---- making the invoice whose turn it is ----

    /// From a list, where nothing of it is open yet.
    pub(crate) fn repeat_make(&mut self, id: &str) {
        if self.make_of(id) {
            self.effects.push(Effect::Open(Screen::Invoice));
        }
    }
    /// From its own page.
    pub(crate) fn repeat_make_this(&mut self) {
        let id = self.desk.invoice.clone();
        if self.make_of(&id) {
            self.turn_to(Screen::Invoice);
        }
    }
    fn make_of(&mut self, id: &str) -> bool {
        let Some(r) = self.store.get::<Repeat>(id).cloned() else { return false };
        let Some(day) = r.coming().filter(|_| !r.page.lines.is_empty()) else { return false };
        // named after its day, so that two devices that make the same one make one
        let (year, month, date) = day.date();
        let made = format!("{id}r{year}{month:02}{date:02}");
        if self.store.get::<Invoice>(&made).is_none() {
            let page = Invoice { client: r.page.client, piano: r.page.piano, lines: r.page.lines, note: r.page.note, repeat: id.to_owned(), ..Invoice::default() };
            let page = self.invoice_from(page, false);
            self.store.change(&made, |i| *i = page);
        }
        self.store.change(id, Repeat::step);
        self.look_at_invoice(&made);
        true
    }

    // ---- what the screens show ----

    fn every_word(&self, every: &str) -> Say {
        say::repeat_every(EVERY.into_iter().find(|e| *e == every).unwrap_or(USUAL))
    }
    fn repeat_standing(&self, r: &Repeat) -> (Say, Tone) {
        match (r.coming(), r.stopped > 0.0) {
            (_, true) => (say::repeat_stopped(self.at(self.day_at(r.stopped))), Tone::Muted),
            (None, _) => (r.until.map_or(Say::Nothing, |d| say::repeat_over(self.at(d))), Tone::Muted),
            (Some(d), _) if d <= self.today() && !r.page.lines.is_empty() => (say::repeat_ready(self.at(d)), Tone::Accent),
            (Some(d), _) => (say::repeat_next(self.at(d)), Tone::Plain),
        }
    }
    pub(super) fn repeat_name(&self, r: &Repeat) -> String {
        Some(self.billed(&r.page)).filter(|w| !w.is_empty()).unwrap_or_else(|| self.word(say::repeat_name()))
    }
    fn repeat_row(&self, id: &str, r: &Repeat) -> Row {
        let (standing, tone) = self.repeat_standing(r);
        let detail = say::repeat_line(self.every_word(&r.every), standing);
        Row { id: id.into(), title: self.repeat_name(r), detail: self.word(detail), trailing: self.word(r.page.currency().say(self.sums("", &r.page).total)), tone, ..Row::default() }
    }
    /// The one that comes next first, and those that are over last.
    pub(super) fn repeat_rows(&self, which: impl Fn(&Repeat) -> bool) -> Vec<Row> {
        let mut all: Vec<_> = self.store.books.repeats.iter().filter(|r| which(r.1)).collect();
        all.sort_by_cached_key(|(id, r)| (r.coming().is_none(), r.coming(), super::by_name(&self.repeat_name(r)), (*id).clone()));
        all.into_iter().map(|(id, r)| self.repeat_row(id, r)).collect()
    }
    /// The invoices to be made now, for the first screen and beside the others.
    pub(super) fn ready_rows(&self) -> Vec<Row> {
        let row = |(id, r, day): (&String, &Repeat, Day)| Row {
            id: id.clone(),
            title: self.repeat_name(r),
            detail: self.word(say::repeat_ready(self.at(day))),
            trailing: self.word(r.page.currency().say(self.sums("", &r.page).total)),
            ..Row::default()
        };
        self.repeats_ready().into_iter().map(row).collect()
    }
    pub(super) fn view_repeats(&self, s: &mut RepeatsState) {
        s.list = self.repeat_rows(|_| true);
        (s.none, s.has) = (s.list.is_empty(), !s.list.is_empty());
        s.ready = self.ready_rows();
        s.has_ready = !s.ready.is_empty();
        s.summary = if s.has { self.word(Say::Count(s.list.len())) } else { String::new() };
    }
    pub(super) fn view_repeat(&self, s: &mut RepeatState) {
        let (id, r) = (&self.desk.invoice, self.repeat());
        s.total = self.word(r.page.currency().say(self.sums("", &r.page).total));
        let (standing, tone) = self.repeat_standing(&r);
        (s.standing, s.tone) = (self.word(standing), tone);
        s.every = if EVERY.contains(&r.every.as_str()) { r.every.clone() } else { USUAL.into() };
        s.every_options = EVERY.map(|e| Choice { id: e.into(), title: self.word(say::repeat_every(e)), detail: String::new() }).into();
        let day = |d: Option<Day>| d.map_or(String::new(), String::from);
        (s.next, s.until) = (day(r.next), day(r.until));
        let is_ready = !r.page.lines.is_empty() && r.coming().is_some_and(|d| d <= self.today());
        (s.is_ready, s.can_make_early) = (is_ready, !is_ready && !r.page.lines.is_empty() && r.coming().is_some());
        let is_saved = self.store.get::<Repeat>(id).is_some();
        (s.is_stopped, s.can_stop) = (is_saved && r.coming().is_none(), is_saved && r.coming().is_some());
        let made = self.invoices(|i| !id.is_empty() && i.repeat == *id);
        s.made = made.into_iter().map(|(id, i, _)| self.invoice_row(id, i, false)).collect();
        s.has_made = !s.made.is_empty();
        s.ask_delete = self.desk.asked == Asked::Delete;
        s.can_delete = is_saved && !s.ask_delete;
    }
    /// Opens one that was made, in place of this page.
    pub(crate) fn repeat_open_made(&mut self, id: &str) {
        self.look_at_invoice(id);
        self.turn_to(Screen::Invoice);
    }
}
