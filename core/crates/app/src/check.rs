//! Checking a key against a lower one by the beats of an interval.

use crate::curves::key;
use crate::ear::Playing;
use crate::generated::{CheckState, Choice, Tone};
use crate::{Core, wording};
use opentuner_dsp::{Interval, IntervalCheck, IntervalReading, IntervalVerdict, KEY_COUNT, interval_checks, read_interval, synthesize};
use std::collections::VecDeque;

const KEPT: usize = 60;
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
fn title(i: Interval) -> &'static str {
    match i {
        Interval::MajorThird => "Major third",
        Interval::MajorSixth => "Major sixth",
        Interval::MajorTenth => "Major tenth",
        Interval::MajorSeventeenth => "Major seventeenth",
        Interval::Fourth => "Fourth",
        Interval::Fifth => "Fifth",
    }
}

/// One check made, for the chart.
#[derive(Clone, Copy, Debug)]
pub struct Checked {
    pub key: u8,
    interval: Interval,
    pub expected: f64,
    pub heard: f64,
    pub right: bool,
}

pub struct Checking {
    pub key: u8,
    interval: Option<Interval>,
    pub off_by: f64,
    pub result: Option<Option<IntervalReading>>,
    pub log: VecDeque<Checked>,
    pub revision: u64,
}
impl Default for Checking {
    fn default() -> Self {
        Checking { key: 49, interval: None, off_by: 2.0, result: None, log: VecDeque::new(), revision: 0 }
    }
}

impl Core {
    fn checks(&self) -> Vec<IntervalCheck> {
        let mut measured = [None; KEY_COUNT];
        for (n, k) in self.store.by_key(&self.store.visit().id) {
            measured[usize::from(n) - 1] = k.best().and_then(|s| s.string.as_ref()).map(|s| s.fundamental);
        }
        let mut checks = interval_checks(key(self.check.key), self.curves.engine(), &measured);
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
        let easy = [Interval::MajorTenth, Interval::MajorThird, Interval::MajorSeventeenth, Interval::MajorSixth, Interval::Fourth, Interval::Fifth];
        let best = || easy.into_iter().filter_map(find).find(|c| EASY.contains(&c.expected));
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
    pub(crate) fn check_heard(&mut self, strike: &opentuner_dsp::Strike) {
        let Some(check) = self.current_check().filter(|c| c.expected <= MOST) else { return };
        let heard = read_interval(&strike.segment, self.ear.rate, &check);
        if let Some(h) = &heard {
            self.ear.wave.set_frequency(h.frequency);
            let right = matches!(h.verdict, IntervalVerdict::Right | IntervalVerdict::TooSlowToTime);
            self.check.log.push_back(Checked { key: self.check.key, interval: check.interval, expected: check.expected, heard: h.rate, right });
            if self.check.log.len() > KEPT {
                self.check.log.pop_front();
            }
        }
        self.check.result = Some(heard);
        self.check.revision += 1;
    }
    /// The test piano strikes both keys, the upper one off by the slider.
    pub(crate) fn check_play(&mut self) {
        let Some(c) = self.current_check() else { return };
        let notes = [self.made_note(c.lower, vec![0.0], 0.22), self.made_note(c.upper, vec![self.check.off_by], 0.22)];
        let sound = synthesize(&notes, self.ear.rate, 3.2);
        self.play(Playing::Made, sound, self.ear.rate);
    }

    pub(crate) fn view_check(&self, s: &mut CheckState) {
        let name = wording::name(self.check.key);
        s.key = name.clone();
        s.key_detail = format!("target {}", wording::cents(self.curves.drawn()[usize::from(self.check.key) - 1]));
        let all = self.checks();
        s.intervals = all
            .iter()
            .map(|c| {
                let last = self.check.log.iter().rfind(|l| l.key == self.check.key && l.interval == c.interval);
                let heard = last.map_or(String::new(), |l| format!(", heard {}", if l.heard > 0.0 { format!("{:.1}", l.heard) } else { "none".into() }));
                Choice { id: id(c.interval).into(), title: title(c.interval).into(), detail: format!("{} with {name}, {}{heard}", c.lower, wording::beats_long(c.expected)) }
            })
            .collect();
        s.off_by = self.check.off_by;
        s.off_by_shown = wording::cents_long(self.check.off_by);
        (s.heard, s.sure, s.heard_tone) = ("–".into(), "–".into(), Tone::Muted);
        let Some(c) = self.current_check() else {
            s.interval = String::new();
            s.title = "No interval below this key".into();
            s.expected = "–".into();
            s.verdict = "Pick a higher key: these checks need another key below it.".into();
            s.verdict_tone = Tone::Secondary;
            return;
        };
        s.interval = id(c.interval).into();
        let what = title(c.interval).to_lowercase();
        s.title = format!("{} {} with {name}", title(c.interval), c.lower);
        s.expected = wording::beats(c.expected);
        s.verdict_tone = Tone::Secondary;
        let both = format!("{} and {name}", c.lower);
        if c.expected > MOST {
            s.verdict = "These beats are too fast to time. Pick another interval.".into();
            return;
        }
        let Some(result) = &self.check.result else {
            s.verdict = format!("Strike {both} together and let them ring for 2 seconds.");
            return;
        };
        let Some(h) = result else {
            s.verdict = format!("That was too short to time. Strike {both} again and let them ring.");
            return;
        };
        s.sure = format!("{:.2}", h.share.min(1.0));
        s.heard = if h.rate > 0.0 { wording::beats(h.rate) } else { "none".into() };
        // the same difference as cents of the upper key
        let cents = opentuner_dsp::cents(h.frequency + (h.rate - c.expected).abs(), h.frequency);
        let tone = |t: Tone| (t, t);
        ((s.heard_tone, s.verdict_tone), s.verdict) = match h.verdict {
            IntervalVerdict::Right => (tone(Tone::Good), format!("Right. The {what} beats as this piano's curve asks.")),
            IntervalVerdict::TooSlowToTime => (tone(Tone::Good), format!("Too slow to time, and hardly any beat was expected: the {what} is about right.")),
            IntervalVerdict::NotHeard => (tone(Tone::Near), format!("No clear beat, though {} was expected. Strike both keys again, equally loud.", wording::beats_long(c.expected))),
            IntervalVerdict::Off { faster, .. } => {
                let little = (h.rate - c.expected).abs() < 3.0 * h.tolerance;
                // more beats in an interval that is wide of pure mean that it is wider still
                let wider = faster == c.is_wide;
                let text = format!(
                    "{} {}. The {what} is about {cents:.1} cents {} than this piano's curve.",
                    if little { "A little" } else { "Too" },
                    if faster { "fast" } else { "slow" },
                    if wider { "wider" } else { "narrower" }
                );
                (tone(if little { Tone::Near } else { Tone::Off }), text)
            }
        };
        if h.is_slow {
            s.verdict.push_str(" Fewer than two beats fit in the ring, so this is rough.");
        }
    }
}
