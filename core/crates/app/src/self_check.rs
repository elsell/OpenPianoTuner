//! A client's own check between tunings: nine keys, one at a time, each lit on the keyboard. It is kept as a visit of its own.

use crate::curves::{self, IN_TUNE};
use crate::generated::{ClientState, Row, Screen, Tone};
use crate::export::{self, Export};
use crate::store::{Pass, Strike, Visit};
use crate::words::{Say, cents as in_cents, exactly, say};
use crate::{Core, Effect};
use opentuner_dsp::{Segment, Stage, StrikeReading, cents};
use serde_json::{Value, json};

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
    /// The visit its strikes are filed under.
    pub fn visit(&self) -> &str {
        &self.visit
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

/// Which keys moved since the last tuning. None when there was none to compare with.
fn moved_words(keys: &[Compared]) -> Option<Say> {
    let moved: Vec<Say> = keys.iter().filter(|k| k.change.is_some_and(|c| c.1)).map(|k| Say::Key(k.key)).collect();
    let is_known = keys.iter().any(|k| k.change.is_some());
    is_known.then(|| if moved.is_empty() { say::self_check_none_moved() } else { say::self_check_moved(moved) })
}

const FORMAT: &str = "opentuner-self-check";
/// The most a file may hold: a check has one strike for each key, and each rings for a few seconds.
const LONGEST: usize = 2_000_000;

/// The visit and the strikes in a file, or None when it isn't a whole self-check. It comes from outside, so nothing in it is trusted.
pub(crate) fn read_file(data: &[u8]) -> Option<(Visit, Vec<(Strike, Vec<u8>)>)> {
    let mut file: Value = serde_json::from_slice(data).ok()?;
    if file["format"] != FORMAT {
        return None;
    }
    let is_id = |id: &str| (1..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric());
    let visit: Visit = serde_json::from_value(file["visit"].take()).ok()?;
    let visit = Visit { id: visit.id, began: visit.began, check: true, targets_from: visit.began, ..Visit::default() };
    if !is_id(&visit.id) || !(visit.began > 0.0) {
        return None;
    }
    let mut strikes = Vec::new();
    for mut one in file["strikes"].as_array_mut()?.drain(..).take(88) {
        let sound = one["sound"].take();
        let sound = export::from_base64(sound.as_str().unwrap_or_default()).filter(|s| s.len() <= LONGEST)?;
        let s: Strike = serde_json::from_value(one).ok()?;
        let clip = s.clip.clone().filter(|c| (4_000.0..=200_000.0).contains(&c.rate));
        let is_sound = is_id(&s.id) && (1..=88).contains(&s.key) && (1..=40).contains(&s.partial) && s.frequency > 0.0 && s.frequency < 30_000.0 && s.at > 0.0;
        if !is_sound || s.visit != visit.id {
            return None;
        }
        strikes.push((Strike { pass: Pass::Check, settled: true, clip, ..s }, sound));
    }
    (!strikes.is_empty()).then_some((visit, strikes))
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

    // ---- as a file ----

    /// Hands the check over as one file, with the sound of its keys.
    pub(crate) fn self_check_send(&mut self) {
        let Some(visit) = self.self_check.as_ref().map(|c| c.visit.clone()) else { return };
        let strikes = self.store.in_visit(&visit).map(|s| s.id.clone()).collect();
        self.gather(Export::SelfCheck { visit }, strikes);
    }
    pub(crate) fn hand_over_self_check(&mut self, id: &str) {
        let piano = self.store.piano();
        let Some(visit) = piano.visits.iter().find(|v| v.id == id) else { return };
        let strikes: Vec<Value> = self.store.in_visit(id).map(|s| self.with_sound(s, &s.id)).collect();
        let about = json!({ "format": FORMAT, "version": 1, "app": self.device.app, "piano": piano.name, "visit": visit, "sound": export::SOUND });
        let name = export::file_name("self-check", &piano.name, &crate::words::stamp(visit.began, self.device.minutes_from_utc));
        self.hand_over(&name, &about, vec![("strikes", strikes)]);
    }
    /// The person picked this file: a client's self-check, to be kept as a visit of the piano it was opened for.
    pub fn opened(&mut self, data: &[u8]) {
        if self.now == 0.0 || self.store.pianos.is_empty() {
            return;
        }
        self.stale = true;
        self.effects.push(Effect::Close);
        let piano = self.desk.self_check_of.take();
        let Some((visit, strikes)) = read_file(data) else {
            self.show_tab(Screen::Client); // where the notice stands
            self.notice = Some(say::self_check_no_file());
            return;
        };
        if let Some(piano) = piano.filter(|p| *p != self.store.piano().id) {
            self.open_piano(&piano);
        }
        let id = visit.id.clone();
        if let Some(piano) = self.store.pianos.iter().find(|p| p.visits.iter().any(|v| v.id == id)).map(|p| p.id.clone()) {
            if piano != self.store.piano().id {
                self.open_piano(&piano);
            }
            self.notice = Some(say::self_check_here_already());
        } else {
            let began = visit.began;
            let piano = self.store.piano().id.clone();
            self.keep_check(&piano, visit, strikes);
            let keys = self.compared(&id);
            let near = keys.iter().filter(|k| k.off.abs() <= IN_TUNE).count();
            let result = say::self_check_opened(began, near, keys.len(), exactly(IN_TUNE));
            self.notice = Some(moved_words(&keys).map_or(result.clone(), |moved| say::two_sentences(result, moved)));
        }
        self.show_tab(Screen::Client);
        self.show_check(&id);
    }
    /// Turns the Client screen to a check.
    pub(crate) fn show_check(&mut self, visit: &str) {
        self.stop_clips();
        self.client.presenting = false;
        self.client.heard = None;
        self.client.visit = visit.to_owned();
        self.client.revision += 1;
    }

    /// Files a check that came from a client under this piano.
    pub(crate) fn keep_check(&mut self, piano: &str, visit: Visit, strikes: Vec<(Strike, Vec<u8>)>) {
        // the visit being worked on stays the newest that isn't a check, wherever this one falls
        self.store.change_piano(piano, |p| {
            let at = p.visits.partition_point(|v| v.began <= visit.began);
            p.visits.insert(at, visit);
        });
        for (strike, sound) in strikes {
            // an id that is taken belongs to another strike
            if self.store.strike(&strike.id).is_none() {
                self.store.add_strike(strike, sound);
            }
        }
        self.strikes_changed();
    }
    /// One strike of a check with its sound, as text. A check goes to the tuner strike by strike.
    pub(crate) fn check_part(visit: &Visit, strike: &Strike, sound: Option<&[u8]>) -> String {
        let clip = strike.clip.clone().filter(|_| sound.is_some());
        let mut strike = serde_json::to_value(Strike { clip, ..strike.clone() }).expect("plain data");
        strike["sound"] = sound.map_or(Value::Null, |s| export::base64(s).into());
        json!({ "format": FORMAT, "version": 1, "visit": visit, "strikes": [strike] }).to_string()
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
        let has_some = s.self_done && self.store.in_visit(&c.visit).next().is_some();
        let goes = self.self_check_goes().filter(|_| has_some);
        s.self_can_send = has_some && goes.is_none();
        s.self_uploads = goes.is_some();
        s.self_goes = goes.map_or(String::new(), |g| self.word(g));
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
        if !rows.is_empty() {
            let result = say::self_check_result(near, rows.len(), exactly(IN_TUNE));
            s.self_message = self.word(match moved_words(&rows) {
                Some(moved) => say::two_sentences(result, moved),
                None => result,
            });
        }
        s.self_results = self.compared_rows(&c.visit);
    }
    /// A line for each key of a check.
    pub(crate) fn compared_rows(&self, visit: &str) -> Vec<Row> {
        self.compared(visit)
            .iter()
            .map(|r| Row {
                id: r.key.to_string(),
                title: self.words.key(r.key),
                detail: self.word(r.change.map_or_else(say::self_check_off, |c| say::self_check_off_moved(in_cents(c.0)))),
                trailing: self.word(say::cents_short(in_cents(r.off))),
                tone: curves::tone(r.off),
                badge: if r.change.is_some_and(|c| c.1) { self.word(say::self_check_moved_badge()) } else { String::new() },
                selected: false,
                heading: false,
            })
            .collect()
    }
}
