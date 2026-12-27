//! Tuning a key: what is shown while it rings, when a strike counts, and following the pin.

use crate::charts::keyboard;
use crate::charts::live::{Needle, Trace};
use crate::curves::{self, IN_TUNE, Table};
use crate::generated::{Icon, Row, Screen, Tone, TuneState};
use crate::session::{Steadiness, Unison, clip, refusal, unison_words};
use crate::store::{Pass, Strike};
use crate::strings::KeyStrings;
use crate::words::{self, Number, Say, number, say, signed};
use crate::{Core, Effect};
use openpianotuner_dsp::{FollowEvent, NeedleFrame, Segment, Stage, StrikeReading};
use openpianotuner_tuning::CurveMethod;
use std::collections::{BTreeMap, VecDeque};

/// Milliseconds the small keyboard says which key was picked on it.
const NAMED_FOR: f64 = 2500.0;
/// Milliseconds a strike that wasn't sure enough waits for a second one that agrees, and cents they may differ.
const HELD_FOR: f64 = 10_000.0;
const HELD_WITHIN: f64 = 3.0;
/// Two onsets this close (ms) are one strike.
const ONE_STRIKE: f64 = 350.0;
/// How long after a value the pin still counts as followed live, in ms.
const LIVE_FOR: f64 = 500.0;
/// Cents the number moves while a key rings when its pin is turned.
const TURNED: f64 = 1.0;
const DECISIONS: usize = 12;

/// How far along the value on screen is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Nothing,
    /// The needle moves, but no strike has been judged.
    Live,
    /// Read after one second.
    First,
    /// Read over the whole ring.
    Whole,
    /// Read, but it takes a second strike to be sure.
    Unsure,
    /// Read while following the key.
    Follow,
}

/// The value on screen.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub key: Option<u8>,
    pub cents: Option<f64>,
    pub sigma: Option<f64>,
    pub look: Look,
    pub reading: Option<StrikeReading>,
    pub sure: f64,
}

/// The last strike that counted.
#[derive(Clone, Debug)]
struct Taken {
    key: u8,
    id: String,
    /// When its last onset came.
    end: f64,
    sure: f64,
    shown: Shown,
}
/// A strike waiting for a second one that agrees.
struct Held {
    onset: i64,
    at: f64,
    strike: Strike,
    sound: Vec<u8>,
    cents: f64,
}
/// A strike taken at the first look, still ringing.
pub(crate) struct Ringing {
    onset: i64,
    pub key: u8,
    id: String,
    unison_before: Option<Unison>,
    strings_before: KeyStrings,
    /// Cents the pin was turned since.
    turned: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Following {
    pub key: u8,
    pub live_at: f64,
    fast_at: f64,
    strike: Option<(f64, f64)>,
    latency: f64,
}
struct Measuring {
    since: f64,
    /// The first look wasn't sure; the key it thought of.
    unsure: Option<u8>,
    decided: bool,
}
pub(crate) enum Outcome {
    None,
    /// Two keys were struck together, and still ring.
    Checking(Say),
    /// What their beats said, and how good that is.
    Checked(Say, Say, Tone),
    Settled,
    Again(Say),
    Ignored(Say),
}
struct Banner {
    words: Say,
    button: Say,
    tone: Tone,
    does: Does,
}
enum Does {
    Sweep,
    Plan,
    UseCurve,
}
struct Decision {
    title: Say,
    detail: Say,
    at: f64,
    tone: Tone,
}

pub struct Tune {
    /// The key picked, shown in the lists and charts.
    pub key: u8,
    /// When a finger picked it on the small keyboard, whose keys are too narrow to tell which one that was.
    picked: Option<f64>,
    pub lock: Option<u8>,
    pub shown: Shown,
    pub following: Option<Following>,
    pub unison: Option<Unison>,
    /// The strings of each key, and the visit they were heard on.
    pub strings: BTreeMap<u8, (String, KeyStrings)>,
    /// Which of them sound now is known: no new sound came since.
    strings_sound: bool,
    pub needle: Needle,
    pub trace: Trace,
    taken: Option<Taken>,
    held: Option<Held>,
    ringing: Vec<Ringing>,
    measuring: Option<Measuring>,
    pub(crate) outcome: Outcome,
    decisions: VecDeque<Decision>,
    /// What the sound being decided on had to reach to count, and the other keys it could have been.
    weighed: Option<(Number, Vec<Say>)>,
    decided: u64,
    /// When the number came within tolerance, and whether that was already felt.
    in_tune_since: Option<f64>,
    knocked: bool,
    /// The partials of the last strike, for the signal graph.
    pub partials: Option<(u8, crate::store::StringRecord)>,
    /// The Octave screen opened by itself; the next single note goes back.
    pub came_from_octave: bool,
}
impl Default for Tune {
    fn default() -> Self {
        Tune {
            key: 49,
            picked: None,
            lock: None,
            shown: Shown::default(),
            following: None,
            unison: None,
            strings: BTreeMap::new(),
            strings_sound: false,
            needle: Needle::default(),
            trace: Trace::default(),
            taken: None,
            held: None,
            ringing: Vec::new(),
            measuring: None,
            outcome: Outcome::None,
            decisions: VecDeque::new(),
            weighed: None,
            decided: 0,
            in_tune_since: None,
            knocked: false,
            partials: None,
            came_from_octave: false,
        }
    }
}

impl Tune {
    /// Forgets the value on screen, and starts on this key when there is one.
    pub fn clear(&mut self) {
        self.shown = Shown { key: self.lock, ..Shown::default() };
        self.taken = None;
        self.held = None;
        self.outcome = Outcome::None;
        self.unison = None;
        self.knocked = false;
        self.in_tune_since = None;
        self.trace.clear();
    }
    /// The key that needs the least proof now.
    pub fn expected(&self) -> u8 {
        self.held.as_ref().map(|h| h.strike.key).or(self.taken.as_ref().map(|t| t.key)).unwrap_or(self.key)
    }
    /// The key of the last strike that counted.
    pub fn taken_key(&self) -> Option<u8> {
        self.taken.as_ref().map(|t| t.key)
    }
    pub fn held_key(&self) -> Option<u8> {
        self.held.as_ref().map(|h| h.strike.key)
    }
    pub fn is_ringing(&self, onset: i64) -> bool {
        self.ringing.iter().any(|r| r.onset == onset)
    }
    pub fn measure(&mut self, now: f64) {
        self.measuring = Some(Measuring { since: now, unsure: None, decided: false });
        self.strings_sound = false;
    }
    /// Cents between the strings of the key on the screen, where its last strike showed them so far apart that with the
    /// number on target some are still out of tune. A smaller difference is only told beside "Unison".
    pub fn strings_apart(&self) -> Option<f64> {
        let settled = matches!(self.shown.look, Look::First | Look::Whole | Look::Follow);
        self.unison.filter(|u| settled && u.apart.round() >= 2.0 * IN_TUNE && Some(u.key) == self.shown.key).map(|u| u.apart)
    }
    /// Whether this offset is good, close or off; with the strings apart it can't be good.
    pub fn tone(&self, cents: f64) -> Tone {
        match curves::tone(cents) {
            Tone::Good if self.strings_apart().is_some() => Tone::Near,
            t => t,
        }
    }
    pub fn is_live(&self, now: f64) -> bool {
        self.following.is_some_and(|f| now - f.live_at < LIVE_FOR)
    }
    /// Whether the screen moves by itself, without any new event.
    pub fn is_moving(&self, now: f64) -> bool {
        self.following.is_some_and(|f| now - f.live_at.max(f.fast_at) < 2.0 * LIVE_FOR) || self.measuring.is_some() || self.shown.look == Look::Live
    }
    pub fn decide(&mut self, title: Say, detail: Say, at: f64, tone: Tone) {
        let detail = match self.weighed.take() {
            None => detail,
            Some((bar, others)) if others.is_empty() => say::decision_weighed(detail, bar),
            Some((bar, others)) => say::decision_weighed_others(detail, bar, others),
        };
        self.decisions.push_front(Decision { title, detail, at, tone });
        self.decisions.truncate(DECISIONS);
        self.decided += 1;
    }
    /// Seconds since the sound being measured began.
    pub fn measured_for(&self, now: f64) -> Option<f64> {
        self.measuring.as_ref().map(|m| (now - m.since) / 1000.0)
    }
}

/// What a sound had to reach to count, and the other keys it could have been.
fn weighed(j: &openpianotuner_dsp::Judgement) -> (Number, Vec<Say>) {
    let others = j.candidates.iter().filter(|c| c.key != j.key && c.probability >= 0.005).take(3).map(|c| say::decision_other(words::n(c.key), number(100.0 * c.probability, 0)));
    (number(100.0 * j.bar, 0), others.collect())
}

impl Core {
    /// How far past the target to aim on Tune.
    pub(crate) fn aim(&self, n: u8) -> f64 {
        if self.tab == Screen::Tune { self.curves.aim(n) } else { 0.0 }
    }
    /// The key on screen, once it is in tune.
    pub(crate) fn tuned_key(&self) -> Option<u8> {
        let shown = &self.tune.shown;
        let settled = matches!(shown.look, Look::First | Look::Whole | Look::Follow);
        shown.key.zip(shown.cents).filter(|(n, c)| settled && self.tune.tone(c - self.aim(*n)) == Tone::Good).map(|s| s.0)
    }
    pub(crate) fn stop_following(&mut self) {
        self.ear.detector.release();
        self.tune.following = None;
        if self.tune.shown.look == Look::Follow {
            self.tune.shown.look = Look::Whole;
        }
    }
    pub(crate) fn lock_key(&mut self, n: Option<u8>) {
        self.tune.lock = n;
        if let Some(n) = n {
            self.tune.key = n;
        }
        self.stop_following();
        self.tune.clear();
        self.test_follows_screen();
    }
    pub(crate) fn step_key(&mut self, by: i64) {
        let from = self.tune.lock.or(self.tune.shown.key).unwrap_or(self.tune.key);
        self.lock_key(Some((i64::from(from) + by).clamp(1, 88) as u8));
    }
    pub(crate) fn pick_key(&mut self, n: u8) {
        if self.tune.lock.is_some() {
            self.lock_key(Some(n));
        } else {
            self.tune.key = n;
            self.test_follows_screen();
        }
    }

    /// A finger landed on the small keyboard, 0 to 1 each way.
    pub(crate) fn touch_key(&mut self, x: f64, y: f64) {
        self.tune.picked = Some(self.now);
        self.pick_key(keyboard::key_at(x, y));
    }
    /// It moved on, to this share of the keyboard's width.
    pub(crate) fn slide_key(&mut self, x: f64) {
        self.tune.picked = Some(self.now);
        let n = keyboard::key_beside(x, self.tune.key);
        if n != self.tune.key {
            self.pick_key(n);
        }
    }
    /// The picked key was named for long enough.
    pub(crate) fn forget_touch(&mut self) {
        if self.tune.picked.is_some_and(|at| self.now - at > NAMED_FOR) {
            self.tune.picked = None;
            self.stale = true;
        }
    }

    // ---- what is heard ----

    pub(crate) fn needle_frame(&mut self, f: NeedleFrame) {
        let n = f.key.number() as u8;
        let t = &mut self.tune;
        // before anything was judged the needle may find the key; later it only moves for the key on screen
        if t.shown.key.is_some_and(|k| k != n) || !matches!(t.shown.look, Look::Nothing | Look::Live) {
            return;
        }
        let Some(c) = f.cents else { return };
        t.shown = Shown { key: Some(n), cents: Some(c), look: Look::Live, ..Shown::default() };
        self.trace_live(c, 0.0);
    }
    fn trace_live(&mut self, cents: f64, sigma: f64) {
        let Some(n) = self.tune.shown.key else { return };
        let aim = self.aim(n);
        self.tune.trace.live(n, self.now, cents - aim, sigma);
    }
    /// A finished reading reached the screen.
    fn trace_reading(&mut self) {
        let (Some(n), Some(c)) = (self.tune.shown.key, self.tune.shown.cents) else { return };
        let aim = self.aim(n);
        self.tune.trace.reading(n, self.now, c - aim, self.tune.shown.sigma.unwrap_or(0.0));
        if self.tune.shown.look != Look::Unsure {
            self.log_time(n, c, false);
        }
    }

    pub(crate) fn follow_event(&mut self, e: FollowEvent) {
        let now = self.now;
        let Some(f) = &mut self.tune.following else { return };
        let n = f.key;
        match e {
            FollowEvent::Fast(s) => {
                f.fast_at = now;
                f.strike = Some((s.cents, s.sigma));
                f.latency = s.latency;
                let old = std::mem::take(&mut self.tune.shown);
                let same = old.key == Some(n);
                self.tune.shown = Shown { key: Some(n), cents: Some(s.cents), sigma: Some(s.sigma), look: Look::Follow, reading: old.reading.filter(|_| same), sure: old.sure };
                self.trace_reading();
            }
            FollowEvent::Refined(s) => {
                f.strike = Some((s.cents, s.sigma));
                let quiet = now - f.live_at > 300.0;
                if self.tune.shown.key == Some(n) {
                    self.tune.shown.sigma = Some(s.sigma);
                    if quiet {
                        self.tune.shown.cents = Some(s.cents);
                    }
                }
            }
            FollowEvent::Live(l) => {
                f.live_at = now;
                if self.tune.shown.key == Some(n) {
                    self.tune.shown.cents = Some(l.cents);
                    self.tune.shown.sigma = Some(l.sigma);
                    self.tune.shown.look = Look::Follow;
                    self.trace_live(l.cents, l.sigma);
                    self.log_time(n, l.cents, true);
                    if self.tune.strings_sound {
                        self.string_turned(n, l.cents);
                        let taken = self.tune.taken.as_ref().and_then(|t| t.shown.cents);
                        if let (Some(r), Some(c)) = (self.tune.ringing.iter_mut().rfind(|r| r.key == n), taken) {
                            r.turned = r.turned.max((l.cents - c).abs());
                        }
                    }
                }
            }
            FollowEvent::Back { cents, .. } => {
                if self.tune.shown.key == Some(n) {
                    self.tune.shown.cents = Some(cents);
                }
            }
            FollowEvent::Rough(_) | FollowEvent::Skipped { .. } => {}
        }
    }

    /// A strike that may be a reading of the key on screen.
    pub(crate) fn tune_strike(&mut self, strike: openpianotuner_dsp::Strike) {
        let (segment, analysis) = (&strike.segment, &strike.analysis);
        let (onset, stage) = (segment.info.onset, segment.info.stage);
        let at = self.moment(onset);
        if self.tune.held.as_ref().is_some_and(|h| self.now - h.at > HELD_FOR) {
            self.tune.held = None;
        }
        if self.octave_strike(&strike) || self.check_strike(&strike) {
            self.tune.measuring = None;
            return;
        }
        let judged = analysis.judgement.as_ref().map(|j| (j.key.number() as u8, j.probability));
        self.tune.weighed = analysis.judgement.as_ref().map(weighed);
        if stage == Stage::Early && !analysis.is_accepted() {
            // not sure yet: the whole ring decides
            let held = analysis.reasons.iter().any(|r| matches!(r, openpianotuner_dsp::Reason::HeldTone | openpianotuner_dsp::Reason::PitchSlides));
            if held {
                self.forget_live();
            }
            if let Some(m) = &mut self.tune.measuring {
                m.unsure = judged.filter(|j| j.1 > 0.1 && !held).map(|j| j.0);
            }
            return;
        }
        if let Some(m) = &mut self.tune.measuring {
            m.decided = true;
        }
        let model = self.ear.detector.settings().model;
        let bars = self.ear.detector.analyzer().bars(model);
        if self.tab == Screen::Octave && self.tune.came_from_octave && judged.is_some_and(|j| analysis.is_accepted() || j.1 >= bars.pending) {
            self.tune.came_from_octave = false;
            self.show_tab(Screen::Tune);
            self.tab_since = 0.0;
        }
        let same_onset = self.tune.held.as_ref().is_some_and(|h| h.onset == onset);
        if let Some(r) = &analysis.reading {
            let sure = judged.map_or(0.0, |j| j.1);
            if same_onset {
                return self.hold(segment, r, sure, None); // the whole ring of a strike that is waiting
            }
            self.take(segment, r, sure, at, sure < bars.new_key);
            return;
        }
        if same_onset {
            return;
        }
        if let Some((n, sure)) = judged
            && analysis.reasons == [openpianotuner_dsp::Reason::NotSure]
            && self.tune.lock.is_none()
            && sure >= bars.pending
            && let Some(r) = self.read_as(segment, n)
        {
            let why = say::tune_probably(n, number(100.0 * sure, 0));
            self.hold(segment, &r, sure, Some(why));
            return;
        }
        let why = analysis.reasons.first().map_or_else(say::refused, |r| refusal(*r));
        self.tune.decide(say::decision_ignored(), why.clone(), at, Tone::Muted);
        self.forget_live();
        // a sound over a ringing note, often the note's own decay, leaves the screen as it was
        let since = |t: f64| (0.0..4000.0).contains(&(at - t));
        let ringing = self.tune.taken.as_ref().is_some_and(|t| since(t.end)) || self.tune.held.as_ref().is_some_and(|h| since(h.at));
        if ringing || self.ear.sounding() > -48.0 {
            return;
        }
        if self.tune.held.is_none() {
            self.tune.shown = self.tune.taken.as_ref().map_or(Shown { key: self.tune.lock, ..Shown::default() }, |t| t.shown.clone());
            self.tune.outcome = Outcome::Ignored(why);
        }
    }

    /// Takes back a number that was shown ahead of the check: it was no strike.
    fn forget_live(&mut self) {
        if self.tune.shown.look == Look::Live {
            self.tune.shown = self.tune.taken.as_ref().map_or(Shown { key: self.tune.lock, ..Shown::default() }, |t| t.shown.clone());
            self.stale = true;
        }
    }

    /// Shows a strike that isn't sure enough, and keeps it until a second one agrees.
    fn hold(&mut self, segment: &Segment, r: &StrikeReading, sure: f64, why: Option<Say>) {
        let n = r.key.number() as u8;
        let (strike, sound) = self.record(segment, r, sure, Pass::None);
        self.tune.partials = strike.string.clone().map(|s| (n, s));
        let strike = Strike { settled: true, ..strike };
        self.stop_following();
        self.tune.held = Some(Held { onset: segment.info.onset, at: self.now, strike, sound, cents: r.cents });
        self.tune.shown = Shown { key: Some(n), cents: Some(r.cents), sigma: r.sigma, look: Look::Unsure, reading: Some(r.clone()), sure };
        self.tune.key = n;
        if let Some(why) = why {
            self.tune.decide(say::decision_unsure(n), say::decision_unsure_why(number(sure, 2)), self.now, Tone::Accent);
            self.tune.outcome = Outcome::Again(why);
            self.trace_reading();
        }
        self.test_follows_screen();
    }

    fn take(&mut self, segment: &Segment, r: &StrikeReading, sure: f64, at: f64, needed_help: bool) {
        let n = r.key.number() as u8;
        let mut end = at;
        // one strike can set off two onsets: the one the check was surest of stays
        if let Some(t) = self.tune.taken.as_mut().filter(|t| t.key == n && (-500.0..=ONE_STRIKE).contains(&(at - t.end))) {
            t.end = t.end.max(at);
            end = t.end;
            if sure <= t.sure {
                self.tune.shown = t.shown.clone();
                self.tune.decide(say::decision_again(n), say::decision_again_why(), at, Tone::Muted);
                return;
            }
            let id = t.id.clone();
            self.tune.ringing.retain(|r| r.id != id);
            self.store.delete_strike(&id);
        }
        let mut confirmed = false;
        if let Some(h) = self.tune.held.take() {
            if h.strike.key == n && needed_help && (h.cents - r.cents).abs() > HELD_WITHIN {
                // two unrelated sounds can land on one key; only two that agree count
                let why = say::tune_pitch_moved(number((h.cents - r.cents).abs(), 1), n);
                return self.hold(segment, r, sure, Some(why));
            }
            if h.strike.key == n {
                confirmed = true;
                self.store.add_strike(h.strike, h.sound);
            }
        }
        let (mut strike, sound) = self.record(segment, r, sure, Pass::None);
        let strings_before = self.strings_of(n);
        strike.waiting = self.hear_strings(n, strings_before.clone(), r);
        self.tune.strings_sound = true;
        let id = strike.id.clone();
        self.tune.partials = strike.string.clone().map(|s| (n, s));
        let used = strike.string.as_ref().map_or(0, |s| s.used);
        self.store.add_strike(strike, sound);
        let unison_before = self.tune.unison;
        self.tune.unison = Some(Unison::after(unison_before, r));
        let early = segment.info.stage == Stage::Early;
        if early {
            self.tune.ringing.push(Ringing { onset: segment.info.onset, key: n, id: id.clone(), unison_before, strings_before, turned: 0.0 });
        }
        // a number that already follows the pin isn't pulled back to the strike's
        let since = at + 50.0;
        let followed = self.tune.following.is_some_and(|f| f.key == n && (f.fast_at > since || self.now - f.live_at < 400.0)) && self.tune.shown.key == Some(n);
        if followed {
            self.tune.shown.reading = Some(r.clone());
            self.tune.shown.sure = sure;
        } else {
            self.tune.shown = Shown { key: Some(n), cents: Some(r.cents), sigma: r.sigma, look: if early { Look::First } else { Look::Whole }, reading: Some(r.clone()), sure };
            self.trace_reading();
        }
        if self.tab == Screen::Tune && self.tune.following.is_none_or(|f| f.key != n) {
            self.tune.following = Some(Following { key: n, ..Following::default() });
        }
        self.tune.taken = Some(Taken { key: n, id, end, sure, shown: Shown { look: if early { Look::First } else { Look::Whole }, cents: Some(r.cents), sigma: r.sigma, ..self.tune.shown.clone() } });
        self.tune.key = n;
        self.tune.outcome = Outcome::Settled;
        let title = if confirmed { say::decision_taken_both(n) } else { say::decision_taken(n) };
        self.tune.decide(title, say::decision_taken_why(number(sure, 3), say::partials(used)), at, Tone::Good);
        self.test_follows_screen();
        self.strikes_changed();
    }

    /// The whole ring of a strike that was taken at the first look.
    pub(crate) fn finish_strike(&mut self, segment: &Segment, reading: Option<&StrikeReading>) {
        let Some(i) = self.tune.ringing.iter().position(|r| r.onset == segment.info.onset) else { return };
        let ringing = self.tune.ringing.remove(i);
        let (sound, info) = clip(segment, self.ear.rate);
        let string = reading.and_then(|r| self.read_string(segment, r));
        if let Some(s) = &string {
            self.tune.partials = Some((ringing.key, s.clone()));
        }
        // where a pin was turned, the string is already remembered where that left it
        let strings = reading.filter(|r| r.strings.count > 1 || (ringing.turned < TURNED && !r.strings.turned)).map(|r| self.hear_strings(ringing.key, ringing.strings_before, r));
        self.store.change_unsettled(&ringing.id, Some(sound), |s| {
            s.clip = Some(info);
            if string.is_some() {
                s.string = string;
            }
            if let Some(r) = reading {
                let first = std::mem::take(&mut s.strings);
                s.take_unison(r);
                match strings {
                    Some(waiting) => s.waiting = waiting,
                    None => s.strings = first,
                }
                // the first look stands unless the whole ring clearly disagrees
                if (r.cents - s.cents).abs() > 2.0 * s.sigma.unwrap_or(0.3).hypot(r.sigma.unwrap_or(0.3)) {
                    s.take(r);
                }
            }
        });
        if let Some(r) = reading {
            self.tune.unison = Some(Unison::after(ringing.unison_before, r));
            let followed = self.tune.following.is_some_and(|f| f.key == ringing.key);
            if self.tune.shown.key == Some(ringing.key) && self.tune.shown.reading.is_some() {
                let shown = &mut self.tune.shown;
                let apart = shown.cents.map_or(0.0, |c| (r.cents - c).abs());
                if !followed && apart > 2.0 * shown.sigma.unwrap_or(0.3).hypot(r.sigma.unwrap_or(0.3)) {
                    shown.cents = Some(r.cents);
                    shown.sigma = r.sigma;
                }
                if shown.look == Look::First {
                    shown.look = Look::Whole;
                }
                if let Some(old) = &mut shown.reading {
                    old.unison = r.unison;
                    old.seconds = r.seconds;
                }
                if let Some(t) = &mut self.tune.taken
                    && t.id == ringing.id
                {
                    t.shown = self.tune.shown.clone();
                }
            }
        }
        self.store.settle(&ringing.id);
        self.strikes_changed();
    }

    /// Moves what moves with time: the needle, the measuring ring, the knock when a key comes into tune.
    pub(crate) fn tune_tick(&mut self, dt: f64) {
        let now = self.now;
        if self.tune.measuring.as_ref().is_some_and(|m| now - m.since > if m.decided { 400.0 } else { 3200.0 }) {
            self.tune.measuring = None;
            self.stale = true;
        }
        if self.tune.held.as_ref().is_some_and(|h| now - h.at > HELD_FOR) {
            self.tune.held = None;
            self.tune.outcome = Outcome::None;
            self.tune.shown = self.tune.taken.as_ref().map_or(Shown { key: self.tune.lock, ..Shown::default() }, |t| t.shown.clone());
            self.stale = true;
        }
        let shown = &self.tune.shown;
        let off = shown.key.zip(shown.cents).map(|(n, c)| c - self.aim(n));
        let settled = matches!(shown.look, Look::First | Look::Whole | Look::Follow);
        let apart = self.tune.strings_apart();
        // the band around the needle is as wide as the strings are apart
        self.tune.needle.tick(off, shown.sigma.unwrap_or(0.0).max(apart.unwrap_or(0.0) / 2.0), now, dt);
        match off.filter(|_| settled && apart.is_none()) {
            Some(c) if c.abs() <= IN_TUNE => {
                let since = *self.tune.in_tune_since.get_or_insert(now);
                if !self.tune.knocked && now - since >= 500.0 && self.tab == Screen::Tune {
                    self.tune.knocked = true;
                    self.effects.push(Effect::Knock);
                }
            }
            // out by a little more than it came in, so that it doesn't knock again and again at the edge
            c => {
                self.tune.in_tune_since = None;
                if c.is_none_or(|c| c.abs() > IN_TUNE + 1.0) {
                    self.tune.knocked = false;
                }
            }
        }
    }

    // ---- what is shown ----

    /// Word, reason, tone and progress of the status line.
    fn status(&self) -> (Say, Say, Tone, f64) {
        let (now, t) = (self.now, &self.tune);
        let measured = t.measured_for(now);
        let apart = t.strings_apart().map(|c| say::tune_strings_apart_why(number(c, 0)));
        if let Some(f) = t.following.filter(|_| self.tab == Screen::Tune) {
            let waiting = t.measuring.as_ref().is_some_and(|m| f.fast_at < m.since && now - m.since < 1200.0);
            let progress = if waiting { (measured.unwrap_or(0.0) / 0.36).min(1.0) } else { 1.0 };
            if let Some(why) = &apart {
                return (say::tune_strings_apart(), why.clone(), Tone::Near, progress);
            }
            let live = t.is_live(now);
            let hard = self.hard_words(f.key).filter(|_| self.tuned_key().is_none());
            if let Some(why) = hard {
                return (say::tune_following(f.key), why, Tone::Accent, progress);
            }
            let mut why = if live { say::tune_following_live() } else { say::tune_following_wait() };
            if let Some((c, sigma)) = f.strike.filter(|_| !t.is_live(now)) {
                why = say::tune_following_strike(words::cents(c - self.aim(f.key)), words::give_or_take(sigma), number(f.latency, 1));
            }
            return (say::tune_following(f.key), why, Tone::Accent, progress);
        }
        if let (Some(m), Some(s)) = (&t.measuring, measured) {
            let why = match m.unsure {
                Some(n) => say::tune_measuring_unsure(n),
                None if s < 1.0 => say::tune_measuring_ring(),
                None => say::tune_measuring_rest(),
            };
            return (say::tune_measuring(), why, Tone::Secondary, if s < 1.0 { s } else { (s / 2.6).min(1.0) });
        }
        match &t.outcome {
            Outcome::Again(why) => return (say::tune_again(), why.clone(), Tone::Accent, 0.0),
            Outcome::Settled => {
                if let Some(why) = apart {
                    return (say::tune_strings_apart(), why, Tone::Near, 1.0);
                }
                if let Some(r) = &t.shown.reading {
                    let sure = number(t.shown.sure, 3);
                    let ring = words::seconds(r.unison.seconds);
                    let why = match (t.shown.look == Look::First, t.shown.sigma.map(words::give_or_take)) {
                        (true, Some(give)) => say::tune_settled_first(sure, give),
                        (true, None) => say::tune_settled_first_only(sure),
                        (false, Some(give)) => say::tune_settled_full(ring, sure, give),
                        (false, None) => say::tune_settled_full_only(ring, sure),
                    };
                    return (say::tune_settled(), why, Tone::Plain, 1.0);
                }
            }
            Outcome::Checking(why) => return (say::tune_checking(), why.clone(), Tone::Accent, 1.0),
            Outcome::Checked(word, why, tone) => return (word.clone(), why.clone(), *tone, 1.0),
            Outcome::Ignored(why) => return (say::tune_ignored(), why.clone(), Tone::Muted, 0.0),
            Outcome::None => {}
        }
        match (self.ear.is_open(), t.lock) {
            (true, Some(n)) => (say::tune_listening_for(n), self.hard_words(n).unwrap_or_else(say::tune_listening_for_why), Tone::Secondary, 0.0),
            (true, None) => (say::tune_listening(), say::tune_listening_why(), Tone::Secondary, 0.0),
            (false, _) if self.store.settings.test_piano => (say::tune_ready(), say::tune_ready_why_test(), Tone::Secondary, 0.0),
            (false, _) => (say::tune_ready(), say::tune_ready_why(), Tone::Secondary, 0.0),
        }
    }

    /// The part of the screen that moves while a key rings.
    pub(crate) fn view_tune_live(&self, s: &mut TuneState) {
        let t = &self.tune;
        let (word, why, tone, progress) = self.status();
        (s.word, s.why, s.tone, s.progress) = (self.word(word), self.word(why), tone, progress);
        s.progress = (s.progress * 60.0).round() / 60.0;
        s.strong = matches!(t.shown.look, Look::First | Look::Whole | Look::Follow);
        let shown = &t.shown;
        (s.letter, s.accidental, s.octave) = shown.key.map_or(Default::default(), |n| self.words.key_parts(n));
        s.note_tone = match shown.look {
            Look::Nothing | Look::Live => Tone::Muted,
            Look::Unsure => Tone::Accent,
            Look::First | Look::Whole | Look::Follow => Tone::Plain,
        };
        let off = shown.key.zip(shown.cents).map(|(n, c)| c - self.aim(n));
        let apart = t.strings_apart();
        s.cents = off.map_or(String::new(), |c| self.word(Say::Number(words::cents(c))));
        s.cents_tone = match (off, shown.look) {
            (None, _) | (_, Look::Nothing | Look::Live) => Tone::Muted,
            (_, Look::Unsure) => Tone::Accent,
            (Some(c), _) => t.tone(c),
        };
        s.cents_detail = self.word(match (off, shown.sigma) {
            (None, _) => say::tune_cents(),
            (Some(_), _) if apart.is_some() => say::tune_cents_apart(),
            (Some(_), Some(sigma)) => words::give_or_take(sigma),
            (Some(_), None) => say::tune_cents_moving(),
        });
        s.following = t.following.is_some() && self.tab == Screen::Tune;
        s.trace_detail = self.word(self.trace_words());
        s.beats_detail = t.unison.filter(|u| Some(u.key) == shown.key).map_or(String::new(), |u| self.word(u.words()));
        s.wave_detail = if self.store.settings.wave == "beat" { s.beats_detail.clone() } else { s.trace_detail.clone() };
        if self.ear.is_open() {
            s.sound_detail = self.word(say::graph_sound(self.ear.rate as usize, self.charts.signal.peak.clone()));
            s.rises_detail = self.word(self.charts.signal.rise.clone());
        }
    }
    fn trace_words(&self) -> Say {
        match self.tune.trace.trend(self.now) {
            Some(rate) if rate.abs() < 0.5 => say::trace_steady(),
            Some(rate) if rate > 0.0 => say::trace_rising(number(rate, 1)),
            Some(rate) => say::trace_falling(number(rate.abs(), 1)),
            None => Say::Nothing,
        }
    }

    pub(crate) fn view_tune(&self, s: &mut TuneState) {
        self.view_tune_live(s);
        let t = &self.tune;
        let set = &self.store.settings;
        let shown = &t.shown;
        let unison = t.unison.filter(|u| Some(u.key) == shown.key);
        let open = shown.key.filter(|_| unison.is_some()).and_then(|n| self.strings_of(n).words());
        s.unison = unison.map_or(String::new(), |u| self.word(open.clone().unwrap_or_else(|| u.words())));
        s.unison_tone = match unison.map(|u| u.state) {
            _ if open.is_some() => Tone::Muted,
            Some(Steadiness::Clean) => Tone::Good,
            Some(Steadiness::Beating) => Tone::Near,
            _ => Tone::Muted,
        };
        s.target = shown.key.map_or(String::new(), |n| match self.curves.drawn()[usize::from(n) - 1] + self.aim(n) {
            c if c.abs() < 0.05 => self.word(say::target_equal()),
            c => self.word(say::target_from_equal(words::cents(c))),
        });
        s.ring = shown.reading.as_ref().map_or(String::new(), |r| self.word(words::seconds(r.unison.seconds)));
        s.wave = set.wave.clone();
        (s.is_beats, s.is_trace) = (set.wave == "beat", set.wave != "beat");
        s.locked = t.lock.is_some();
        s.lock_title = self.word(t.lock.map_or_else(say::tune_any_key, say::tune_only_key));
        s.lock_icon = if s.locked { Icon::Lock } else { Icon::Unlock };
        let keys = self.store.by_key(&self.store.visit().id);
        let good = keys.values().filter(|k| k.best().is_some_and(|b| self.curves.strike_tone(b) == Tone::Good)).count();
        s.keys_summary = self.word(if t.picked.is_some() {
            say::tune_picked(t.key)
        } else if keys.is_empty() {
            say::tune_no_keys()
        } else {
            say::tune_keys_summary(keys.len(), good)
        });
        s.graph = set.graph.clone();
        s.graph_big = self.graphs.big;
        s.graph_zoomed = self.graphs.zoomed().into();
        let here = keys.get(&t.key);
        s.curve_detail = self.word(match here.and_then(|k| k.list.last()) {
            Some(last) => say::graph_curve(say::keys(keys.len()), t.key, words::cents(self.curves.off(last))),
            None => say::keys(keys.len()),
        });
        s.key_detail = self.word(say::graph_key(t.key, number(self.curves.engine().target(curves::key(t.key)), 2)));
        s.time_detail = self.word(self.time_words());
        s.spectrum_detail = self.word(crate::charts::signal::spectrum_words(self));
        s.partials_detail = self.word(crate::charts::signal::partials_words(self));
        let curve = self.curves.drawn();
        let strings = match self.curves.latest_live().map_or(0, |l| l.strings.len()) {
            0 => say::graph_stiffness_typical(),
            n => say::strings(n),
        };
        s.stiffness_detail = self.word(say::graph_stiffness(strings, signed(curve[0], 0), signed(curve[87], 0)));
        s.filtered_detail = self.word(match (&shown.reading, shown.key) {
            (Some(r), Some(n)) => say::graph_filtered(r.partial, n, number(r.partial_frequency, 1)),
            _ => say::graph_filtered_around(number(self.ear.wave.frequency(), 0)),
        });
        s.decisions_detail = if shown.reading.is_some() { self.word(say::graph_decisions(number(shown.sure, 3))) } else { String::new() };
        let check = self.suggested_check().filter(|_| self.tab == Screen::Tune);
        s.has_check = check.is_some();
        s.check_title = check.map_or(String::new(), |c| self.word(say::tune_check_with(c.1)));
        s.needs_sweep = self.needs_sweep();
        s.is_open = !s.needs_sweep;
        let measured = self.curves.latest_live().map_or(0, |l| l.strings.len());
        s.sweep_why = self.word(if measured > 0 { say::tune_sweep_why_some(say::keys(measured)) } else { say::tune_sweep_why() });
        s.sweep_button = self.word(if measured > 0 { say::tune_sweep_go_on() } else { say::tune_sweep_start() });
        s.history = here.map_or(Vec::new(), |k| {
            let row = |x: &&Strike| Row {
                id: x.id.clone(),
                title: self.word(words::cents_long(self.curves.off(x))),
                detail: self.word(say::strike_detail(x.at, unison_words(x))),
                trailing: self.word(say::strike_partial(usize::from(x.partial))),
                tone: curves::tone(self.curves.off(x)),
                badge: match () {
                    () if k.before.is_some_and(|b| b.id == x.id) => self.word(say::strike_before()),
                    () if k.after.is_some_and(|a| a.id == x.id) => self.word(say::strike_after()),
                    () => String::new(),
                },
                selected: self.client.playing_strike() == Some(x.id.as_str()),
                heading: false,
            };
            k.list.iter().rev().map(row).collect()
        });
        self.view_banner(s);
        let first = t.decided - t.decisions.len() as u64;
        s.decisions = t
            .decisions
            .iter()
            .enumerate()
            .map(|(i, d)| Row {
                id: format!("d{}", first + (t.decisions.len() - i) as u64),
                title: self.words.say(&d.title),
                detail: self.words.say(&d.detail),
                trailing: self.word(Say::TimeToSecond(d.at)),
                tone: d.tone,
                ..Row::default()
            })
            .collect();
    }
    /// Tuning waits for the sweep: this piano's own strings say where its keys belong. It doesn't stop a visit whose tuning began, nor
    /// someone who goes by a table or chose to go on without.
    pub(crate) fn needs_sweep(&self) -> bool {
        let visit = self.store.visit();
        let began = || self.store.time_log(&visit.id).is_some_and(|l| !l.readings.is_empty());
        self.store.piano().lock.is_none() && !visit.unswept && Table::from_id(&self.store.aims().curve).is_none() && !began()
    }
    pub(crate) fn skip_sweep(&mut self) {
        let visit = self.store.visit().id.clone();
        self.store.change_this_piano(|p| p.visits.iter_mut().filter(|v| v.id == visit).for_each(|v| v.unswept = true));
    }
    /// Goes to the sweep, and listens.
    pub(crate) fn sweep_first(&mut self) {
        self.show_tab(Screen::Sweep);
        if !self.ear.mic_on {
            self.effects.push(Effect::StartMic);
        }
    }
    /// What needs saying above the note, and what its button does.
    fn banner(&self) -> Option<Banner> {
        if self.needs_sweep() {
            return None;
        }
        let set = self.store.aims();
        if let Some(table) = Table::from_id(&set.curve) {
            let name = match table {
                Table::None => "none",
                Table::Light => "light",
                Table::Medium => "medium",
            };
            return Some(Banner { words: say::banner_table(name), button: say::banner_table_button(), tone: Tone::Near, does: Does::UseCurve });
        }
        if set.raise != "off" {
            let Some(plan) = &self.curves.raise else {
                return Some(Banner { words: say::banner_raise_needs_sweep(), button: say::banner_sweep_button(), tone: Tone::Near, does: Does::Sweep });
            };
            let n = self.tune.shown.key.unwrap_or(self.tune.key);
            let i = usize::from(n) - 1;
            let (over, before) = (words::flat_or_sharp(plan.over[i]), words::flat_or_sharp(plan.before[i]));
            let words = match (plan.over[i].abs() < 0.05, plan.capped[i]) {
                (true, false) => say::banner_raise_none(n, before),
                (true, true) => say::banner_raise_none_most(n, before),
                (false, false) => say::banner_raise(n, over, before),
                (false, true) => say::banner_raise_most(n, over, before),
            };
            return Some(Banner { words, button: say::banner_plan_button(), tone: Tone::Accent, does: Does::Plan });
        }
        // a tuning order needs the room
        if self.store.piano().lock.is_some() || self.step_words().is_some() {
            return None;
        }
        let swept = self.store.by_key(&self.store.visit().id).values().filter(|k| k.list.iter().any(|x| x.pass == Pass::Before)).count();
        let words = if swept >= 40 { say::banner_lock() } else { say::banner_sweep() };
        Some(Banner { words, button: say::banner_sweep_button(), tone: Tone::Accent, does: Does::Sweep })
    }
    fn view_banner(&self, s: &mut TuneState) {
        let step = self.step_words().filter(|_| !self.needs_sweep());
        s.has_step = step.is_some();
        s.step = self.word(step.unwrap_or_default());
        let banner = self.banner();
        s.has_banner = banner.is_some();
        (s.banner, s.banner_button, s.banner_tone) = banner.map_or_else(Default::default, |b| (self.word(b.words), self.word(b.button), b.tone));
    }
    pub(crate) fn banner_pressed(&mut self) {
        match self.banner().map(|b| b.does) {
            Some(Does::Sweep) => self.show_tab(Screen::Sweep),
            Some(Does::Plan) => self.effects.push(Effect::Open(Screen::Plan)),
            Some(Does::UseCurve) => self.set_curve(CurveMethod::default().id()),
            None => {}
        }
    }
}
