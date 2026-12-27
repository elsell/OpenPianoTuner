//! One strike from sound to record, and the evidence for its unison.

use crate::curves::key;
use crate::store::{ClipInfo, Pass, Strike, StringRecord, pack};
use crate::Core;
use crate::words::{self, Say, number, say};
use openpianotuner_dsp::{Reason, Segment, Stage, StrikeReading};

/// Keys from C6 up get a longer look at their stiffness.
const TOP_KEYS: u8 = 64;

/// The sound of a strike worth keeping: from just before it to the next strike, in half the samples where that loses nothing.
pub fn clip(segment: &Segment, rate: f64) -> (Vec<u8>, ClipInfo) {
    let x = &segment.audio;
    let n = |s: f64| (s * rate).round() as usize;
    let from = segment.info.pre_roll.saturating_sub(n(0.01));
    let end = segment.info.beat_end.map_or(x.len(), |e| e.saturating_sub(n(0.005)).min(x.len()));
    let to = end.clamp((from + n(0.2)).min(x.len()), (from + n(2.6)).min(x.len()));
    let len = to - from;
    let (rise, fall) = (n(0.005).max(1), n(0.06).min(len / 2).max(1));
    let faded = |i: usize| x[from + i] * (i as f32 / rise as f32).min(1.0) * ((len - 1 - i) as f32 / fall as f32).min(1.0);
    let peak = x[from..to].iter().fold(0f32, |p, v| p.max(v.abs()));
    let half = rate > 32_000.0;
    let bytes = if half { pack((0..len / 2).map(|i| (faded(2 * i) + faded(2 * i + 1)) / 2.0)) } else { pack((0..len).map(faded)) };
    let seconds = len as f64 / rate;
    let info = ClipInfo { rate: if half { rate / 2.0 } else { rate }, seconds: (seconds * 100.0).round() / 100.0, peak: f64::from(peak), good: seconds >= 1.2 && peak < 0.98 && peak > 0.002 };
    (bytes, info)
}

/// Why a sound wasn't taken, as a tuner would say it.
pub fn refusal(reason: Reason) -> Say {
    match reason {
        Reason::NoPartialSeries => say::refused_no_partials(),
        Reason::StartedLater => say::refused_started_later(),
        Reason::AlreadyRinging => say::refused_ringing(),
        Reason::NoAttack => say::refused_no_attack(),
        Reason::TooFewPartials => say::refused_few_partials(),
        Reason::TooShort => say::refused_too_short(),
        Reason::DiesTooFast => say::refused_dies_fast(),
        Reason::HeldTone => say::refused_held(),
        Reason::PitchSlides => say::refused_slides(),
        Reason::NotAStrike => say::refused_no_strike(),
        Reason::NotSure => say::refused_not_sure(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Steadiness {
    Unsure,
    Clean,
    Beating,
}

/// What several strikes together say about a unison. One strike can't turn it over: the evidence of the ones before counts half.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unison {
    pub key: u8,
    pub cents: f64,
    pub evidence: f64,
    pub state: Steadiness,
    /// Beats a second, 0 when they are too slow to time.
    pub rate: f64,
    /// Cents between the strings, 0 when they weren't heard one by one.
    pub apart: f64,
}
impl Unison {
    /// Beat depth in dB below which a strike speaks for a clean unison and above which for a beating one.
    const CLEAN: f64 = 2.5;
    const BEATING: f64 = 4.0;
    /// Keys up to this one have a single string on nearly every piano.
    const SINGLE: i32 = 8;
    /// Share of the partials that must hear two pitches.
    const SHARE: f64 = 0.5;
    /// Strikes within this many cents of each other are the same unison, not one that was moved.
    const SAME: f64 = 0.5;

    pub fn after(before: Option<Unison>, r: &StrikeReading) -> Unison {
        let n = r.key.number() as u8;
        let u = &r.unison;
        let before = before.filter(|b| b.key == n && (r.cents - b.cents).abs() <= Unison::SAME);
        // a short ring counts for less, and under 0.7 s for nothing
        let weight = ((u.seconds - 0.7) / 1.3).clamp(0.0, 1.0);
        // two pitches heard side by side say it outright, and the next strike without them takes it back at once
        let apart = Unison::heard_apart(r);
        let before = before.filter(|b| (b.apart > 0.0) == (apart > 0.0));
        let (weight, says) = if apart > 0.0 { (1.0, 2.0) } else { (weight, Unison::by_depth(u.depth)) };
        let evidence = before.map_or(0.0, |b| 0.5 * b.evidence) + weight * says;
        let state = if evidence >= 1.0 {
            Steadiness::Beating
        } else if evidence <= -1.0 {
            Steadiness::Clean
        } else {
            before.map_or(Steadiness::Unsure, |b| b.state)
        };
        let old = before.map_or(0.0, |b| b.rate);
        let rate = match state {
            Steadiness::Beating if u.rate > 0.0 && u.seconds > 0.0 && u.rate >= 2.0 / u.seconds && u.share >= 0.2 => {
                if old > 0.0 && (u.rate / old - 1.0).abs() < 0.25 { (old + u.rate) / 2.0 } else { u.rate }
            }
            Steadiness::Beating => old,
            _ => 0.0,
        };
        Unison { key: n, cents: r.cents, evidence, state, rate, apart }
    }
    /// What the depth of the beating says by itself.
    fn by_depth(depth: f64) -> f64 {
        if depth >= Unison::BEATING {
            (1.0 + (depth - Unison::BEATING) / 3.0).min(2.0)
        } else if depth <= Unison::CLEAN {
            -(1.0 + (Unison::CLEAN - depth)).min(2.0)
        } else {
            0.0
        }
    }
    /// Cents between the strings of a strike that shows them at different pitches, else 0. The lowest keys have one string.
    pub fn heard_apart(r: &StrikeReading) -> f64 {
        let s = &r.strings;
        if r.key.number() <= Unison::SINGLE {
            return 0.0;
        }
        // with each string heard, from the lowest to the highest
        let all = match &s.pitches[..s.count] {
            [low, .., high] => high.cents - low.cents,
            _ => 0.0,
        };
        if s.share >= Unison::SHARE { s.apart.max(all) } else { all }
    }
    pub fn words(&self) -> Say {
        match self.state {
            Steadiness::Unsure => say::unison_listening(),
            Steadiness::Clean => say::unison_clean(),
            Steadiness::Beating if self.apart > 0.0 => say::strings_apart(number(self.apart, 0)),
            Steadiness::Beating if self.rate > 0.0 => say::unison_beating(words::beats(self.rate)),
            Steadiness::Beating => say::unison_beating_slowly(),
        }
    }
}
/// The same for one saved strike.
pub fn unison_words(s: &Strike) -> Say {
    if s.is_clean() {
        say::unison_clean()
    } else if s.apart > 0.0 {
        say::strings_apart(number(s.apart, 0))
    } else if s.beat_rate > 0.0 {
        say::unison_beating(words::beats(s.beat_rate))
    } else {
        say::unison_beating_plain()
    }
}

impl Core {
    /// When a sample of the stream was heard, in milliseconds since 1970.
    pub(crate) fn moment(&self, sample: i64) -> f64 {
        self.now - (self.ear.detector.ring().position() - sample) as f64 / self.ear.rate * 1000.0
    }
    /// Reads the string's partials, and its stiffness from them.
    pub(crate) fn read_string(&self, segment: &Segment, r: &StrikeReading) -> Option<StringRecord> {
        let n = r.key.number() as u8;
        let known = self.curves.engine().inharmonicity[r.key.index()];
        let onset = segment.info.pre_roll;
        let mut reading = openpianotuner_tuning::read_partials(&segment.audio, self.ear.rate, onset, r.key, Some(r.frequency), known)?;
        if n >= TOP_KEYS && segment.info.stage == Stage::Final {
            reading.top = openpianotuner_tuning::read_top(&segment.audio, self.ear.rate, onset, r.key, r.frequency, known);
        }
        Some(StringRecord::new(&reading))
    }
    /// A strike ready to keep, with its sound.
    pub(crate) fn record(&mut self, segment: &Segment, r: &StrikeReading, sure: f64, pass: Pass) -> (Strike, Vec<u8>) {
        let (bytes, info) = clip(segment, self.ear.rate);
        let mut s = Strike {
            id: self.store.new_id(),
            visit: self.visit_for_strikes(),
            key: r.key.number() as u8,
            at: self.moment(segment.info.onset).round(),
            pass,
            sure,
            string: self.read_string(segment, r),
            clip: Some(info),
            settled: segment.info.stage == Stage::Final,
            ..Strike::default()
        };
        s.take(r);
        s.take_unison(r);
        (s, bytes)
    }
    /// Reads a segment as a strike of one given key.
    pub(crate) fn read_as(&mut self, segment: &Segment, n: u8) -> Option<StrikeReading> {
        let settings = self.ear.detector.settings().clone();
        let options = openpianotuner_dsp::StrikeOptions { tuning: &settings.tuning, lock: Some(key(n)), recent: None, model: settings.model, test_piano: settings.test_piano };
        self.ear.detector.analyzer().analyze(segment, self.ear.rate, &options).reading
    }
}
