//! One strike from sound to record, and the evidence for its unison.

use crate::curves::key;
use crate::store::{ClipInfo, Pass, Strike, StringRecord, pack};
use crate::{Core, wording};
use opentuner_dsp::{Reason, Segment, Stage, StrikeReading};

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
pub fn refusal(reason: Reason) -> &'static str {
    match reason {
        Reason::NoPartialSeries => "it doesn't sound like a string",
        Reason::StartedLater => "the note began after this sound",
        Reason::AlreadyRinging => "the note was already ringing",
        Reason::NoAttack => "it began too softly for a strike",
        Reason::TooFewPartials => "too little of a piano in it",
        Reason::TooShort => "it was cut short",
        Reason::DiesTooFast => "it died away too fast for a piano",
        Reason::HeldTone => "it holds instead of fading",
        Reason::PitchSlides => "its pitch slides, like a voice",
        Reason::NotAStrike => "it doesn't sound like a piano strike",
        Reason::NotSure => "not sure that was a piano strike",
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
        if r.key.number() > Unison::SINGLE && s.share >= Unison::SHARE { s.apart } else { 0.0 }
    }
    pub fn words(&self) -> String {
        match self.state {
            Steadiness::Unsure => "listening".into(),
            Steadiness::Clean => "clean".into(),
            Steadiness::Beating if self.apart > 0.0 => wording::strings_apart(self.apart),
            Steadiness::Beating if self.rate > 0.0 => format!("beating {}", wording::beats(self.rate)),
            Steadiness::Beating => "beating slowly".into(),
        }
    }
}
/// The same for one saved strike.
pub fn unison_words(s: &Strike) -> String {
    if s.is_clean() {
        "clean".into()
    } else if s.apart > 0.0 {
        wording::strings_apart(s.apart)
    } else if s.beat_rate > 0.0 {
        format!("beating {}", wording::beats(s.beat_rate))
    } else {
        "beating".into()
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
        let mut reading = opentuner_tuning::read_partials(&segment.audio, self.ear.rate, onset, r.key, Some(r.frequency), known)?;
        if n >= TOP_KEYS && segment.info.stage == Stage::Final {
            reading.top = opentuner_tuning::read_top(&segment.audio, self.ear.rate, onset, r.key, r.frequency, known);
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
        let options = opentuner_dsp::StrikeOptions { tuning: &settings.tuning, lock: Some(key(n)), recent: None, model: settings.model, test_piano: settings.test_piano };
        self.ear.detector.analyzer().analyze(segment, self.ear.rate, &options).reading
    }
}
