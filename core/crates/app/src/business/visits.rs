//! What was done at a visit: the service notes, and whether it counts as a tuning.

use super::activity::About;
use super::books::Service;
use crate::generated::{Row, Screen, ServiceState};
use crate::store::{Piano, Visit};
use crate::words::{Say, say};
use crate::{Core, Effect};

impl Core {
    pub(crate) fn service_open(&mut self, visit: &str) {
        self.desk.visit = visit.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Visit));
    }
    /// The visit looked at, with its piano. The current one when that is gone.
    pub(super) fn visit_on_desk(&self) -> (&Piano, &Visit) {
        let find = |p| Some((p, Piano::visit_by_id(p, &self.desk.visit)?));
        self.store.pianos.iter().find_map(find).unwrap_or((self.store.piano(), self.store.visit()))
    }
    /// Goes on tuning at the visit looked at, or shows what was tuned at one that is over.
    pub(crate) fn service_tune(&mut self) {
        let (piano, visit) = self.visit_on_desk();
        let (piano, visit) = (piano.id.clone(), visit.id.clone());
        if visit == self.store.visit().id {
            return self.show_tab(if self.needs_sweep() { Screen::Sweep } else { Screen::Tune });
        }
        if piano != self.store.piano().id {
            self.open_piano(&piano);
        }
        self.show_tab(Screen::Client);
        self.client.visit = visit;
        self.client.heard = None;
    }
    pub(crate) fn service_open_client(&mut self) {
        let piano = self.visit_on_desk().0.id.clone();
        if let Some(id) = self.owner(&piano).map(|o| o.0.to_owned()) {
            self.client_open(&id);
        }
    }
    fn change_service(&mut self, change: impl FnOnce(&mut Service)) -> bool {
        let id = self.visit_on_desk().1.id.clone();
        self.store.change(&id, change)
    }
    pub(crate) fn service_note(&mut self, note: String) {
        if self.change_service(|s| s.note = note) {
            let (piano, visit) = self.visit_on_desk();
            let (piano, visit) = (piano.id.clone(), visit.id.clone());
            self.log("note", About { piano: &piano, visit: &visit, ..About::default() });
        }
    }
    pub(crate) fn service_tuned(&mut self, tuned: bool) {
        self.change_service(|s| s.tuned = Some(tuned));
    }

    /// The visits of these pianos, newest first. Empty ones aren't worth a line, but for the one going on.
    pub(super) fn visit_rows(&self, pianos: &[&Piano], with_piano: bool) -> Vec<Row> {
        let now = &self.store.visit().id;
        let is_worth = |v: &Visit| v.id == *now || self.struck(&v.id).all != 0 || !self.store.books.is_untouched(&v.id);
        let mut all: Vec<(&Piano, &Visit)> = pianos.iter().flat_map(|p| p.visits.iter().filter(|v| is_worth(v)).map(move |v| (*p, v))).collect();
        all.sort_by(|a, b| b.1.began.total_cmp(&a.1.began));
        all.into_iter()
            .map(|(p, v)| {
                let note = self.store.books.services.get(&v.id).map_or("", |s| s.note.trim());
                let start = Say::Text(beginning(note));
                let detail = match (with_piano, note.is_empty()) {
                    (true, false) => say::piano_and_more(&p.name, start),
                    (true, true) => Say::Text(p.name.clone()),
                    (false, _) => start,
                };
                Row {
                    id: v.id.clone(),
                    title: self.word(Say::Date(self.at(self.day_of(v)))),
                    detail: self.word(detail),
                    badge: if self.is_tuning(v) { self.word(say::visit_tuned_badge()) } else { String::new() },
                    ..Row::default()
                }
            })
            .collect()
    }
    pub(super) fn view_service(&self, s: &mut ServiceState) {
        let (piano, visit) = self.visit_on_desk();
        let of = |id: &str| self.store.books.services.get(id).cloned().unwrap_or_default();
        let service = of(&visit.id);
        s.title = self.word(Say::Date(self.at(self.day_of(visit))));
        s.subtitle = self.word(self.named(piano));
        // the line on the pianos' own sheet is about the visit going on
        let current = of(&self.store.visit().id).note;
        s.summary = if current.trim().is_empty() { self.word(say::service_none()) } else { beginning(current.trim()) };
        s.struck = self.word(self.what_was_struck(visit));
        let is_now = visit.id == self.store.visit().id;
        s.can_tune = is_now || self.struck(&visit.id).all != 0;
        s.tune_title = self.word(match (is_now, self.struck(&visit.id).all) {
            (false, _) => say::tuning_look(),
            (true, 0) => say::tuning_start(),
            (true, _) => say::tuning_go_on(),
        });
        let owner = self.owner(&piano.id);
        s.has_client = owner.is_some();
        s.client = owner.map_or(String::new(), |o| o.1.name.clone());
        s.note = service.note;
        s.tuned = self.is_tuning(visit);
        s.photos = self.photo_rows(|p| p.visit == visit.id, true);
        let invoice = self.invoices(|i| i.visit == visit.id && i.cancelled == 0.0).into_iter().next();
        (s.invoiced, s.not_invoiced) = (invoice.is_some(), invoice.is_none());
        s.can_pay = invoice.as_ref().is_none_or(|(id, i, _)| self.sums(id, i).left() > 0);
        s.estimates = self.estimates(|e| e.page.visit == visit.id).into_iter().map(|(id, e, _)| self.estimate_row(id, e, false)).collect();
        s.has_estimates = !s.estimates.is_empty();
        s.invoice = invoice.map_or(Vec::new(), |(id, i, _)| vec![self.invoice_row(id, i, false)]);
    }
    /// `31 keys struck, from 2:10 PM to 2:42 PM.`
    pub(super) fn what_was_struck(&self, visit: &Visit) -> Say {
        let struck = self.struck(&visit.id);
        if struck.all == 0 {
            say::service_not_struck()
        } else if self.day_at(struck.first) == self.day_at(struck.last) {
            say::service_struck(say::keys(struck.keys()), struck.first, struck.last)
        } else {
            say::service_struck_days(say::keys(struck.keys()), struck.first, struck.last)
        }
    }
    /// A piano's name, with its client's.
    pub(super) fn named(&self, piano: &Piano) -> Say {
        match self.owner(&piano.id) {
            Some((_, c)) if !piano.name.contains(c.name.trim()) => say::piano_and_client(&piano.name, &c.name),
            _ => Say::Text(piano.name.clone()),
        }
    }
}

/// The first line of a note, as much of it as a row holds.
pub(super) fn beginning(note: &str) -> String {
    let line = note.lines().next().unwrap_or("");
    let mut letters = line.char_indices().map(|(at, _)| at);
    match letters.nth(80) {
        Some(at) => format!("{}…", line[..at].trim_end()),
        None => line.to_owned(),
    }
}
