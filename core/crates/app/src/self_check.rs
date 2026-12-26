//! A client's own check between tunings: nine keys, one at a time, each lit on the keyboard. It is kept as a visit of its own.

use crate::curves::{self, IN_TUNE};
use crate::generated::{ClientState, Row, Screen, Tone};
use crate::store::{Pass, Strike};
use crate::{Core, Effect, wording};
use opentuner_dsp::{Segment, Stage, StrikeReading, cents};

/// The keys asked for, and how to find each.
pub const KEYS: [(u8, &str); 9] = [
    (4, "The C three octaves below middle C"),
    (16, "The C two octaves below middle C"),
    (28, "The C below middle C"),
    (37, "The A just below middle C"),
    (40, "Middle C"),
    (49, "The A just above middle C"),
    (52, "The C above middle C"),
    (64, "The C two octaves above middle C"),
    (76, "The C three octaves above middle C"),
];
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
    message: (String, Tone),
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
        self.self_check = Some(SelfCheck { visit: id, at: 0, tries: 0, best: None, message: ("Press this key firmly once and let it ring.".into(), Tone::Secondary), skipped: Vec::new(), last: None });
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
        c.message = ("Skipped. Press this key firmly once and let it ring.".into(), Tone::Secondary);
        self.self_check_next();
    }
    fn self_check_next(&mut self) {
        let Some(c) = &mut self.self_check else { return };
        (c.at, c.tries, c.best) = (c.at + 1, 0, None);
        if c.key().is_none() {
            c.message = ("Thank you, that's all the keys.".into(), Tone::Good);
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
        let name = wording::name(expected);
        let Some(c) = &mut self.self_check else { return };
        let Some(r) = reading else {
            let Some((n, sure)) = judged else { return };
            // the tail of a ring, the room, or the last key still sounding: no mistake of the client's
            if sure < HARDLY || c.last.is_some_and(|(k, at)| k == n && now - at < 4000.0) {
                return;
            }
            let heard = strike.analysis.is_accepted() && n.abs_diff(expected) <= 24;
            c.message = if heard {
                (format!("That sounded like {}. Press the lit key, {name}.", wording::name(n)), Tone::Near)
            } else {
                ("That wasn't clear. Press the lit key once, firmly, and let it ring.".into(), Tone::Near)
            };
            return;
        };
        c.tries += 1;
        let unsure = |r: &StrikeReading| r.sigma.unwrap_or(9.0);
        if c.best.as_ref().is_none_or(|b| unsure(&r) < unsure(&b.1)) {
            c.best = Some((segment.clone(), r, judged.map_or(0.0, |j| j.1)));
        }
        if c.best.as_ref().is_some_and(|b| unsure(&b.1) > UNSURE) && c.tries < TRIES {
            c.message = ("Heard it, but not clearly enough. Press it again and let it ring.".into(), Tone::Near);
            return;
        }
        let Some((segment, r, sure)) = c.best.take() else { return };
        c.last = Some((expected, now));
        c.message = (format!("Got {name}. Now the next lit key."), Tone::Good);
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
        s.self_title = "Piano self-check".into();
        let Some(c) = &self.self_check else { return };
        s.self_running = c.key().is_some();
        s.self_done = !s.self_running;
        s.self_progress = format!("Key {} of {}", (c.at + 1).min(KEYS.len()), KEYS.len());
        s.self_key = c.key().map_or(String::new(), wording::name);
        s.self_where = KEYS.get(c.at).map_or(String::new(), |k| k.1.into());
        (s.self_message, s.self_tone) = c.message.clone();
        if s.self_running && !self.ear.is_open() {
            (s.self_message, s.self_tone) = ("Tap Listen, then press the lit key.".into(), Tone::Secondary);
        }
        if s.self_running {
            return;
        }
        let rows = self.compared(&c.visit);
        let near = rows.iter().filter(|r| r.off.abs() <= IN_TUNE).count();
        let moved: Vec<String> = rows.iter().filter(|r| r.change.is_some_and(|c| c.1)).map(|r| wording::name(r.key)).collect();
        if !rows.is_empty() {
            let change = if moved.is_empty() { "No key moved since the last tuning.".into() } else { format!("Moved since the last tuning: {}.", wording::listed(&moved)) };
            let known = rows.iter().any(|r| r.change.is_some());
            s.self_message = format!("Thank you. {near} of {} keys are within {IN_TUNE} cents. {}", rows.len(), if known { &change } else { "" });
            s.self_message = s.self_message.trim_end().into();
        }
        s.self_results = rows
            .iter()
            .map(|r| Row {
                id: r.key.to_string(),
                title: wording::name(r.key),
                detail: r.change.map_or("from its target".into(), |c| format!("from its target, {} since the last tuning", wording::cents(c.0))),
                trailing: format!("{} c", wording::cents(r.off)),
                tone: curves::tone(r.off),
                badge: if r.change.is_some_and(|c| c.1) { "Moved".into() } else { String::new() },
                selected: false,
            })
            .collect();
    }
}
