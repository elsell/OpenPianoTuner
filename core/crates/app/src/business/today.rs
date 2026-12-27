//! The first screen, and the ways into the tuning and out of it again.

use super::invoices::Stands;
use crate::generated::{Area, Screen, TodayState};
use crate::words::Say;
use crate::{Core, Effect};

/// How many of each kind the first screen shows. Each kind has a screen with all of them.
const PIANOS: usize = 4;
const MOST: usize = 3;
/// Opened again within this long, the app goes on with the tuning it was closed in.
const MIDDLE_OF_IT: f64 = 4.0 * 3_600_000.0;
/// Back at the same visit within this long, the microphone goes on as it was.
const SHORT_LOOK: f64 = 30.0 * 60_000.0;

/// The microphone was on when the person left the tuning: at which visit, and when.
pub struct Paused {
    visit: String,
    at: f64,
}

impl Core {
    pub(crate) fn is_tuning_open(&self) -> bool {
        self.tab.area() == Some(Area::Tuning)
    }
    /// Shows the tuning of the open piano, wherever the person is.
    pub(crate) fn to_tuning(&mut self) {
        if !self.is_tuning_open() {
            self.show_tab(if self.needs_sweep() { Screen::Sweep } else { Screen::Tune });
        }
    }
    /// Leads back to the visit that the tuning was part of, or to the first screen when nothing was done at it.
    pub(crate) fn leave_tuning(&mut self) {
        let is_empty = self.is_empty(&self.store.visit().id);
        self.show_tab(Screen::Today);
        if !is_empty {
            self.today_open_visit();
        }
    }
    pub(crate) fn today_open_visit(&mut self) {
        self.desk_to_open_piano();
        self.effects.push(Effect::Open(Screen::Visit));
    }
    /// Nobody listens outside the tuning. The microphone goes on again for whoever only looked something up.
    pub(crate) fn area_changed(&mut self) {
        let is_tuning = self.is_tuning_open();
        self.store.settings.tuning = is_tuning;
        self.store.save_settings();
        let visit = &self.store.visit().id;
        if !is_tuning {
            self.desk.paused = self.ear.mic_on.then(|| Paused { visit: visit.clone(), at: self.now });
            if self.ear.mic_on {
                self.effects.push(Effect::StopMic);
            }
        } else if self.desk.paused.take().is_some_and(|p| p.visit == *visit && self.now - p.at < SHORT_LOOK) {
            self.effects.push(Effect::StartMic);
        }
    }
    /// At a start: whoever was in the middle of a tuning is there again.
    pub(crate) fn go_on_where_left(&mut self) {
        let visit = self.store.visit();
        let last = self.store.in_visit(&visit.id).map(|s| s.at).fold(visit.began, f64::max);
        if self.store.settings.tuning && !self.is_tuning_open() && !self.is_empty(&visit.id) && self.now - last < MIDDLE_OF_IT {
            self.show_tab(Screen::Tune);
        }
    }
    /// Nothing was struck, written or photographed at this visit.
    pub(super) fn is_empty(&self, visit: &str) -> bool {
        self.store.in_visit(visit).next().is_none() && self.store.books.is_untouched(visit)
    }

    /// The open piano's visit has begun and isn't of another day.
    pub(super) fn is_going_on(&self) -> bool {
        let visit = self.store.visit();
        !self.is_empty(&visit.id) && self.now - self.struck(&visit.id).last.max(visit.began) < super::ANOTHER_DAY
    }

    pub(super) fn view_today(&self, s: &mut TodayState) {
        let (piano, visit) = (self.store.piano(), self.store.visit());
        let today = self.today();
        s.date = self.word(Say::Date(self.at(today)));
        s.is_working = self.is_going_on();
        s.visit = self.word(self.named(piano));
        s.struck = self.word(self.what_was_struck(visit));
        s.pianos = self.piano_rows("", |p| !s.is_working || p.id != piano.id);
        s.pianos.truncate(PIANOS);
        s.due = self.due_rows(&self.due_by(today));
        s.due.truncate(MOST);
        // what is late first, then what was sent, then what still has to be
        let mut unpaid = self.invoices(|_| true);
        unpaid.retain(|i| i.2.is_open() || i.2 == Stands::NotSent);
        unpaid.sort_by_key(|i| match i.2 {
            Stands::Late => 0,
            Stands::Open => 1,
            _ => 2,
        });
        s.unpaid = unpaid.into_iter().take(MOST).map(|(id, i, _)| self.invoice_row(id, i, true)).collect();
        s.has_unpaid = !s.unpaid.is_empty();
        s.ready = self.ready_rows();
        s.has_ready = !s.ready.is_empty();
        s.ready.truncate(MOST);
        s.lately = self.activity_rows(None, MOST);
        s.has_lately = !s.lately.is_empty();
    }
}
