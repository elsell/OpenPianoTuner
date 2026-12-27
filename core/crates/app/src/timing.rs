//! How long each key took. Every reading on Tune is logged with its time; keys that were slow, came back or were left off are
//! marked at the next visit.

use crate::curves::IN_TUNE;
use crate::generated::Screen;
use crate::store::TimeLog;
use crate::Core;
use crate::words::{self, Say, number, say};
use std::collections::BTreeMap;

/// A longer pause (s) isn't work on the key, and counts as this much.
const PAUSE: f64 = 120.0;
const RING: f64 = 2.0;
/// A key was slow when it took this many times as long as the middle one, and at least this many seconds more.
const SLOW: f64 = 1.5;
const LEAST_MORE: f64 = 20.0;
/// More separate goes than this at a key are many: one to tune it, one to touch it up.
const MOST_GOES: usize = 2;
/// Milliseconds between saves of the log.
const SAVE_EVERY: f64 = 15_000.0;

/// Work on one key.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyTime {
    pub seconds: f64,
    /// Separate goes at the key.
    pub goes: usize,
    /// Where it was left, in cents.
    pub left: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Times {
    pub keys: BTreeMap<u8, KeyTime>,
    pub total: f64,
    pub median: f64,
}
impl Times {
    pub fn new(log: &TimeLog) -> Times {
        let mut keys: BTreeMap<u8, KeyTime> = BTreeMap::new();
        let mut last: Option<(u8, f64)> = None;
        for &(n, at, tenths) in &log.readings {
            let k = keys.entry(n).or_default();
            match last {
                Some((same, before)) if same == n => k.seconds += if at - before > PAUSE { RING } else { at - before },
                _ => {
                    k.goes += 1;
                    k.seconds += RING;
                }
            }
            k.left = f64::from(tenths) / 10.0;
            last = Some((n, at));
        }
        let mut each: Vec<f64> = keys.values().map(|k| k.seconds).collect();
        each.sort_by(f64::total_cmp);
        Times { total: each.iter().sum(), median: each.get(each.len() / 2).copied().unwrap_or(0.0), keys }
    }
    /// Why a key is worth care next time: it took long, was gone back to again and again, or was left off.
    fn hard(&self, n: u8) -> Option<Say> {
        let k = self.keys.get(&n)?;
        if k.seconds > (SLOW * self.median).max(self.median + LEAST_MORE) {
            Some(say::slow_times(n, number(k.seconds / self.median, 1)))
        } else if k.goes > MOST_GOES {
            Some(say::slow_goes(n, k.goes - 1))
        } else if k.left.abs() > IN_TUNE {
            Some(say::slow_left(n, words::flat_or_sharp(k.left)))
        } else {
            None
        }
    }
    pub fn difficult(&self) -> Vec<u8> {
        self.keys.keys().filter(|n| self.hard(**n).is_some()).copied().collect()
    }
}

#[derive(Default)]
pub struct Timing {
    saved_at: f64,
    unsaved: bool,
    pub now: Times,
    pub before: Option<Times>,
    pub difficult: Vec<u8>,
    of: String,
    pub revision: u64,
}

impl Core {
    /// Logs a reading of a key. A strike read again a moment later replaces its first reading.
    pub(crate) fn log_time(&mut self, n: u8, cents: f64, live: bool) {
        if self.tab != Screen::Tune || !cents.is_finite() {
            return;
        }
        let (visit, now) = (self.store.visit().id.clone(), self.now);
        let log = self.store.change_time_log(&visit);
        if log.readings.is_empty() {
            log.began = now;
        }
        let at = ((now - log.began) / 100.0).round() / 10.0;
        let tenths = (cents * 10.0).round() as i32;
        match log.readings.last_mut() {
            Some(last) if last.0 == n && at - last.1 < if live { 2.0 } else { 0.6 } => {
                if live {
                    return;
                }
                last.2 = tenths;
            }
            _ => log.readings.push((n, at, tenths)),
        }
        self.timing.unsaved = true;
        self.stale = true;
    }
    pub(crate) fn save_times(&mut self, at_once: bool) {
        if self.timing.unsaved && (at_once || self.now - self.timing.saved_at > SAVE_EVERY) {
            self.timing.unsaved = false;
            self.timing.saved_at = self.now;
            let visit = self.store.visit().id.clone();
            self.store.save_time_log(&visit);
        }
    }
    /// Sums the logs up again when they changed.
    pub(crate) fn sum_times(&mut self) {
        let visit = self.store.visit().id.clone();
        let log = self.store.time_log(&visit);
        let of = format!("{visit}|{}|{:?}", log.map_or(0, |l| l.readings.len()), log.and_then(|l| l.readings.last()));
        if self.timing.of == of {
            return;
        }
        let visits = &self.store.piano().visits;
        let at = visits.iter().position(|v| v.id == visit).unwrap_or(0);
        let before = visits[..at].iter().rev().filter(|v| !v.check).find_map(|v| self.store.time_log(&v.id).filter(|l| !l.readings.is_empty()));
        let before = before.map(Times::new);
        self.timing.now = log.map_or(Times::default(), Times::new);
        self.timing.difficult = before.as_ref().map_or(Vec::new(), Times::difficult);
        self.timing.before = before;
        self.timing.of = of;
        self.timing.revision += 1;
    }
    pub(crate) fn time_words(&self) -> Say {
        let t = &self.timing.now;
        let time = if t.keys.is_empty() { say::tune_no_keys() } else { say::graph_time(words::how_long(t.total), say::keys(t.keys.len())) };
        match self.hard_words(self.tune.key) {
            Some(hard) => say::two_facts(time, hard),
            None => time,
        }
    }
    /// Why this key was hard at the visit before, if it was.
    pub(crate) fn hard_words(&self, n: u8) -> Option<Say> {
        self.timing.before.as_ref()?.hard(n)
    }
}
