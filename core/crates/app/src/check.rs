//! Checking a key against a lower one by the beats of an interval.

use crate::curves::key;
use crate::ear::Playing;
use crate::generated::{CheckState, Choice, Row, Screen, Tone};
use crate::Core;
use crate::words::{self, Say, cents, n, number, say};
use crate::session::clip;
use crate::store::{Check, KeyStrikes, Strike};
use crate::tune::Outcome;
use openpianotuner_dsp::{Interval, IntervalCheck, IntervalReading, IntervalVerdict, KEY_COUNT, Stage, both_sounded, interval_checks, read_interval, synthesize};
use std::collections::BTreeMap;

/// Beats a second that can be timed well, and the most that can be timed at all.
const EASY: std::ops::RangeInclusive<f64> = 1.0..=14.0;
const MOST: f64 = 18.0;

fn id(i: Interval) -> &'static str {
    match i {
        Interval::MajorThird => "third",
        Interval::MajorSixth => "sixth",
        Interval::MajorTenth => "tenth",
        Interval::MajorSeventeenth => "seventeenth",
        Interval::Fourth => "fourth",
        Interval::Fifth => "fifth",
    }
}

pub struct Checking {
    pub key: u8,
    interval: Option<Interval>,
    pub off_by: f64,
    pub result: Option<Option<IntervalReading>>,
    /// The strike on Tune that turned out to be two keys: when it began, and which check it is.
    pub(crate) heard_at: Option<(i64, IntervalCheck)>,
    pub revision: u64,
}
impl Default for Checking {
    fn default() -> Self {
        Checking { key: 49, interval: None, off_by: 2.0, result: None, heard_at: None, revision: 0 }
    }
}

/// In the order a tuner would try them: the first beat fast enough to time and slow enough to hear.
const BEST_FIRST: [Interval; 6] = [Interval::MajorTenth, Interval::MajorThird, Interval::MajorSeventeenth, Interval::MajorSixth, Interval::Fourth, Interval::Fifth];
/// Two keys struck together on Tune are told from one only where enough of each can be heard by itself: not in the low bass, and
/// not two octaves and more apart.
fn is_heard_on_tune(c: &IntervalCheck) -> bool {
    c.interval != Interval::MajorSeventeenth && c.lower.number() >= 17
}

/// The interval a saved check names, as the texts know it.
fn interval_id(name: &str) -> &'static str {
    Interval::ALL.into_iter().map(id).find(|i| *i == name).unwrap_or("fifth")
}
/// What a check's beats said, as it is saved.
fn verdict(h: &IntervalReading) -> &'static str {
    match h.verdict {
        IntervalVerdict::Right | IntervalVerdict::TooSlowToTime => "right",
        IntervalVerdict::NotHeard => "none",
        IntervalVerdict::Off { faster: true, .. } => "fast",
        IntervalVerdict::Off { .. } => "slow",
    }
}
/// The tone it is told in: a little off is close.
fn tone_of(h: &IntervalReading, expected: f64) -> Tone {
    match h.verdict {
        IntervalVerdict::Right | IntervalVerdict::TooSlowToTime => Tone::Good,
        IntervalVerdict::Off { .. } if (h.rate - expected).abs() >= 3.0 * h.tolerance => Tone::Off,
        IntervalVerdict::Off { .. } | IntervalVerdict::NotHeard => Tone::Near,
    }
}
impl Check {
    pub fn is_right(&self) -> bool {
        self.verdict == "right"
    }
}

/// The fundamental in Hz of every key struck.
fn measured(keys: &BTreeMap<u8, KeyStrikes>) -> [Option<f64>; KEY_COUNT] {
    let mut measured = [None; KEY_COUNT];
    for (n, k) in keys {
        measured[usize::from(*n) - 1] = k.best().and_then(|s| s.string.as_ref()).map(|s| s.fundamental);
    }
    measured
}
/// The other key of a check.
fn partner(c: &IntervalCheck, n: u8) -> u8 {
    let (lower, upper) = (c.lower.number() as u8, c.upper.number() as u8);
    if n == lower { upper } else { lower }
}

impl Core {
    fn checks(&self) -> Vec<IntervalCheck> {
        self.checks_of(self.check.key, &measured(&self.store.by_key(&self.store.visit().id)))
    }
    /// The checks that have this key on top.
    fn checks_of(&self, upper: u8, measured: &[Option<f64>; KEY_COUNT]) -> Vec<IntervalCheck> {
        let mut checks = interval_checks(key(upper), self.curves.engine(), measured);
        for c in &mut checks {
            // the engine counts from fundamentals; stiff strings beat where their own partials are
            let (lower, upper) = c.interval.partials();
            c.frequency = self.curves.partial(c.upper, upper);
            let beats = c.frequency - self.curves.partial(c.lower, lower);
            (c.expected, c.is_wide) = (beats.abs(), beats > 0.0);
        }
        checks
    }
    /// The interval being checked: the one picked, or the first that beats at a rate easy to time.
    pub(crate) fn current_check(&self) -> Option<IntervalCheck> {
        let all = self.checks();
        let find = |i: Interval| all.iter().find(|c| c.interval == i).copied();
        let best = || BEST_FIRST.into_iter().filter_map(find).find(|c| EASY.contains(&c.expected));
        self.check.interval.and_then(find).or_else(best).or(all.last().copied())
    }
    pub(crate) fn check_key(&mut self, n: u8) {
        self.check.key = n;
        self.check.result = None;
        self.check.revision += 1;
    }
    pub(crate) fn check_interval(&mut self, name: &str) {
        if let Some(i) = Interval::ALL.into_iter().find(|i| id(*i) == name) {
            self.check.interval = Some(i);
            self.check.result = None;
            self.check.revision += 1;
        }
    }
    pub(crate) fn check_heard(&mut self, strike: &openpianotuner_dsp::Strike) {
        let Some(check) = self.current_check().filter(|c| c.expected <= MOST) else { return };
        let heard = read_interval(&strike.segment, self.ear.rate, &check);
        if let Some(h) = &heard {
            self.ear.wave.set_frequency(h.frequency);
            self.save_check(&strike.segment, &check, h);
        }
        self.check.result = Some(heard);
        self.check.revision += 1;
    }
    fn save_check(&mut self, segment: &openpianotuner_dsp::Segment, check: &IntervalCheck, h: &IntervalReading) {
        let (sound, info) = clip(segment, self.ear.rate);
        let round = |v: f64| (v * 100.0).round() / 100.0;
        let saved = Check {
            id: self.store.new_id(),
            visit: self.store.visit().id.clone(),
            lower: check.lower.number() as u8,
            upper: check.upper.number() as u8,
            interval: id(check.interval).into(),
            expected: round(check.expected),
            heard: round(h.rate),
            verdict: verdict(h).into(),
            at: self.moment(segment.info.onset).round(),
            clip: Some(info),
            changed: 0.0,
        };
        self.store.add_check(saved, sound);
    }

    // ---- on Tune ----

    /// Every check of this key with one that was struck in this visit, above it or below, best first.
    fn checks_with(&self, n: u8, keys: &BTreeMap<u8, KeyStrikes>) -> Vec<IntervalCheck> {
        let measured = measured(keys);
        let above = BEST_FIRST.iter().map(|i| n + i.semitones() as u8).filter(|upper| *upper <= 88);
        let above = above.flat_map(|upper| self.checks_of(upper, &measured)).filter(|c| c.lower == key(n));
        let mut found: Vec<IntervalCheck> = self.checks_of(n, &measured).into_iter().chain(above).filter(|c| c.expected <= MOST && keys.contains_key(&partner(c, n))).collect();
        found.sort_by_key(|c| (!EASY.contains(&c.expected), BEST_FIRST.iter().position(|i| *i == c.interval)));
        found
    }
    /// A check of the key just tuned with one that is in tune as well, and hasn't been checked with it.
    pub(crate) fn suggested_check(&self) -> Option<(IntervalCheck, u8)> {
        let n = self.tuned_key().filter(|_| self.curves.raise.is_none())?;
        let visit = &self.store.visit().id;
        let keys = self.store.by_key(visit);
        let is_good = |s: &Strike| crate::curves::tone(self.curves.off(s)) == Tone::Good;
        let is_tuned = |k: u8| keys.get(&k).and_then(|k| k.list.last()).is_some_and(|s| is_good(s));
        // tuned again since, it is worth another check
        let moved_since = |k: u8, at: f64| keys.get(&k).is_some_and(|k| k.list.iter().any(|s| s.at > at && !is_good(s)));
        let is_checked = |c: &IntervalCheck| {
            let (lower, upper) = (c.lower.number() as u8, c.upper.number() as u8);
            self.store.checks_in(visit).any(|s| (s.lower, s.upper) == (lower, upper) && s.is_right() && !moved_since(lower, s.at) && !moved_since(upper, s.at))
        };
        let is_wanted = |c: &IntervalCheck| is_heard_on_tune(c) && EASY.contains(&c.expected) && is_tuned(partner(c, n)) && !is_checked(c);
        self.checks_with(n, &keys).into_iter().find(is_wanted).map(|c| (c, partner(&c, n)))
    }
    /// Opens the suggested check.
    pub(crate) fn tune_check(&mut self) {
        let Some((c, _)) = self.suggested_check() else { return };
        self.show_tab(Screen::Check);
        self.check_key(c.upper.number() as u8);
        self.check.interval = Some(c.interval);
    }
    /// Takes a strike on Tune as two keys if it is: the key on screen with one that beats against it.
    pub(crate) fn check_strike(&mut self, strike: &openpianotuner_dsp::Strike) -> bool {
        let info = &strike.segment.info;
        if self.tab != Screen::Tune {
            return false;
        }
        let known = self.check.heard_at.filter(|h| h.0 == info.onset).map(|h| h.1);
        let Some(check) = known.or_else(|| self.hear_two_keys(&strike.segment)) else { return false };
        self.check.heard_at = Some((info.onset, check));
        self.stop_following();
        let n = self.tune.shown.key.unwrap_or(self.tune.key);
        if info.stage == Stage::Early {
            self.tune.outcome = Outcome::Checking(say::tune_checking_why(crate::words::n(check.lower), crate::words::n(check.upper)));
            return true;
        }
        let other = partner(&check, n);
        let heard = read_interval(&strike.segment, self.ear.rate, &check);
        self.tune.outcome = match &heard {
            None => Outcome::Checked(say::tune_checked(other, "short"), say::tune_checked_again(), Tone::Near),
            Some(h) => {
                self.ear.wave.set_frequency(h.frequency);
                self.save_check(&strike.segment, &check, h);
                let why = match h.verdict {
                    IntervalVerdict::NotHeard => say::tune_checked_again(),
                    IntervalVerdict::TooSlowToTime => say::tune_checked_slow(id(check.interval)),
                    _ => say::tune_checked_why(id(check.interval), words::beats_long(h.rate), words::beats_long(check.expected)),
                };
                Outcome::Checked(say::tune_checked(other, verdict(h)), why, tone_of(h, check.expected))
            }
        };
        let title = say::check_title(id(check.interval), crate::words::n(check.lower), crate::words::n(check.upper));
        self.tune.decide(title, say::octave_heard_why(), self.moment(info.onset), Tone::Accent);
        self.check.revision += 1;
        true
    }
    fn hear_two_keys(&self, segment: &openpianotuner_dsp::Segment) -> Option<IntervalCheck> {
        let n = self.tune.taken_key()?;
        let heard = |c: &IntervalCheck| {
            let both = both_sounded(segment, self.ear.rate, |p| self.curves.partial(c.lower, p), |p| self.curves.partial(c.upper, p));
            both.is_struck().then(|| both.weight())
        };
        let keys = self.store.by_key(&self.store.visit().id);
        let found = self.checks_with(n, &keys).into_iter().filter(is_heard_on_tune).filter_map(|c| Some((heard(&c)?, c)));
        found.max_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1)
    }

    /// The test piano strikes both keys, the upper one off by the slider.
    pub(crate) fn check_play(&mut self) {
        let Some(c) = self.current_check() else { return };
        let notes = [self.made_note(c.lower, vec![0.0], 0.22), self.made_note(c.upper, vec![self.check.off_by], 0.22)];
        let sound = synthesize(&notes, self.ear.rate, 3.2);
        self.play(Playing::Made, sound, self.ear.rate);
    }

    pub(crate) fn view_check(&self, s: &mut CheckState) {
        let upper = self.check.key;
        s.key = self.words.key(upper);
        s.key_detail = self.word(say::check_target(cents(self.curves.drawn()[usize::from(upper) - 1])));
        let visit = self.store.visit().id.clone();
        s.saved = self
            .store
            .checks_in(&visit)
            .rev()
            .map(|c| Row {
                id: c.id.clone(),
                title: self.word(say::check_pair(c.lower, c.upper)),
                detail: self.word(say::check_saved_detail(interval_id(&c.interval), c.at, words::beats_long(c.heard), words::beats_long(c.expected))),
                trailing: self.word(say::check_verdict(match c.verdict.as_str() {
                    "right" => "right",
                    "fast" => "fast",
                    "slow" => "slow",
                    _ => "none",
                })),
                tone: if c.is_right() { Tone::Good } else { Tone::Near },
                badge: String::new(),
                selected: self.client.playing_strike() == Some(c.id.as_str()),
                heading: false,
            })
            .collect();
        let all = self.checks();
        s.intervals = all
            .iter()
            .map(|c| {
                let last = self.store.checks_in(&visit).rfind(|l| l.upper == upper && l.interval == id(c.interval));
                let (lower, beats) = (n(c.lower), words::beats_long(c.expected));
                let detail = match last.map(|l| l.heard) {
                    None => say::check_interval(lower, upper, beats),
                    Some(heard) if heard > 0.0 => say::check_interval_heard(lower, upper, beats, number(heard, 1)),
                    Some(_) => say::check_interval_heard_none(lower, upper, beats),
                };
                Choice { id: id(c.interval).into(), title: self.word(say::interval(id(c.interval))), detail: self.word(detail) }
            })
            .collect();
        s.off_by = self.check.off_by;
        s.off_by_shown = self.word(words::cents_long(self.check.off_by));
        (s.heard, s.sure, s.heard_tone) = ("".into(), "".into(), Tone::Muted);
        let Some(c) = self.current_check() else {
            s.interval = String::new();
            s.title = self.word(say::check_none());
            s.expected = "".into();
            s.verdict = self.word(say::check_none_why());
            s.verdict_tone = Tone::Secondary;
            return;
        };
        s.interval = id(c.interval).into();
        let (what, lower) = (id(c.interval), n(c.lower));
        s.title = self.word(say::check_title(what, lower, upper));
        s.expected = self.word(words::beats(c.expected));
        s.verdict_tone = Tone::Secondary;
        if c.expected > MOST {
            s.verdict = self.word(say::check_too_fast());
            return;
        }
        let Some(result) = &self.check.result else {
            s.verdict = self.word(say::check_strike(lower, upper));
            return;
        };
        let Some(h) = result else {
            s.verdict = self.word(say::check_too_short(lower, upper));
            return;
        };
        s.sure = self.word(Say::Number(number(h.share.min(1.0), 2)));
        s.heard = self.word(if h.rate > 0.0 { words::beats(h.rate) } else { say::check_heard_none() });
        // the same difference as cents of the upper key
        let cents = openpianotuner_dsp::cents(h.frequency + (h.rate - c.expected).abs(), h.frequency);
        let tone = |t: Tone| (t, t);
        let verdict;
        ((s.heard_tone, s.verdict_tone), verdict) = match h.verdict {
            IntervalVerdict::Right => (tone(Tone::Good), say::check_right(what)),
            IntervalVerdict::TooSlowToTime => (tone(Tone::Good), say::check_too_slow(what)),
            IntervalVerdict::NotHeard => (tone(Tone::Near), say::check_no_beat(words::beats_long(c.expected))),
            IntervalVerdict::Off { faster, .. } => {
                let little = (h.rate - c.expected).abs() < 3.0 * h.tolerance;
                // more beats in an interval that is wide of pure mean that it is wider still
                let wider = faster == c.is_wide;
                let text = say::check_off(if little { "little" } else { "much" }, if faster { "fast" } else { "slow" }, what, number(cents, 1), if wider { "wider" } else { "narrower" });
                (tone(if little { Tone::Near } else { Tone::Off }), text)
            }
        };
        s.verdict = self.word(if h.is_slow { say::two_sentences(verdict, say::check_rough()) } else { verdict });
    }
}
