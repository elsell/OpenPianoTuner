//! How long each key took. Every reading on Tune is logged with its time; keys that were slow, came back or were left off are
//! marked at the next visit.

use crate::curves::IN_TUNE;
use crate::generated::Screen;
use crate::store::TimeLog;
use crate::{Core, wording};
use std::collections::BTreeMap;

/// A longer pause (s) isn't work on the key, and counts as this much.
const PAUSE: f64 = 120.0;
const RING: f64 = 2.0;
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
    /// Keys worth care next time.
    pub fn difficult(&self) -> Vec<u8> {
        let hard = |k: &KeyTime| k.seconds > (2.0 * self.median).max(60.0) || k.goes >= 3 || k.left.abs() > IN_TUNE;
        self.keys.iter().filter(|(_, k)| hard(k)).map(|(n, _)| *n).collect()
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
    pub(crate) fn time_words(&self) -> String {
        let t = &self.timing.now;
        if t.keys.is_empty() { "No keys yet".into() } else { format!("{}, {}", wording::how_long(t.total), wording::count(t.keys.len(), "key", "keys")) }
    }
}
