//! Two keys an octave apart struck together: which octave it is, how wide, and which partials beat.

use crate::curves::key;
use crate::ear::Playing;
use crate::generated::{OctaveState, Row, Screen, Tone};
use crate::Core;
use crate::words::{self, Say, n, number, say};
use openpianotuner_dsp::{Stage, cents, synthesize};
use openpianotuner_tuning::octave::{self, OctaveReading, OctaveType, Verdict};
use std::collections::VecDeque;

/// The width is never surer than this many cents on a real piano, whatever the arithmetic says.
const LEAST_SIGMA: f64 = 0.5;
/// Sure enough to say so outright.
const SURE: f64 = 0.9;
/// Highest key an octave can start from on the test piano's list.
pub const HIGHEST: u8 = 76;

pub struct Heard {
    pub reading: OctaveReading,
    pub sigma: f64,
    pub first_look: bool,
    onset: i64,
    at: f64,
    serial: u64,
}

pub struct Octaves {
    pub log: VecDeque<Heard>,
    pub test_key: u8,
    pub test_width: f64,
    serial: u64,
}
impl Default for Octaves {
    fn default() -> Self {
        Octaves { log: VecDeque::new(), test_key: 37, test_width: 1.0, serial: 0 }
    }
}
impl Octaves {
    pub fn latest(&self) -> Option<&Heard> {
        self.log.front()
    }
    pub fn revision(&self) -> u64 {
        self.serial
    }
}

/// What the texts know the types by.
fn id(t: OctaveType) -> &'static str {
    match t {
        OctaveType::TwoOne => "two-one",
        OctaveType::FourTwo => "four-two",
        OctaveType::SixThree => "six-three",
    }
}
/// `4 to 2`, as tuners say it.
pub fn pair_name(t: OctaveType) -> Say {
    say::octave_type(id(t))
}
fn partials(t: OctaveType) -> (usize, usize) {
    match t {
        OctaveType::TwoOne => (2, 1),
        OctaveType::FourTwo => (4, 2),
        OctaveType::SixThree => (6, 3),
    }
}

impl Core {
    /// Takes a strike as an octave if it is one.
    pub(crate) fn octave_strike(&mut self, strike: &openpianotuner_dsp::Strike) -> bool {
        if !matches!(self.tab, Screen::Tune | Screen::Octave) {
            return false;
        }
        let Some(j) = &strike.analysis.judgement else { return false };
        let info = &strike.segment.info;
        let sound = octave::Sound {
            audio: &strike.segment.audio,
            sample_rate: self.ear.rate,
            onset: info.pre_roll,
            end: info.beat_end,
            heard: j.key,
            frequency: strike.analysis.reading.as_ref().map_or(j.target, |r| r.frequency),
        };
        let Some(likely) = octave::likeliest(&sound, Some(&self.curves.curve().inharmonicity)) else { return false };
        let boost = self.octave_boost(&strike.segment, &likely, &sound);
        let Some(reading) = likely.confirmed(boost) else { return false };
        // with a key locked, only one that has it and is beyond doubt: the next strike is most likely that key again
        let locked = self.tune.lock.filter(|_| self.tab == Screen::Tune || self.tune.came_from_octave);
        if locked.is_some_and(|n| reading.confidence < SURE || (n != reading.lower.number() as u8 && n != reading.upper.number() as u8)) {
            return false;
        }
        let near = (1.5 * self.ear.rate) as i64;
        let same = self.octaves.latest().is_some_and(|o| o.reading.lower == reading.lower && (info.onset - o.onset) < near);
        let first_look = info.stage == Stage::Early;
        self.tune.decide(say::octave_heard(n(reading.lower), n(reading.upper)), say::octave_heard_why(), self.moment(info.onset), Tone::Accent);
        if !same || !first_look {
            self.octaves.serial += 1;
            let heard = Heard { sigma: reading.width_sigma.hypot(LEAST_SIGMA), first_look, onset: info.onset, at: self.now, serial: self.octaves.serial, reading };
            if same {
                self.octaves.log[0] = heard;
            } else {
                self.octaves.log.push_front(heard);
                self.octaves.log.truncate(20);
            }
        }
        if let Some(o) = self.octaves.latest() {
            let pair = o.reading.pairs.iter().find(|p| p.pair == OctaveType::FourTwo).or(o.reading.pairs.first());
            let frequency = pair.map(|p| p.lower_frequency);
            if let Some(f) = frequency {
                self.ear.wave.set_frequency(f);
            }
        }
        self.stop_following();
        if self.tab == Screen::Tune {
            self.show_tab(Screen::Octave);
            self.tab_since = 0.0;
            self.tune.came_from_octave = true;
        }
        true
    }
    /// How much the upper key adds to what the lower one sounded like by itself in this visit.
    fn octave_boost(&self, segment: &openpianotuner_dsp::Segment, likely: &OctaveReading, sound: &octave::Sound) -> Option<f64> {
        let lower = likely.lower;
        let keys = self.store.by_key(&self.store.visit().id);
        let alone = keys.get(&(lower.number() as u8))?.best()?.string.as_ref()?;
        let frequency = sound.frequency / if sound.heard == lower { 1.0 } else { 2.0 };
        let known = self.curves.engine().inharmonicity[lower.index()];
        let now = openpianotuner_tuning::read_partials(&segment.audio, self.ear.rate, segment.info.pre_roll, lower, Some(frequency), known)?;
        let now: Vec<_> = now.partials.iter().map(|p| (p.number, p.level)).collect();
        let alone: Vec<_> = alone.partials.iter().map(|p| (p.0, p.2)).collect();
        octave::boost(&now, &alone)
    }
    pub(crate) fn octave_play(&mut self) {
        let lower = self.octaves.test_key.min(HIGHEST);
        let notes = [self.made_note(key(lower), vec![0.0], 0.22), self.made_note(key(lower + 12), vec![self.octaves.test_width], 0.2)];
        let sound = synthesize(&notes, self.ear.rate, 3.2);
        self.play(Playing::Made, sound, self.ear.rate);
    }

    pub(crate) fn view_octave(&self, s: &mut OctaveState) {
        let o = &self.octaves;
        s.test_key = o.test_key.to_string();
        s.test_width = o.test_width;
        s.test_width_shown = self.word(words::cents_long(o.test_width));
        s.log = o
            .log
            .iter()
            .map(|h| Row {
                id: format!("o{}", h.serial),
                title: self.word(say::octave_name(n(h.reading.lower), n(h.reading.upper))),
                detail: self.word(Say::Time(h.at)),
                trailing: self.word(say::cents_short(words::cents(h.reading.width))),
                tone: if h.reading.confidence < SURE { Tone::Muted } else { Tone::Plain },
                ..Row::default()
            })
            .collect();
        (s.has, s.none) = (!o.log.is_empty(), o.log.is_empty());
        s.guide = [
            ("width", say::octave_guide_width(), say::octave_guide_width_about()),
            ("type", say::octave_guide_type(), say::octave_guide_type_about()),
            ("beats", say::octave_guide_beats(), say::octave_guide_beats_about()),
        ]
        .map(|(id, title, detail)| Row { id: id.into(), title: self.word(title), detail: self.word(detail), ..Row::default() })
        .into();
        let Some(h) = o.latest() else { return };
        let r = &h.reading;
        s.name = self.word(say::octave_name(n(r.lower), n(r.upper)));
        s.width = self.word(Say::Number(words::cents(r.width)));
        let wanted = octave::target_width(self.curves.curve(), r.lower);
        s.width_tone = wanted.map_or(Tone::Plain, |w| crate::curves::tone(r.width - w));
        s.width_detail = self.word(say::octave_width(words::give_or_take(h.sigma), if r.width.abs() < 0.05 { "pure" } else if r.width > 0.0 { "wide" } else { "narrow" }));
        (s.stage, s.stage_tone) = match (r.confidence < SURE, h.first_look) {
            (true, _) => (self.word(say::octave_unsure()), Tone::Near),
            (false, true) => (self.word(say::octave_first_look()), Tone::Accent),
            (false, false) => (self.word(say::octave_settled()), Tone::Good),
        };
        let verdict = r.verdict();
        let nearest = verdict.first().map(|v| v.0);
        let kind = match verdict.first() {
            Some((t, Verdict::Still)) => say::octave_pure(id(*t)),
            Some((t, Verdict::Wide { beats })) => say::octave_nearest_wide(id(*t), words::beats_long(*beats)),
            Some((t, Verdict::Narrow { beats })) => say::octave_nearest_narrow(id(*t), words::beats_long(*beats)),
            None => Say::Nothing,
        };
        s.verdict = self.word(match wanted.map(|w| r.width - w) {
            None => kind,
            Some(apart) if apart.abs() < LEAST_SIGMA => say::octave_verdict_right(kind),
            Some(apart) => say::octave_verdict(kind, number(apart.abs(), 1), if apart > 0.0 { "wider" } else { "narrower" }),
        });
        s.pairs = r
            .pairs
            .iter()
            .map(|p| {
                let (a, b) = partials(p.pair);
                let c = cents(p.upper_frequency, p.lower_frequency);
                let is_nearest = Some(p.pair) == nearest;
                Row {
                    id: p.pair.name().into(),
                    title: self.word(pair_name(p.pair)),
                    detail: self.word(say::octave_pair(a, n(r.lower), b, n(r.upper))),
                    trailing: self.word(say::octave_pair_off(words::cents(c), words::beats(p.beats.abs()))),
                    tone: if is_nearest { Tone::Good } else { Tone::Plain },
                    badge: if is_nearest { self.word(say::octave_pair_nearest()) } else { String::new() },
                    selected: is_nearest,
                    heading: false,
                }
            })
            .collect();
    }
}
