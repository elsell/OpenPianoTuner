//! Who is due for a tuning, and a message to them that is ready to send from the device's own apps.

use super::activity::About;
use super::books::{Card, MAIN, Shop};
use super::clients::Way;
use super::day::Day;
use crate::generated::{Choice, DueState, Row, Screen, Tone};
use crate::store::Piano;
use crate::words::{Say, say};
use crate::{Core, Effect, Reminder};
use std::collections::BTreeMap;

/// Months between tunings to choose from.
const MONTHS: [u32; 8] = [1, 3, 4, 6, 9, 12, 18, 24];
/// Months to put a reminder off for.
const LATER: [u32; 5] = [1, 2, 3, 6, 12];
/// Months ahead that the list looks.
const SOON: i64 = 2;
/// How far ahead the device is told of reminders, at what hour they come, how many clients one names, and how many a device takes:
/// iPhone keeps 64.
const REMIND_MONTHS: i64 = 12;
const REMIND_AT: f64 = 9.0;
const REMIND_NAMES: usize = 3;
const MOST_REMINDERS: usize = 60;

/// What a reminder of the device is of.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    Tuning,
    Unpaid,
    Repeat,
}
/// When a piano is due.
pub struct Due<'a> {
    pub piano: &'a Piano,
    pub on: Day,
    pub last: Option<Day>,
}

impl Core {
    pub(super) fn card(&self, piano: &str) -> Card {
        self.store.books.cards.get(piano).cloned().unwrap_or_default()
    }
    /// Months between tunings of a piano, or none when its reminders are off.
    fn months(&self, card: &Card) -> Option<u32> {
        Some(card.every.unwrap_or(self.store.books.shop().every)).filter(|m| *m > 0)
    }
    /// The day the next tuning is due: the one that was set, unless there was a tuning since, or some months after the last.
    pub(super) fn next_due(&self, piano: &Piano) -> Option<Day> {
        let card = self.card(&piano.id);
        let last = self.last_tuned(piano);
        self.next_set(piano, &card).or_else(|| Some(last?.plus_months(i64::from(self.months(&card)?))))
    }
    /// The day the person set for the next tuning, while it counts.
    pub(super) fn next_set(&self, piano: &Piano, card: &Card) -> Option<Day> {
        card.next.filter(|_| card.next_set > self.tuned_at(piano))
    }
    /// When the client was written to about the tuning that is due now.
    fn asked(&self, piano: &Piano) -> Option<f64> {
        Some(self.card(&piano.id).asked).filter(|a| *a > self.tuned_at(piano))
    }
    /// All pianos with a client that are due by this day, the longest due first.
    pub(super) fn due_by(&self, day: Day) -> Vec<Due<'_>> {
        let mut due: Vec<Due> = self.store.pianos.iter().filter(|p| self.owner(&p.id).is_some()).filter_map(|p| Some(Due { piano: p, on: self.next_due(p)?, last: self.last_tuned(p) })).filter(|d| d.on <= day).collect();
        due.sort_by_cached_key(|d| (d.on, by_owner(self, d.piano)));
        due
    }
    /// `Tuned Dec 1, 2025. Due since Dec 1, 2026.`
    pub(super) fn when_due(&self, piano: &Piano) -> Say {
        match (self.last_tuned(piano), self.next_due(piano)) {
            (Some(l), Some(d)) if d <= self.today() => say::tuned_and_overdue(self.at(l), self.at(d)),
            (Some(l), Some(d)) => say::tuned_and_due(self.at(l), self.at(d)),
            (Some(l), None) => say::tuned_no_next(self.at(l)),
            (None, Some(d)) => say::first_due(self.at(d)),
            (None, None) => say::never_tuned(),
        }
    }
    pub(super) fn every_options(&self) -> Vec<Choice> {
        let option = |id: String, title: Say| Choice { id, title: self.word(title), detail: String::new() };
        let usual = self.store.books.shop().every as usize;
        let mut all = vec![option("usual".into(), say::every_usual(usual))];
        all.extend(MONTHS.map(|m| option(m.to_string(), say::every_months(m as usize))));
        all.push(option("0".into(), say::every_never()));
        all
    }
    pub(crate) fn set_usual_months(&mut self, value: &str) {
        if let Some(every) = value.parse().ok().filter(|m| MONTHS.contains(m)) {
            self.store.change(MAIN, |s: &mut Shop| s.every = every);
        }
    }

    // ---- reminding a client ----

    pub(crate) fn due_open(&mut self, piano: &str) {
        self.desk.piano = piano.to_owned();
        self.desk.letter = None;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Reminder));
    }
    pub(crate) fn due_card(&mut self) {
        self.effects.push(Effect::Open(Screen::Card));
    }
    pub(crate) fn due_letter(&mut self, text: String) {
        self.desk.letter = Some(text);
        self.desk_changed();
    }
    fn letter(&self) -> String {
        if let Some(l) = &self.desk.letter {
            return l.clone();
        }
        let piano = self.piano_on_desk();
        let name = self.owner(&piano.id).map_or("", |o| o.1.name.as_str());
        self.word(match self.last_tuned(piano) {
            Some(l) => say::due_letter(name, self.at(l)),
            None => say::due_letter_no_date(name),
        })
    }
    pub(crate) fn due_send(&mut self, way: &str) {
        let Some(way) = Way::from_id(way) else { return };
        let piano = self.piano_on_desk().id.clone();
        let Some(client) = self.owner(&piano).map(|o| o.0.to_owned()) else { return };
        let (subject, text) = if way == Way::Call { Default::default() } else { (self.word(say::due_subject()), self.letter()) };
        if self.reach(&client, way, subject, text) {
            let now = self.now;
            self.store.change(&piano, |c: &mut Card| c.asked = now);
            self.log(if way == Way::Call { "called" } else { "reminded" }, About { client: &client, piano: &piano, ..About::default() });
        }
    }
    pub(crate) fn due_later(&mut self, months: &str) {
        let piano = self.piano_on_desk().id.clone();
        let next = months.parse().ok().map(|m| self.today().plus_months(m));
        if self.set_next(&piano, next) && next.is_some() {
            self.log("putOff", About { piano: &piano, ..About::default() });
        }
    }
    pub(super) fn set_next(&mut self, piano: &str, next: Option<Day>) -> bool {
        let now = self.now;
        self.store.change(piano, |c: &mut Card| (c.next, c.next_set) = (next, now))
    }

    // ---- reminders the device shows by itself ----

    /// Of tunings that are due, or of invoices that weren't paid in time.
    pub(crate) fn set_remind(&mut self, of_money: bool, on: bool) {
        (self.desk.reminders_refused, self.desk.reminds_of_money) = (false, of_money);
        if on {
            self.effects.push(Effect::AskToRemind);
        } else {
            self.keep_reminding(false);
        }
        self.desk_changed();
    }
    /// The person said whether this device may remind them.
    pub fn may_remind(&mut self, yes: bool) {
        self.desk.reminders_refused = !yes;
        self.keep_reminding(yes);
        self.desk_changed();
        self.stale = true;
    }
    fn keep_reminding(&mut self, on: bool) {
        let set = &mut self.store.settings;
        *(if self.desk.reminds_of_money { &mut set.remind_money } else { &mut set.remind }) = on;
        self.store.save_settings();
    }
    /// One reminder for each day on which someone is due, in the morning, one for each day after some weren't paid, and one when
    /// repeating invoices are ready.
    fn reminders(&self) -> Vec<Reminder> {
        let (today, set) = (self.today(), &self.store.settings);
        let mut days: BTreeMap<(Day, Of), Vec<String>> = BTreeMap::new();
        for d in if set.remind { self.due_by(today.plus_months(REMIND_MONTHS)) } else { Vec::new() } {
            if d.on >= today && self.asked(d.piano).is_none() {
                let (_, client) = self.owner(&d.piano.id).expect("only pianos with a client are due");
                days.entry((d.on, Of::Tuning)).or_default().push(client.name.clone());
            }
        }
        for (id, i, _) in if set.remind_money { self.invoices(|_| true) } else { Vec::new() }.into_iter().filter(|i| i.2.is_open()) {
            for day in i.days_open(self.sums(id, i).paid).into_iter().map(|d| d.plus(1)).filter(|d| *d >= today) {
                let who = self.billed(i);
                days.entry((day, Of::Unpaid)).or_default().push(if who.is_empty() { self.word(say::invoice_number(&i.number)) } else { who });
            }
        }
        for r in self.store.books.repeats.values().filter(|r| set.remind_money && !r.page.lines.is_empty()) {
            if let Some(day) = r.coming().filter(|d| *d >= today) {
                days.entry((day, Of::Repeat)).or_default().push(self.repeat_name(r));
            }
        }
        let at = |day: Day| self.at(day) + (REMIND_AT - 12.0) * 3_600_000.0;
        let text = |mut names: Vec<String>| {
            names.dedup();
            let more = names.len().saturating_sub(REMIND_NAMES);
            let mut list: Vec<Say> = names.into_iter().take(REMIND_NAMES).map(Say::Text).collect();
            if more > 0 {
                list.push(say::last_more(more));
            }
            self.word(Say::List(list))
        };
        let all = days.into_iter().map(|((day, of), names)| Reminder {
            at: at(day),
            title: self.word(match of {
                Of::Tuning => say::due_reminder(),
                Of::Unpaid => say::money_reminder(),
                Of::Repeat => say::repeat_reminder(),
            }),
            text: text(names),
            opens: if of == Of::Tuning { Screen::Due } else { Screen::Earnings },
        });
        all.filter(|r| r.at > self.now).take(MOST_REMINDERS).collect()
    }
    /// Tells the device when they are different from what it has.
    pub(super) fn remind(&mut self) {
        let all = self.reminders();
        if self.desk.reminders.as_ref() != Some(&all) {
            self.desk.reminders = Some(all.clone());
            if self.device.reminds {
                self.effects.push(Effect::Remind(all));
            }
        }
    }

    pub(super) fn due_rows(&self, due: &[Due]) -> Vec<Row> {
        let today = self.today();
        let row = |d: &Due| Row {
            id: d.piano.id.clone(),
            title: self.owner(&d.piano.id).map_or("", |o| o.1.name.as_str()).to_owned(),
            detail: match d.last {
                Some(l) => self.word(say::due_line(&d.piano.name, self.at(l))),
                None => d.piano.name.clone(),
            },
            trailing: self.word(self.near_day(d.on)),
            tone: match today.since(d.on) {
                31.. => Tone::Off,
                0..=30 => Tone::Near,
                _ => Tone::Plain,
            },
            badge: if self.asked(d.piano).is_some() { self.word(say::due_asked_badge()) } else { String::new() },
            ..Row::default()
        };
        due.iter().map(row).collect()
    }
    pub(super) fn view_due(&self, s: &mut DueState) {
        let today = self.today();
        let all = self.due_by(today.plus_months(SOON));
        let split = all.iter().position(|d| d.on > today).unwrap_or(all.len());
        let (now, soon) = all.split_at(split);
        (s.list, s.soon) = (self.due_rows(now), self.due_rows(soon));
        (s.none, s.has) = (all.is_empty(), !all.is_empty());
        s.summary = if now.is_empty() { String::new() } else { self.word(Say::Count(now.len())) };
        s.can_remind = self.device.reminds;
        s.remind = self.store.settings.remind;
        s.refused = self.desk.reminders_refused;
        s.usual = self.store.books.shop().every.to_string();
        s.usual_options = MONTHS.map(|m| Choice { id: m.to_string(), title: self.word(say::months(m as usize)), detail: String::new() }).into();

        let piano = self.piano_on_desk();
        let owner = self.owner(&piano.id);
        s.title = owner.map_or_else(|| piano.name.clone(), |o| o.1.name.clone());
        s.subtitle = piano.name.clone();
        let when = self.when_due(piano);
        s.text = self.word(match self.asked(piano) {
            Some(a) => say::due_asked(when, a),
            None => when,
        });
        s.letter = self.letter();
        s.ways = owner.map_or(Vec::new(), |(_, c)| self.way_rows(c, true));
        s.later_options = vec![Choice { id: String::new(), title: self.word(say::due_not_later()), detail: String::new() }];
        s.later_options.extend(LATER.map(|m| Choice { id: m.to_string(), title: self.word(say::due_in_months(m as usize)), detail: String::new() }));
        let put_off = self.next_set(piano, &self.card(&piano.id));
        s.later = LATER.iter().find(|m| put_off == Some(today.plus_months(i64::from(**m)))).map_or(String::new(), u32::to_string);
    }
    /// The day for this year, the date for another.
    pub(super) fn near_day(&self, day: Day) -> Say {
        let at = self.at(day);
        if day.date().0 == self.today().date().0 { Say::Day(at) } else { Say::Date(at) }
    }
}
fn by_owner(core: &Core, piano: &Piano) -> String {
    core.owner(&piano.id).map_or(String::new(), |o| super::by_name(&o.1.name))
}
