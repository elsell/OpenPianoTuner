//! The sweep: every key once before tuning, to learn the strings, and once after, to show what changed.
//!
//! The before pass stays on a key until its stiffness is known well enough, and gives up after three strikes.

use crate::generated::{SweepState, Tone};
use crate::store::{Kept, Pass, Strike, StringRecord};
use crate::{Core, wording};
use opentuner_dsp::{KEY_COUNT, Stage};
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
    message: (String, Tone),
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
            message: (String::new(), Tone::Secondary),
            last: None,
            fits: VecDeque::new(),
            change: None,
            of: String::new(),
            revision: 0,
        }
    }
}
impl Sweep {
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
    fn say(&mut self, text: impl Into<String>, tone: Tone) {
        self.message = (text.into(), tone);
    }
    pub fn forget_fits(&mut self) {
        self.fits.clear();
        self.change = None;
    }
}
fn first_words(pass: Pass) -> &'static str {
    if pass == Pass::After { "Strike each key once more from A0 up, now that it is tuned." } else { "Strike each key once from A0 up, firmly, and let it ring about 2 seconds." }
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
        sweep.say(if sweep.keys.is_empty() { first_words(pass).into() } else { format!("Go on with {}.", wording::name(sweep.key)) }, Tone::Secondary);
        if sweep.done() + sweep.count(Quality::Skipped) >= 88 {
            sweep.say("This pass is done.", Tone::Good);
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
        self.sweep.say(format!("Strike {}.", wording::name(n)), Tone::Secondary);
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
        self.sweep_go_on(n, format!("{} skipped.", wording::name(n)), Tone::Secondary);
    }
    pub(crate) fn sweep_redo_weak(&mut self) {
        for k in self.sweep.keys.values_mut().filter(|k| matches!(k.quality, Quality::Weak | Quality::Skipped)) {
            k.quality = Quality::Waiting;
            k.old = k.strikes.len();
        }
        if let Some(n) = self.sweep.next(1) {
            self.sweep.key = n;
            self.sweep.running = self.sweep.began > 0.0;
            self.sweep.say(format!("Weak and skipped keys once more, from {}.", wording::name(n)), Tone::Secondary);
        }
        self.sweep.revision += 1;
        self.test_follows_screen();
    }
    fn sweep_go_on(&mut self, n: u8, said: String, tone: Tone) {
        self.sweep.revision += 1;
        match self.sweep.next((n + 1).min(88)) {
            Some(next) => {
                self.sweep.key = next;
                self.sweep.say(format!("{said} Next {}.", wording::name(next)), tone);
            }
            None => {
                self.sweep.running = false;
                self.sweep.ended = self.now;
                let s = &self.sweep;
                let mut parts = vec![format!("{} good", s.count(Quality::Good))];
                for (q, word) in [(Quality::Weak, "weak"), (Quality::PitchOnly, "pitch only"), (Quality::Skipped, "skipped")] {
                    if s.count(q) > 0 {
                        parts.push(format!("{} {word}", s.count(q)));
                    }
                }
                let then = if s.pass == Pass::After { "The Client screen shows what changed." } else { "Lock the curve, then tune." };
                let text = format!("Done in {}: {}. {then}", wording::clock(s.time(self.now)), wording::listed(&parts));
                self.sweep.say(text, Tone::Good);
            }
        }
        self.test_follows_screen();
    }

    pub(crate) fn sweep_strike(&mut self, strike: opentuner_dsp::Strike) {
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
                self.sweep.say(format!("No clear strike there. Strike {}.", wording::name(expected)), Tone::Secondary);
            }
            self.tune.decide("Sound ignored", format!("waiting for {}", wording::name(expected)), at, Tone::Muted);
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
            let want = wording::name(expected);
            let text = match (&analysis.reading, judged) {
                (Some(_), Some((n, _))) => format!("That sounded like {}, not {want}. Strike {want}, or tap {} on the keyboard to go there.", wording::name(n), wording::name(n)),
                _ => format!("That wasn't clear. Strike {want} again."),
            };
            self.tune.decide(format!("Not {want}"), judged.map_or(String::new(), |j| format!("heard {}, sure {:.2}", wording::name(j.0), j.1)), at, Tone::Muted);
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
        self.tune.decide(format!("{} taken", wording::name(n)), format!("sure {sure:.3}, {}", wording::count(used, "partial", "partials")), at, Tone::Good);
        let name = wording::name(n);
        if moves_on {
            let (text, tone) = match quality {
                Quality::Weak => (format!("{name} is still loose after {MOST_STRIKES} strikes, so it is marked weak."), Tone::Near),
                Quality::PitchOnly => (format!("{name} read, but it has too few partials to measure its stiffness."), Tone::Secondary),
                _ => (format!("{name} read."), Tone::Good),
            };
            self.sweep_go_on(n, text, tone);
        } else {
            let why = if used < LEAST_PARTIALS { "too few partials came through" } else { "its strikes don't agree well enough yet" };
            self.sweep.key = n;
            self.sweep.revision += 1;
            self.sweep.say(format!("Strike {name} again: {why}."), Tone::Near);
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
        let a4 = self.store.settings.a4;
        let live = self.curves.live(&self.store);
        let (kept, keys) = (Kept::new(&live.basis.plan(a4), live.model.lowest_plain), live.strings.len());
        self.store.lock(kept, keys);
        self.targets_changed();
        self.sweep.say(format!("Curve locked on {}. Targets on Tune come from it now.", wording::count(keys, "key", "keys")), Tone::Good);
    }
    pub(crate) fn sweep_unlock(&mut self) {
        self.store.unlock();
        self.targets_changed();
        self.sweep.say("Curve unlocked. Targets follow the strikes so far.", Tone::Secondary);
    }

    pub(crate) fn view_sweep(&self, s: &mut SweepState) {
        let w = &self.sweep;
        s.pass = if w.pass == Pass::After { "after".into() } else { "before".into() };
        let done = w.done();
        s.count = format!("{done} of 88");
        s.time = wording::clock(w.time(self.now));
        s.per_key = if done > 0 { format!("{:.1}", w.attempts as f64 / done as f64) } else { "".into() };
        s.key = wording::name(w.key);
        let here = w.keys.get(&w.key);
        let struck = here.map_or(0, |k| k.strikes.len() - k.old);
        let measuring = self.tune.measured_for(self.now).is_some();
        (s.key_state, s.key_tone) = match () {
            () if measuring => ("Let it ring".into(), Tone::Accent),
            () if struck > 0 => ("Once more".into(), Tone::Near),
            () if w.next(1).is_none() => ("All read".into(), Tone::Good),
            () if !self.ear.is_open() => ("Tap Listen, then strike it".into(), Tone::Plain),
            () => ("Waiting for a strike".into(), Tone::Plain),
        };
        let most = if w.pass == Pass::After || w.key > LAST_RICH_KEY { 1 } else { MOST_STRIKES };
        s.tries = format!("{} of {most}", struck.min(most));
        s.partials = w.last.as_ref().map_or("".into(), |l| l.1.as_ref().map_or(0, |b| b.used).to_string());
        s.stiffness = w.last.as_ref().and_then(|l| w.keys.get(&l.0)?.together()).map_or("".into(), |(ln, sigma)| {
            let cents = stiffness_cents(ln.exp());
            format!("{cents:.2} ± {:.2} cents", (cents * sigma).max(0.01))
        });
        s.fit = w.last.as_ref().map_or("".into(), |l| {
            let quality = w.keys.get(&l.0).map_or(Quality::Waiting, |k| k.quality);
            let word = match quality {
                Quality::Good => "good",
                Quality::Weak => "weak",
                Quality::PitchOnly => "pitch only",
                Quality::Waiting | Quality::Skipped => "again",
            };
            format!("{}, {word}", wording::name(l.0))
        });
        (s.message, s.message_tone) = w.message.clone();
        s.has_weak = !w.running && w.count(Quality::Weak) + w.count(Quality::Skipped) > 0;
        let measured = self.curves.latest_live().map_or(0, |l| l.strings.len());
        s.stiffness_title = if measured == 0 { "Nothing measured yet".into() } else { format!("{} measured", wording::count(measured, "string", "strings")) };
        let lock = self.store.piano().lock.as_ref();
        s.curve_title = match (lock, w.change) {
            (Some(l), _) => format!("Locked {}", self.local().date(l.at)),
            (None, Some((_, true))) => "Settled".into(),
            (None, Some((change, false))) => format!("Settling, last change {change:.1} cents"),
            (None, None) if measured > 0 => "Settling".into(),
            (None, None) => "A typical piano until keys are read".into(),
        };
        (s.curve_state, s.curve_tone) = match lock {
            Some(l) => (format!("Locked on {}", wording::count(l.keys, "key", "keys")), Tone::Good),
            None => ("Not locked".into(), if w.change.is_some_and(|c| c.1) { Tone::Good } else { Tone::Near }),
        };
        (s.locked, s.unlocked) = (lock.is_some(), lock.is_none());
        s.can_lock = measured >= LEAST_KEYS;
    }
    /// The parts of the sweep that move with time.
    pub(crate) fn view_sweep_live(&self, s: &mut SweepState) {
        s.time = wording::clock(self.sweep.time(self.now));
        if self.tune.measured_for(self.now).is_some() {
            s.key_state = "Let it ring".into();
            s.key_tone = Tone::Accent;
        }
    }
}
