//! The sweep: every key once before tuning, to learn the strings, and once after, to show what changed.
//!
//! The before pass stays on a key until its stiffness is known well enough, and gives up after three strikes.

use crate::generated::{SweepState, Tone};
use crate::store::{Kept, Pass, Strike, StringRecord};
use crate::Core;
use crate::words::{self, Say, number, say};
use openpianotuner_dsp::{KEY_COUNT, Stage};
use std::collections::{BTreeMap, VecDeque};

/// A key is good when the logarithm of its stiffness is known this well, from strikes with at least three partials.
const GOOD: f64 = 0.15;
const LEAST_PARTIALS: usize = 3;
const MOST_STRIKES: usize = 3;
/// Above this key few partials can be heard: one strike has to do.
const LAST_RICH_KEY: u8 = 76;
/// Skipping up to this many keys by hand is understood without a word.
const JUMP: u8 = 2;
/// Chance of a strike under which a sound isn't worth a remark.
const HARDLY: f64 = 0.3;
/// The curve is settled when the last five fits stayed within this many cents, over enough of the keyboard.
const SETTLED: f64 = 0.5;
const FITS: usize = 12;
/// Milliseconds a key just read may go on ringing.
const RING: f64 = 4000.0;
/// Fewest measured keys a curve can be locked on.
const LEAST_KEYS: usize = 6;

/// Stiffness as tuners write it: cents that partial k sits above its harmonic, for each k².
pub fn stiffness_cents(b: f64) -> f64 {
    865.617 * b
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    #[default]
    Waiting,
    Good,
    Weak,
    /// Its pitch counts, but it has too few partials to give a stiffness.
    PitchOnly,
    Skipped,
}

#[derive(Clone, Debug, Default)]
pub struct SweptKey {
    pub quality: Quality,
    strikes: Vec<One>,
    tries: usize,
    /// Strikes from before it was asked for again.
    old: usize,
}
#[derive(Clone, Copy, Debug)]
struct One {
    /// Logarithm of the stiffness and its uncertainty.
    ln: Option<(f64, f64)>,
    partials: usize,
}
impl One {
    fn new(s: &Strike) -> One {
        let b = s.string.as_ref();
        One { ln: b.filter(|b| b.used >= LEAST_PARTIALS && b.b > 0.0).map(|b| (b.b.ln(), b.sigma)), partials: b.map_or(0, |b| b.used) }
    }
}
impl SweptKey {
    /// All strikes together: the weighted mean, no surer than their spread allows.
    fn together(&self) -> Option<(f64, f64)> {
        let read: Vec<(f64, f64)> = self.strikes.iter().filter_map(|s| s.ln).collect();
        let weight = |s: f64| s.max(0.05).powi(-2);
        let total: f64 = read.iter().map(|r| weight(r.1)).sum();
        if read.is_empty() {
            return None;
        }
        let mean = read.iter().map(|r| weight(r.1) * r.0).sum::<f64>() / total;
        let n = read.len() as f64;
        let spread = if read.len() > 1 { (read.iter().map(|r| (r.0 - mean).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt() } else { 0.0 };
        Some((mean, total.sqrt().recip().max(spread)))
    }
    /// Decides how good the key is. True when the pass can go on.
    fn judge(&mut self, key: u8, pass: Pass) -> bool {
        let new = self.strikes.len() - self.old;
        self.quality = if self.strikes.is_empty() {
            Quality::Waiting
        } else if pass == Pass::After {
            Quality::Good
        } else {
            let known = self.together();
            let poor = self.strikes.iter().all(|s| s.partials < LEAST_PARTIALS);
            match known {
                Some((_, sigma)) if sigma <= GOOD => Quality::Good,
                None if poor && (key > LAST_RICH_KEY || new >= 2) => Quality::PitchOnly,
                Some(_) if new >= MOST_STRIKES => Quality::Weak,
                None if new >= MOST_STRIKES => Quality::PitchOnly,
                _ => Quality::Waiting,
            }
        };
        self.quality != Quality::Waiting
    }
}

pub struct Sweep {
    pub pass: Pass,
    pub key: u8,
    pub keys: BTreeMap<u8, SweptKey>,
    pub running: bool,
    began: f64,
    /// When the last strike that counted came.
    ended: f64,
    attempts: usize,
    /// The key a tap asked for again, and what it was before.
    asked: Option<(u8, Quality, usize)>,
    message: (Say, Tone),
    last: Option<(u8, Option<StringRecord>)>,
    /// Earlier fits of the curve, oldest first, with the number of keys they rest on.
    pub fits: VecDeque<([f64; KEY_COUNT], usize)>,
    /// Most the curve moved over the last fits, and whether that is little enough.
    change: Option<(f64, bool)>,
    /// The visit and pass all this belongs to.
    of: String,
    /// The best strike so far of each key in this pass, by when it was struck last.
    pub revision: u64,
}
impl Default for Sweep {
    fn default() -> Self {
        Sweep {
            pass: Pass::Before,
            key: 1,
            keys: BTreeMap::new(),
            running: false,
            began: 0.0,
            ended: 0.0,
            attempts: 0,
            asked: None,
            message: (Say::Nothing, Tone::Secondary),
            last: None,
            fits: VecDeque::new(),
            change: None,
            of: String::new(),
            revision: 0,
        }
    }
}
impl Sweep {
    pub(crate) fn has_strikes(&self) -> bool {
        self.keys.values().any(|k| !k.strikes.is_empty())
    }
    fn next(&self, from: u8) -> Option<u8> {
        let waits = |n: &u8| self.keys.get(n).is_none_or(|k| k.quality == Quality::Waiting);
        (from..=88).find(waits).or_else(|| (1..from).find(waits))
    }
    pub fn done(&self) -> usize {
        self.keys.values().filter(|k| !matches!(k.quality, Quality::Waiting | Quality::Skipped)).count()
    }
    fn count(&self, q: Quality) -> usize {
        self.keys.values().filter(|k| k.quality == q).count()
    }
    fn time(&self, now: f64) -> f64 {
        if self.began == 0.0 { 0.0 } else { (if self.running { now } else { self.ended }) - self.began }
    }
    fn say(&mut self, text: Say, tone: Tone) {
        self.message = (text, tone);
    }
    pub fn forget_fits(&mut self) {
        self.fits.clear();
        self.change = None;
    }
}
fn first_words(pass: Pass) -> Say {
    if pass == Pass::After { say::sweep_first_after() } else { say::sweep_first() }
}

impl Core {
    /// Reads the progress of the pass from the strikes saved in this visit, after a start or a change of piano, visit or pass.
    pub(crate) fn sweep_resume(&mut self) {
        let visit = self.store.visit().clone();
        let of = format!("{}|{:?}", visit.id, self.sweep.pass);
        if self.sweep.of == of {
            return;
        }
        let pass = self.sweep.pass;
        let from = if pass == Pass::After { visit.after_from } else { visit.before_from };
        let mut sweep = Sweep { pass, of, revision: self.sweep.revision + 1, ..Sweep::default() };
        for s in self.store.in_visit(&visit.id).filter(|s| s.pass == pass && s.at >= from) {
            let k = sweep.keys.entry(s.key).or_default();
            k.strikes.push(One::new(s));
            k.tries += 1;
            sweep.attempts += 1;
            sweep.began = if sweep.began == 0.0 { s.at } else { sweep.began };
            sweep.ended = s.at;
        }
        for (n, k) in &mut sweep.keys {
            k.judge(*n, pass);
        }
        sweep.key = sweep.next(sweep.keys.keys().next_back().map_or(1, |n| (n + 1).min(88))).unwrap_or(88);
        sweep.say(if sweep.keys.is_empty() { first_words(pass) } else { say::sweep_go_on(sweep.key) }, Tone::Secondary);
        if sweep.done() + sweep.count(Quality::Skipped) >= 88 {
            sweep.say(say::sweep_pass_done(), Tone::Good);
        }
        self.sweep = sweep;
        self.test_follows_screen();
    }
    pub(crate) fn sweep_set_pass(&mut self, after: bool) {
        self.sweep.pass = if after { Pass::After } else { Pass::Before };
        self.sweep_resume();
    }
    pub(crate) fn sweep_restart(&mut self) {
        let (now, visit, pass) = (self.now, self.store.visit().id.clone(), self.sweep.pass);
        self.store.change_this_piano(|p| {
            for v in p.visits.iter_mut().filter(|v| v.id == visit) {
                *(if pass == Pass::After { &mut v.after_from } else { &mut v.before_from }) = now;
            }
        });
        self.sweep.of.clear();
        self.sweep_resume();
    }
    pub(crate) fn sweep_go_to(&mut self, n: u8) {
        self.sweep.key = n;
        self.sweep.asked = None;
        // tapping a key asks for it again
        if let Some(k) = self.sweep.keys.get_mut(&n) {
            self.sweep.asked = Some((n, k.quality, k.old));
            k.quality = Quality::Waiting;
            k.old = k.strikes.len();
        }
        self.sweep.say(say::sweep_strike(n), Tone::Secondary);
        self.sweep.revision += 1;
        self.test_follows_screen();
    }
    /// A finger that picked a key moved on to another. The keys it only passed stay as they were.
    pub(crate) fn sweep_slide_to(&mut self, n: u8) {
        if n == self.sweep.key {
            return;
        }
        if let Some((passed, quality, old)) = self.sweep.asked.take()
            && let Some(k) = self.sweep.keys.get_mut(&passed).filter(|k| k.quality == Quality::Waiting && k.old == k.strikes.len())
        {
            (k.quality, k.old) = (quality, old);
        }
        self.sweep_go_to(n);
    }
    pub(crate) fn sweep_skip(&mut self) {
        let n = self.sweep.key;
        let k = self.sweep.keys.entry(n).or_default();
        if k.quality == Quality::Waiting {
            // a key that was asked for again keeps what it had
            if k.strikes.is_empty() {
                k.quality = Quality::Skipped;
            } else {
                k.old = 0;
                if !k.judge(n, self.sweep.pass) {
                    k.quality = Quality::Weak;
                }
            }
        }
        self.sweep_go_on(n, say::sweep_skipped(n), Tone::Secondary);
    }
    pub(crate) fn sweep_redo_weak(&mut self) {
        for k in self.sweep.keys.values_mut().filter(|k| matches!(k.quality, Quality::Weak | Quality::Skipped)) {
            k.quality = Quality::Waiting;
            k.old = k.strikes.len();
        }
        if let Some(n) = self.sweep.next(1) {
            self.sweep.key = n;
            self.sweep.running = self.sweep.began > 0.0;
            self.sweep.say(say::sweep_redo(n), Tone::Secondary);
        }
        self.sweep.revision += 1;
        self.test_follows_screen();
    }
    fn sweep_go_on(&mut self, n: u8, said: Say, tone: Tone) {
        self.sweep.revision += 1;
        match self.sweep.next((n + 1).min(88)) {
            Some(next) => {
                self.sweep.key = next;
                self.sweep.say(say::sweep_next(said, next), tone);
            }
            None => {
                self.sweep.running = false;
                self.sweep.ended = self.now;
                let s = &self.sweep;
                let mut parts = vec![say::sweep_count_good(s.count(Quality::Good))];
                let others: [(Quality, fn(usize) -> Say); 3] = [(Quality::Weak, say::sweep_count_weak), (Quality::PitchOnly, say::sweep_count_pitch_only), (Quality::Skipped, say::sweep_count_skipped)];
                parts.extend(others.into_iter().filter(|(q, _)| s.count(*q) > 0).map(|(q, says)| says(s.count(q))));
                let time = words::clock(s.time(self.now));
                let text = if s.pass == Pass::After { say::sweep_done_after(time, parts) } else { say::sweep_done(time, parts) };
                self.sweep.say(text, Tone::Good);
            }
        }
        self.test_follows_screen();
    }

    pub(crate) fn sweep_strike(&mut self, strike: openpianotuner_dsp::Strike) {
        let (segment, analysis) = (&strike.segment, &strike.analysis);
        if segment.info.stage == Stage::Early {
            return;
        }
        let expected = self.sweep.key;
        let at = self.moment(segment.info.onset);
        let judged = analysis.judgement.as_ref().map(|j| (j.key.number() as u8, j.probability));
        let sure = judged.map_or(0.0, |j| j.1);
        let mut reading = analysis.reading.clone().filter(|r| (expected..=expected + JUMP).contains(&(r.key.number() as u8)));
        if reading.is_none() && judged.is_some_and(|j| j.0 == expected && j.1 >= HARDLY) {
            reading = self.read_as(segment, expected);
        }
        if reading.is_none() && sure < HARDLY {
            // the tail of a ring, a bump, the room: nothing to count
            if self.sweep.running {
                self.sweep.say(say::sweep_no_strike(expected), Tone::Secondary);
            }
            self.tune.decide(say::decision_ignored(), say::sweep_waiting_for(expected), at, Tone::Muted);
            return;
        }
        // the key just read, still ringing: no mistake
        if reading.is_none() && judged.is_some_and(|j| self.sweep.last.as_ref().is_some_and(|l| l.0 == j.0)) && at - self.sweep.ended < RING {
            return;
        }
        if self.sweep.began == 0.0 {
            self.sweep.began = at;
        }
        self.sweep.running = true;
        self.sweep.attempts += 1;
        let Some(r) = reading else {
            self.sweep.keys.entry(expected).or_default().tries += 1;
            let text = match (&analysis.reading, judged) {
                (Some(_), Some((n, _))) => say::sweep_other_key(n, expected),
                _ => say::sweep_not_clear(expected),
            };
            self.tune.decide(say::sweep_not(expected), judged.map_or(Say::Nothing, |j| say::sweep_heard(j.0, number(j.1, 2))), at, Tone::Muted);
            self.sweep.say(text, Tone::Near);
            return;
        };
        let n = r.key.number() as u8;
        for passed in expected..n {
            let k = self.sweep.keys.entry(passed).or_default();
            if k.quality == Quality::Waiting && k.strikes.is_empty() {
                k.quality = Quality::Skipped;
            }
        }
        self.sweep.ended = at;
        let pass = self.sweep.pass;
        let (strike, sound) = self.record(segment, &r, sure, pass);
        let string = strike.string.clone();
        let used = string.as_ref().map_or(0, |s| s.used);
        self.tune.partials = string.clone().map(|s| (n, s));
        self.sweep.last = Some((n, string));
        let k = self.sweep.keys.entry(n).or_default();
        k.strikes.push(One::new(&strike));
        k.tries += 1;
        let moves_on = k.judge(n, pass);
        let quality = k.quality;
        self.store.add_strike(strike, sound);
        self.tune.key = n;
        self.strikes_changed();
        if pass == Pass::Before {
            self.sweep_fit();
        }
        self.tune.decide(say::decision_taken(n), say::decision_taken_why(number(sure, 3), say::partials(used)), at, Tone::Good);
        if moves_on {
            let (text, tone) = match quality {
                Quality::Weak => (say::sweep_weak(n, MOST_STRIKES), Tone::Near),
                Quality::PitchOnly => (say::sweep_pitch_only(n), Tone::Secondary),
                _ => (say::sweep_read(n), Tone::Good),
            };
            self.sweep_go_on(n, text, tone);
        } else {
            let again = if used < LEAST_PARTIALS { say::sweep_again_partials(n) } else { say::sweep_again_loose(n) };
            self.sweep.key = n;
            self.sweep.revision += 1;
            self.sweep.say(again, Tone::Near);
        }
        self.test_follows_screen();
    }

    /// Adds the newest fit and measures how much the curve still moves.
    fn sweep_fit(&mut self) {
        let live = self.curves.live(&self.store);
        let measured = live.strings.len();
        let (lowest, highest) = live.strings.iter().fold((99, 0), |(lo, hi), s| (lo.min(s.key.number()), hi.max(s.key.number())));
        let newest = live.curve.first_partial;
        let fits = &mut self.sweep.fits;
        fits.push_back((newest, measured));
        if fits.len() > FITS {
            fits.pop_front();
        }
        self.sweep.change = (fits.len() >= 6 && measured >= 12).then(|| {
            let earlier = fits.iter().rev().skip(1).take(5);
            let most = earlier.flat_map(|f| f.0.iter().zip(&newest).map(|(a, b)| (a - b).abs())).fold(0.0, f64::max);
            (most, most < SETTLED && lowest <= 24 && highest >= 64)
        });
    }
    pub(crate) fn sweep_lock(&mut self) {
        // finishes every method's curve, so that switching between them later moves nothing either
        let a4 = self.store.aims().a4;
        let live = self.curves.live(&self.store);
        let (kept, keys) = (Kept::new(&live.basis.plan(a4), live.model.lowest_plain), live.strings.len());
        self.store.lock(kept, keys);
        self.targets_changed();
        self.sweep.say(say::sweep_locked(say::keys(keys)), Tone::Good);
    }
    pub(crate) fn sweep_unlock(&mut self) {
        self.store.unlock();
        self.targets_changed();
        self.sweep.say(say::sweep_unlocked(), Tone::Secondary);
    }

    pub(crate) fn view_sweep(&self, s: &mut SweepState) {
        let w = &self.sweep;
        s.pass = if w.pass == Pass::After { "after".into() } else { "before".into() };
        let done = w.done();
        s.count = self.word(say::part_of(done, 88));
        s.time = self.word(words::clock(w.time(self.now)));
        s.per_key = if done > 0 { self.word(Say::Number(number(w.attempts as f64 / done as f64, 1))) } else { "".into() };
        s.key = self.words.key(w.key);
        let here = w.keys.get(&w.key);
        let struck = here.map_or(0, |k| k.strikes.len() - k.old);
        let measuring = self.tune.measured_for(self.now).is_some();
        let state;
        (state, s.key_tone) = match () {
            () if measuring => (say::sweep_state_ring(), Tone::Accent),
            () if struck > 0 => (say::sweep_state_again(), Tone::Near),
            () if w.next(1).is_none() => (say::sweep_state_all(), Tone::Good),
            () if !self.ear.is_open() => (say::sweep_state_listen(), Tone::Plain),
            () => (say::sweep_state_waiting(), Tone::Plain),
        };
        s.key_state = self.word(state);
        let most = if w.pass == Pass::After || w.key > LAST_RICH_KEY { 1 } else { MOST_STRIKES };
        s.tries = self.word(say::part_of(struck.min(most), most));
        s.partials = w.last.as_ref().map_or("".into(), |l| self.word(Say::Count(l.1.as_ref().map_or(0, |b| b.used))));
        s.stiffness = w.last.as_ref().and_then(|l| w.keys.get(&l.0)?.together()).map_or("".into(), |(ln, sigma)| {
            let cents = stiffness_cents(ln.exp());
            self.word(say::sweep_stiffness(number(cents, 2), number((cents * sigma).max(0.01), 2)))
        });
        s.fit = w.last.as_ref().map_or("".into(), |l| {
            let quality = w.keys.get(&l.0).map_or(Quality::Waiting, |k| k.quality);
            let word = match quality {
                Quality::Good => "good",
                Quality::Weak => "weak",
                Quality::PitchOnly => "pitch-only",
                Quality::Waiting | Quality::Skipped => "again",
            };
            self.word(say::sweep_fit(l.0, word))
        });
        (s.message, s.message_tone) = (self.words.say(&w.message.0), w.message.1);
        s.has_weak = !w.running && w.count(Quality::Weak) + w.count(Quality::Skipped) > 0;
        let measured = self.curves.latest_live().map_or(0, |l| l.strings.len());
        s.stiffness_title = self.word(if measured == 0 { say::sweep_measured_none() } else { say::sweep_measured(say::strings(measured)) });
        let lock = self.store.piano().lock.as_ref();
        s.curve_title = self.word(match (lock, w.change) {
            (Some(l), _) => say::sweep_curve_locked(l.at),
            (None, Some((_, true))) => say::sweep_curve_settled(),
            (None, Some((change, false))) => say::sweep_curve_settling_by(number(change, 1)),
            (None, None) if measured > 0 => say::sweep_curve_settling(),
            (None, None) => say::sweep_curve_typical(),
        });
        (s.curve_state, s.curve_tone) = match lock {
            Some(l) => (self.word(say::sweep_lock_state(say::keys(l.keys))), Tone::Good),
            None => (self.word(say::sweep_lock_state_none()), if w.change.is_some_and(|c| c.1) { Tone::Good } else { Tone::Near }),
        };
        (s.locked, s.unlocked) = (lock.is_some(), lock.is_none());
        s.can_lock = measured >= LEAST_KEYS;
    }
    /// The parts of the sweep that move with time.
    pub(crate) fn view_sweep_live(&self, s: &mut SweepState) {
        s.time = self.word(words::clock(self.sweep.time(self.now)));
        if self.tune.measured_for(self.now).is_some() {
            s.key_state = self.word(say::sweep_state_ring());
            s.key_tone = Tone::Accent;
        }
    }
}
