//! Tuning a key: what is shown while it rings, when a strike counts, and following the pin.

use crate::charts::keyboard;
use crate::charts::live::{Needle, Trace};
use crate::curves::{self, IN_TUNE, Table};
use crate::generated::{Icon, Row, Screen, Tone, TuneState};
use crate::session::{Steadiness, Unison, clip, refusal, unison_words};
use crate::store::{Pass, Strike};
use crate::{Core, Effect, wording};
use opentuner_dsp::{FollowEvent, NeedleFrame, Segment, Stage, StrikeReading};
use opentuner_tuning::CurveMethod;
use std::collections::VecDeque;

/// Milliseconds the small keyboard says which key was picked on it.
const NAMED_FOR: f64 = 2500.0;
/// Milliseconds a strike that wasn't sure enough waits for a second one that agrees, and cents they may differ.
const HELD_FOR: f64 = 10_000.0;
const HELD_WITHIN: f64 = 3.0;
/// Two onsets this close (ms) are one strike.
const ONE_STRIKE: f64 = 350.0;
/// How long after a value the pin still counts as followed live, in ms.
const LIVE_FOR: f64 = 500.0;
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
enum Outcome {
    None,
    Settled,
    Again(String),
    Ignored(String),
}
struct Banner {
    words: String,
    button: &'static str,
    tone: Tone,
    does: Does,
}
enum Does {
    Sweep,
    Plan,
    UseCurve,
}
struct Decision {
    title: String,
    detail: String,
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
    pub needle: Needle,
    pub trace: Trace,
    taken: Option<Taken>,
    held: Option<Held>,
    ringing: Vec<Ringing>,
    measuring: Option<Measuring>,
    outcome: Outcome,
    decisions: VecDeque<Decision>,
    /// The other keys the sound being decided on could have been.
    weighed: String,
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
            needle: Needle::default(),
            trace: Trace::default(),
            taken: None,
            held: None,
            ringing: Vec::new(),
            measuring: None,
            outcome: Outcome::None,
            decisions: VecDeque::new(),
            weighed: String::new(),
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
    pub fn held_key(&self) -> Option<u8> {
        self.held.as_ref().map(|h| h.strike.key)
    }
    pub fn is_ringing(&self, onset: i64) -> bool {
        self.ringing.iter().any(|r| r.onset == onset)
    }
    pub fn measure(&mut self, now: f64) {
        self.measuring = Some(Measuring { since: now, unsure: None, decided: false });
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
    pub fn decide(&mut self, title: impl Into<String>, detail: impl Into<String>, at: f64, tone: Tone) {
        let weighed = std::mem::take(&mut self.weighed);
        let detail = [detail.into(), weighed].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(". ");
        self.decisions.push_front(Decision { title: title.into(), detail, at, tone });
        self.decisions.truncate(DECISIONS);
        self.decided += 1;
    }
    /// Seconds since the sound being measured began.
    pub fn measured_for(&self, now: f64) -> Option<f64> {
        self.measuring.as_ref().map(|m| (now - m.since) / 1000.0)
    }
}

/// What a sound had to reach to count, and the other keys it could have been.
fn weighed(j: &opentuner_dsp::Judgement) -> String {
    let others: Vec<String> =
        j.candidates.iter().filter(|c| c.key != j.key && c.probability >= 0.005).take(3).map(|c| format!("{} {:.0}%", wording::name(c.key.number() as u8), 100.0 * c.probability)).collect();
    let bar = format!("Needed {:.0}%", 100.0 * j.bar);
    if others.is_empty() { bar } else { format!("{bar}, also {}", others.join(", ")) }
}

impl Core {
    /// How far past the target to aim on Tune.
    pub(crate) fn aim(&self, n: u8) -> f64 {
        if self.tab == Screen::Tune { self.curves.aim(n) } else { 0.0 }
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
    pub(crate) fn tune_strike(&mut self, strike: opentuner_dsp::Strike) {
        let (segment, analysis) = (&strike.segment, &strike.analysis);
        let (onset, stage) = (segment.info.onset, segment.info.stage);
        let at = self.moment(onset);
        if self.tune.held.as_ref().is_some_and(|h| self.now - h.at > HELD_FOR) {
            self.tune.held = None;
        }
        if self.octave_strike(&strike) {
            self.tune.measuring = None;
            return;
        }
        let judged = analysis.judgement.as_ref().map(|j| (j.key.number() as u8, j.probability));
        self.tune.weighed = analysis.judgement.as_ref().map_or(String::new(), weighed);
        if stage == Stage::Early && !analysis.is_accepted() {
            // not sure yet: the whole ring decides
            let held = analysis.reasons.iter().any(|r| matches!(r, opentuner_dsp::Reason::HeldTone | opentuner_dsp::Reason::PitchSlides));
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
            && analysis.reasons == [opentuner_dsp::Reason::NotSure]
            && self.tune.lock.is_none()
            && sure >= bars.pending
            && let Some(r) = self.read_as(segment, n)
        {
            let why = format!("Probably {}, {:.0}% sure. Strike it again.", wording::name(n), 100.0 * sure);
            self.hold(segment, &r, sure, Some(why));
            return;
        }
        let why = analysis.reasons.first().map_or("not a piano strike", |r| refusal(*r));
        self.tune.decide("Sound ignored", why, at, Tone::Muted);
        self.forget_live();
        // a sound over a ringing note, often the note's own decay, leaves the screen as it was
        let since = |t: f64| (0.0..4000.0).contains(&(at - t));
        let ringing = self.tune.taken.as_ref().is_some_and(|t| since(t.end)) || self.tune.held.as_ref().is_some_and(|h| since(h.at));
        if ringing || self.ear.sounding() > -48.0 {
            return;
        }
        if self.tune.held.is_none() {
            self.tune.shown = self.tune.taken.as_ref().map_or(Shown { key: self.tune.lock, ..Shown::default() }, |t| t.shown.clone());
            self.tune.outcome = Outcome::Ignored(format!("Ignored a sound: {why}."));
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
    fn hold(&mut self, segment: &Segment, r: &StrikeReading, sure: f64, why: Option<String>) {
        let n = r.key.number() as u8;
        let (strike, sound) = self.record(segment, r, sure, Pass::None);
        self.tune.partials = strike.string.clone().map(|s| (n, s));
        let strike = Strike { settled: true, ..strike };
        self.stop_following();
        self.tune.held = Some(Held { onset: segment.info.onset, at: self.now, strike, sound, cents: r.cents });
        self.tune.shown = Shown { key: Some(n), cents: Some(r.cents), sigma: r.sigma, look: Look::Unsure, reading: Some(r.clone()), sure };
        self.tune.key = n;
        if let Some(why) = why {
            self.tune.decide(format!("{}?", wording::name(n)), format!("sure {sure:.2}, waiting for a second strike"), self.now, Tone::Accent);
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
                self.tune.decide(format!("{} again", wording::name(n)), "same strike, kept the first reading", at, Tone::Muted);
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
                let why = format!("The pitch moved {:.1} cents since the last strike. Strike {} again.", (h.cents - r.cents).abs(), wording::name(n));
                return self.hold(segment, r, sure, Some(why));
            }
            if h.strike.key == n {
                confirmed = true;
                self.store.add_strike(h.strike, h.sound);
            }
        }
        let (strike, sound) = self.record(segment, r, sure, Pass::None);
        let id = strike.id.clone();
        self.tune.partials = strike.string.clone().map(|s| (n, s));
        let used = strike.string.as_ref().map_or(0, |s| s.used);
        self.store.add_strike(strike, sound);
        let unison_before = self.tune.unison;
        self.tune.unison = Some(Unison::after(unison_before, r));
        let early = segment.info.stage == Stage::Early;
        if early {
            self.tune.ringing.push(Ringing { onset: segment.info.onset, key: n, id: id.clone(), unison_before });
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
        let title = if confirmed { format!("{} taken, both strikes", wording::name(n)) } else { format!("{} taken", wording::name(n)) };
        self.tune.decide(title, format!("sure {sure:.3}, {}", wording::count(used, "partial", "partials")), at, Tone::Good);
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
        self.store.change_unsettled(&ringing.id, Some(sound), |s| {
            s.clip = Some(info);
            if string.is_some() {
                s.string = string;
            }
            if let Some(r) = reading {
                s.take_unison(r);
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
    fn status(&self) -> (String, String, Tone, f64) {
        let (now, t) = (self.now, &self.tune);
        let measured = t.measured_for(now);
        let apart = t.strings_apart().map(|c| format!("by {c:.0} cents, tune the unison first"));
        if let Some(f) = t.following.filter(|_| self.tab == Screen::Tune) {
            let waiting = t.measuring.as_ref().is_some_and(|m| f.fast_at < m.since && now - m.since < 1200.0);
            let progress = if waiting { (measured.unwrap_or(0.0) / 0.36).min(1.0) } else { 1.0 };
            if let Some(why) = &apart {
                return ("Strings apart".into(), why.clone(), Tone::Near, progress);
            }
            let mut why = if t.is_live(now) { "the number moves with the pin".to_owned() } else { "strike it, or turn the pin while it rings".into() };
            if let Some((c, sigma)) = f.strike.filter(|_| !t.is_live(now)) {
                why = format!("last strike {} {}, read in {:.1} s", wording::cents(c - self.aim(f.key)), wording::give_or_take(sigma), f.latency);
            }
            return (format!("Following {}", wording::name(f.key)), why, Tone::Accent, progress);
        }
        if let (Some(m), Some(s)) = (&t.measuring, measured) {
            let why = match m.unsure {
                Some(n) => format!("could be {}, waiting for the whole ring", wording::name(n)),
                None if s < 1.0 => "let it ring".into(),
                None => "listening to the rest of the ring".into(),
            };
            return ("Measuring".into(), why, Tone::Secondary, if s < 1.0 { s } else { (s / 2.6).min(1.0) });
        }
        match &t.outcome {
            Outcome::Again(why) => return ("Strike again".into(), why.clone(), Tone::Accent, 0.0),
            Outcome::Settled => {
                if let Some(why) = apart {
                    return ("Strings apart".into(), why, Tone::Near, 1.0);
                }
                if let Some(r) = &t.shown.reading {
                    let ring = if t.shown.look == Look::First { "first look".into() } else { format!("full ring {}", wording::seconds(r.unison.seconds)) };
                    let sigma = t.shown.sigma.map_or(String::new(), |s| format!(", {}", wording::give_or_take(s)));
                    return ("Settled".into(), format!("{ring}, sure {:.3}{sigma}", t.shown.sure), Tone::Plain, 1.0);
                }
            }
            Outcome::Ignored(why) => return ("Ignored".into(), why.trim_start_matches("Ignored a sound: ").trim_end_matches('.').into(), Tone::Muted, 0.0),
            Outcome::None => {}
        }
        match (self.ear.is_open(), t.lock) {
            (true, Some(n)) => (format!("Listening for {}", wording::name(n)), "every strike is read as this key".into(), Tone::Secondary, 0.0),
            (true, None) => ("Listening".into(), "strike a key and let it ring".into(), Tone::Secondary, 0.0),
            (false, _) if self.store.settings.test_piano => ("Ready".into(), "tap Listen, or try the test piano".into(), Tone::Secondary, 0.0),
            (false, _) => ("Ready".into(), "tap Listen to start".into(), Tone::Secondary, 0.0),
        }
    }

    /// The part of the screen that moves while a key rings.
    pub(crate) fn view_tune_live(&self, s: &mut TuneState) {
        let t = &self.tune;
        (s.word, s.why, s.tone, s.progress) = self.status();
        s.progress = (s.progress * 60.0).round() / 60.0;
        s.strong = matches!(t.shown.look, Look::First | Look::Whole | Look::Follow);
        let shown = &t.shown;
        (s.letter, s.accidental, s.octave) = shown.key.map_or(("".into(), String::new(), String::new()), wording::name_parts);
        s.note_tone = match shown.look {
            Look::Nothing | Look::Live => Tone::Muted,
            Look::Unsure => Tone::Accent,
            Look::First | Look::Whole | Look::Follow => Tone::Plain,
        };
        let off = shown.key.zip(shown.cents).map(|(n, c)| c - self.aim(n));
        let apart = t.strings_apart();
        s.cents = off.map_or("".into(), wording::cents);
        s.cents_tone = match (off, shown.look) {
            (None, _) | (_, Look::Nothing | Look::Live) => Tone::Muted,
            (_, Look::Unsure) => Tone::Accent,
            (Some(c), _) => t.tone(c),
        };
        s.cents_detail = match (off, shown.sigma) {
            (None, _) => "cents".into(),
            (Some(_), _) if apart.is_some() => "cents, strings apart".into(),
            (Some(_), Some(sigma)) => wording::give_or_take(sigma),
            (Some(_), None) => "cents, still moving".into(),
        };
        s.following = t.following.is_some() && self.tab == Screen::Tune;
        s.trace_detail = self.trace_words();
        s.beats_detail = t.unison.filter(|u| Some(u.key) == shown.key).map_or(String::new(), |u| u.words());
        s.wave_detail = if self.store.settings.wave == "beat" { s.beats_detail.clone() } else { s.trace_detail.clone() };
        if self.ear.is_open() {
            s.sound_detail = format!("{} Hz, {}", wording::thousands(self.ear.rate as i64), self.charts.signal.peak);
            s.rises_detail = self.charts.signal.rise.clone();
        }
    }
    fn trace_words(&self) -> String {
        match self.tune.trace.trend(self.now) {
            Some(rate) if rate.abs() < 0.5 => "steady".into(),
            Some(rate) => format!("{} {:.1} cents a second", if rate > 0.0 { "rising" } else { "falling" }, rate.abs()),
            None => String::new(),
        }
    }

    pub(crate) fn view_tune(&self, s: &mut TuneState) {
        self.view_tune_live(s);
        let t = &self.tune;
        let set = &self.store.settings;
        let shown = &t.shown;
        let unison = t.unison.filter(|u| Some(u.key) == shown.key);
        s.unison = unison.map_or("".into(), |u| u.words());
        s.unison_tone = match unison.map(|u| u.state) {
            Some(Steadiness::Clean) => Tone::Good,
            Some(Steadiness::Beating) => Tone::Near,
            _ => Tone::Muted,
        };
        s.target = shown.key.map_or("".into(), |n| match self.curves.drawn()[usize::from(n) - 1] + self.aim(n) {
            c if c.abs() < 0.05 => "equal".into(),
            c => format!("{} from equal", wording::cents(c)),
        });
        s.ring = shown.reading.as_ref().map_or("".into(), |r| wording::seconds(r.unison.seconds));
        s.wave = set.wave.clone();
        (s.is_beats, s.is_trace) = (set.wave == "beat", set.wave != "beat");
        s.locked = t.lock.is_some();
        s.lock_title = t.lock.map_or("Any key".into(), |n| format!("Only {}", wording::name(n)));
        s.lock_icon = if s.locked { Icon::Lock } else { Icon::Unlock };
        let keys = self.store.by_key(&self.store.visit().id);
        let good = keys.values().filter(|k| k.best().is_some_and(|b| self.curves.strike_tone(b) == Tone::Good)).count();
        s.keys_summary = if t.picked.is_some() {
            format!("Picked {}", wording::name(t.key))
        } else if keys.is_empty() { "No keys yet".into() } else { format!("{} of 88 keys, {good} in tune", keys.len()) };
        s.graph = set.graph.clone();
        s.graph_big = self.graphs.big;
        s.graph_zoomed = self.graphs.zoomed().into();
        let here = keys.get(&t.key);
        s.curve_detail = match here.and_then(|k| k.list.last()) {
            Some(last) => format!("{}, {} {}", wording::count(keys.len(), "key", "keys"), wording::name(t.key), wording::cents(self.curves.off(last))),
            None => wording::count(keys.len(), "key", "keys"),
        };
        s.key_detail = format!("{}, {:.2} Hz", wording::name(t.key), self.curves.engine().target(curves::key(t.key)));
        s.time_detail = self.time_words();
        s.spectrum_detail = crate::charts::signal::spectrum_words(self);
        s.partials_detail = crate::charts::signal::partials_words(self);
        let curve = self.curves.drawn();
        s.stiffness_detail = format!(
            "{}, dashes are the curve, {} to {} cents",
            match self.curves.latest_live().map_or(0, |l| l.strings.len()) {
                0 => "a typical piano".into(),
                n => wording::count(n, "string", "strings"),
            },
            wording::signed(curve[0], 0),
            wording::signed(curve[87], 0)
        );
        s.filtered_detail = match (&shown.reading, shown.key) {
            (Some(r), Some(n)) => format!("{} partial of {}, {:.1} Hz", ordinal(r.partial), wording::name(n), r.partial_frequency),
            _ => format!("around {:.0} Hz", self.ear.wave.frequency()),
        };
        s.decisions_detail = if shown.reading.is_some() { format!("sure {:.3}", shown.sure) } else { String::new() };
        s.history = here.map_or(Vec::new(), |k| {
            let row = |x: &&Strike| Row {
                id: x.id.clone(),
                title: wording::cents_long(self.curves.off(x)),
                detail: format!("{}, {}", self.local().time(x.at), unison_words(x)),
                trailing: ordinal(usize::from(x.partial)),
                tone: curves::tone(self.curves.off(x)),
                badge: match () {
                    () if k.before.is_some_and(|b| b.id == x.id) => "Before".into(),
                    () if k.after.is_some_and(|a| a.id == x.id) => "After".into(),
                    () => String::new(),
                },
                selected: self.client.playing_strike() == Some(x.id.as_str()),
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
                title: d.title.clone(),
                detail: d.detail.clone(),
                trailing: self.local().time_to_second(d.at),
                tone: d.tone,
                ..Row::default()
            })
            .collect();
    }
    /// What needs saying above the note, and what its button does.
    fn banner(&self) -> Option<Banner> {
        let set = self.store.aims();
        if let Some(table) = Table::from_id(&set.curve) {
            let name = match table {
                Table::None => "equal temperament with no stretch",
                Table::Light => "the light stretch table",
                Table::Medium => "the medium stretch table",
            };
            let words = format!("Targets come from {name}, not from this piano's own strings.");
            return Some(Banner { words, button: "Use its curve", tone: Tone::Near, does: Does::UseCurve });
        }
        if set.raise != "off" {
            let Some(plan) = &self.curves.raise else {
                return Some(Banner { words: "The pitch raise needs a before pass of this visit. Sweep the piano first.".into(), button: "Sweep", tone: Tone::Near, does: Does::Sweep });
            };
            let n = self.tune.shown.key.unwrap_or(self.tune.key);
            let i = usize::from(n) - 1;
            let words = format!(
                "Pitch raise: zero on {} is {}{}. It was {}.",
                wording::name(n),
                match plan.over[i] {
                    c if c.abs() < 0.05 => "its target".into(),
                    c => format!("{} of its target", crate::methods::flat_or_sharp(c)),
                },
                if plan.capped[i] { ", the most allowed" } else { "" },
                crate::methods::flat_or_sharp(plan.before[i])
            );
            return Some(Banner { words, button: "Plan", tone: Tone::Accent, does: Does::Plan });
        }
        // a tuning order needs the room
        if self.store.piano().lock.is_some() || self.step_words().is_some() {
            return None;
        }
        let swept = self.store.by_key(&self.store.visit().id).values().filter(|k| k.list.iter().any(|x| x.pass == Pass::Before)).count();
        let words = if swept >= 40 {
            "The tuning curve isn't locked. Lock it on Sweep so targets come from the strings you measured."
        } else {
            "The tuning curve isn't locked. Sweep the piano first so targets come from its own strings."
        };
        Some(Banner { words: words.into(), button: "Sweep", tone: Tone::Accent, does: Does::Sweep })
    }
    fn view_banner(&self, s: &mut TuneState) {
        let step = self.step_words();
        s.has_step = step.is_some();
        s.step = step.unwrap_or_default();
        let banner = self.banner();
        s.has_banner = banner.is_some();
        (s.banner, s.banner_button, s.banner_tone) = banner.map_or_else(Default::default, |b| (b.words, b.button.into(), b.tone));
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

pub fn ordinal(n: usize) -> String {
    match n {
        1 => "1st".into(),
        2 => "2nd".into(),
        3 => "3rd".into(),
        n => format!("{n}th"),
    }
}
