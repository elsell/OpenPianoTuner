//! A client's own check between tunings: nine keys, one at a time, each lit on the keyboard. It is kept as a visit of its own.

use crate::curves::{self, IN_TUNE};
use crate::generated::{ClientState, Row, Screen, Tone};
use crate::store::{Pass, Strike};
use crate::words::{Say, cents as in_cents, exactly, say};
use crate::{Core, Effect};
use opentuner_dsp::{Segment, Stage, StrikeReading, cents};

/// The keys asked for, and what `self-check-where` knows each by.
pub const KEYS: [(u8, &str); 9] = [(4, "c1"), (16, "c2"), (28, "c3"), (37, "a3"), (40, "c4"), (49, "a4"), (52, "c5"), (64, "c6"), (76, "c7")];
const TRIES: usize = 3;
/// A reading less sure than this many cents is asked for again.
const UNSURE: f64 = 1.5;
/// A key moved when it differs by more than twice the uncertainty and this many cents.
const MOVED: f64 = 1.0;
const HARDLY: f64 = 0.3;

pub struct SelfCheck {
    visit: String,
    at: usize,
    tries: usize,
    best: Option<(Segment, StrikeReading, f64)>,
    message: (Say, Tone),
    pub skipped: Vec<u8>,
    /// The key just read, which may still ring.
    last: Option<(u8, f64)>,
}
impl SelfCheck {
    /// The key asked for now, None when all are done.
    pub fn key(&self) -> Option<u8> {
        KEYS.get(self.at).map(|k| k.0)
    }
}
/// How one key compares.
pub struct Compared {
    pub key: u8,
    /// Cents from its target now.
    pub off: f64,
    /// Change since the last tuning in cents, and whether that is more than the readings' uncertainty.
    pub change: Option<(f64, bool)>,
}

impl Core {
    /// The visit new strikes are filed under.
    pub(crate) fn visit_for_strikes(&self) -> String {
        self.self_check.as_ref().filter(|c| c.key().is_some()).map_or_else(|| self.store.visit().id.clone(), |c| c.visit.clone())
    }
    pub(crate) fn self_check_start(&mut self) {
        self.stop_clips();
        let visit = self.store.new_visit(true);
        let id = visit.id.clone();
        self.store.change_this_piano(|p| p.visits.push(visit));
        self.self_check = Some(SelfCheck { visit: id, at: 0, tries: 0, best: None, message: (say::self_check_press(), Tone::Secondary), skipped: Vec::new(), last: None });
        self.test_follows_screen();
        self.effects.push(Effect::Open(Screen::SelfCheck));
    }
    /// Ends the check. One without a strike leaves no visit behind.
    pub(crate) fn self_check_stop(&mut self, close: bool) {
        let Some(c) = self.self_check.take() else { return };
        if self.store.in_visit(&c.visit).next().is_none() {
            self.store.change_this_piano(|p| p.visits.retain(|v| v.id != c.visit));
        } else {
            self.client.visit = c.visit;
        }
        self.client.revision += 1;
        self.test_follows_screen();
        if close {
            self.effects.push(Effect::Close);
        }
    }
    pub(crate) fn self_check_skip(&mut self) {
        let Some(c) = &mut self.self_check else { return };
        let Some(n) = c.key() else { return };
        c.skipped.push(n);
        c.message = (say::self_check_skipped(), Tone::Secondary);
        self.self_check_next();
    }
    fn self_check_next(&mut self) {
        let Some(c) = &mut self.self_check else { return };
        (c.at, c.tries, c.best) = (c.at + 1, 0, None);
        if c.key().is_none() {
            c.message = (say::self_check_all(), Tone::Good);
        }
        self.test_follows_screen();
    }

    pub(crate) fn self_check_strike(&mut self, strike: opentuner_dsp::Strike) {
        let segment = &strike.segment;
        let Some(expected) = self.self_check.as_ref().and_then(SelfCheck::key) else { return };
        if segment.info.stage == Stage::Early {
            return;
        }
        let judged = strike.analysis.judgement.as_ref().map(|j| (j.key.number() as u8, j.probability));
        let mut reading = strike.analysis.reading.clone().filter(|r| r.key.number() as u8 == expected);
        if reading.is_none() && judged.is_some_and(|j| j.0 == expected && j.1 >= HARDLY) {
            reading = self.read_as(segment, expected);
        }
        let now = self.now;
        let Some(c) = &mut self.self_check else { return };
        let Some(r) = reading else {
            let Some((n, sure)) = judged else { return };
            // the tail of a ring, the room, or the last key still sounding: no mistake of the client's
            if sure < HARDLY || c.last.is_some_and(|(k, at)| k == n && now - at < 4000.0) {
                return;
            }
            let heard = strike.analysis.is_accepted() && n.abs_diff(expected) <= 24;
            c.message = if heard {
                (say::self_check_other_key(n, expected), Tone::Near)
            } else {
                (say::self_check_not_clear(), Tone::Near)
            };
            return;
        };
        c.tries += 1;
        let unsure = |r: &StrikeReading| r.sigma.unwrap_or(9.0);
        if c.best.as_ref().is_none_or(|b| unsure(&r) < unsure(&b.1)) {
            c.best = Some((segment.clone(), r, judged.map_or(0.0, |j| j.1)));
        }
        if c.best.as_ref().is_some_and(|b| unsure(&b.1) > UNSURE) && c.tries < TRIES {
            c.message = (say::self_check_again(), Tone::Near);
            return;
        }
        let Some((segment, r, sure)) = c.best.take() else { return };
        c.last = Some((expected, now));
        c.message = (say::self_check_got(expected), Tone::Good);
        let (record, sound) = self.record(&segment, &r, sure, Pass::Check);
        self.store.add_strike(record, sound);
        self.strikes_changed();
        self.self_check_next();
    }

    /// Every key of a check against its target and against the last tuning before it.
    pub(crate) fn compared(&self, visit: &str) -> Vec<Compared> {
        let piano = self.store.piano();
        let at = piano.visits.iter().position(|v| v.id == visit).unwrap_or(piano.visits.len());
        let earlier: Vec<_> = piano.visits[..at].iter().rev().filter(|v| !v.check).map(|v| self.store.by_key(&v.id)).collect();
        let compare = |(n, k): (&u8, &crate::store::KeyStrikes)| {
            let now: &Strike = k.list.last()?;
            let then = earlier.iter().find_map(|v| v.get(n)?.best()).filter(|s| s.partial == now.partial);
            let change = then.map(|s| {
                let c = cents(now.frequency, s.frequency);
                (c, c.abs() > 2.0 * now.sigma.unwrap_or(0.0).hypot(s.sigma.unwrap_or(0.0)) + MOVED)
            });
            Some(Compared { key: *n, off: self.curves.off(now), change })
        };
        self.store.by_key(visit).iter().filter_map(compare).collect()
    }

    pub(crate) fn view_self_check(&self, s: &mut ClientState) {
        s.self_title = self.word(say::self_check_title());
        let Some(c) = &self.self_check else { return };
        s.self_running = c.key().is_some();
        s.self_done = !s.self_running;
        s.self_progress = self.word(say::self_check_progress((c.at + 1).min(KEYS.len()), KEYS.len()));
        s.self_key = c.key().map_or(String::new(), |n| self.words.key(n));
        s.self_where = KEYS.get(c.at).map_or(String::new(), |k| self.word(say::self_check_where(k.1)));
        let (message, tone) = if s.self_running && !self.ear.is_open() { (say::self_check_listen(), Tone::Secondary) } else { c.message.clone() };
        (s.self_message, s.self_tone) = (self.word(message), tone);
        if s.self_running {
            return;
        }
        let rows = self.compared(&c.visit);
        let near = rows.iter().filter(|r| r.off.abs() <= IN_TUNE).count();
        let moved: Vec<Say> = rows.iter().filter(|r| r.change.is_some_and(|c| c.1)).map(|r| Say::Key(r.key)).collect();
        if !rows.is_empty() {
            let result = say::self_check_result(near, rows.len(), exactly(IN_TUNE));
            let known = rows.iter().any(|r| r.change.is_some());
            let change = if moved.is_empty() { say::self_check_none_moved() } else { say::self_check_moved(moved) };
            s.self_message = self.word(if known { say::two_sentences(result, change) } else { result });
        }
        s.self_results = rows
            .iter()
            .map(|r| Row {
                id: r.key.to_string(),
                title: self.words.key(r.key),
                detail: self.word(r.change.map_or_else(say::self_check_off, |c| say::self_check_off_moved(in_cents(c.0)))),
                trailing: self.word(say::cents_short(in_cents(r.off))),
                tone: curves::tone(r.off),
                badge: if r.change.is_some_and(|c| c.1) { self.word(say::self_check_moved_badge()) } else { String::new() },
                selected: false,
            })
            .collect();
    }
}
