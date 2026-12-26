//! Two keys an octave apart struck together: which octave it is, how wide, and which partials beat.

use crate::curves::key;
use crate::ear::Playing;
use crate::generated::{OctaveState, Row, Screen, Tone};
use crate::{Core, wording};
use opentuner_dsp::{Stage, cents, synthesize};
use opentuner_tuning::octave::{self, OctaveReading, OctaveType, Verdict};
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

/// `4 to 2`, as tuners say it.
pub fn pair_name(t: OctaveType) -> &'static str {
    match t {
        OctaveType::TwoOne => "2 to 1",
        OctaveType::FourTwo => "4 to 2",
        OctaveType::SixThree => "6 to 3",
    }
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
    pub(crate) fn octave_strike(&mut self, strike: &opentuner_dsp::Strike) -> bool {
        if !matches!(self.tab, Screen::Tune | Screen::Octave) || self.tune.lock.is_some() {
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
        let Some(reading) = octave::hear(&sound, Some(&self.curves.curve().inharmonicity)) else { return false };
        let near = (1.5 * self.ear.rate) as i64;
        let same = self.octaves.latest().is_some_and(|o| o.reading.lower == reading.lower && (info.onset - o.onset) < near);
        let first_look = info.stage == Stage::Early;
        self.tune.decide(format!("Octave {} with {}", reading.lower, reading.upper), "two keys struck together, not logged as a strike", self.moment(info.onset), Tone::Accent);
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
        s.test_width_shown = wording::cents_long(o.test_width);
        s.log = o
            .log
            .iter()
            .map(|h| Row {
                id: format!("o{}", h.serial),
                title: format!("{} to {}", h.reading.lower, h.reading.upper),
                detail: self.local().time(h.at),
                trailing: format!("{} c", wording::cents(h.reading.width)),
                tone: if h.reading.confidence < SURE { Tone::Muted } else { Tone::Plain },
                ..Row::default()
            })
            .collect();
        (s.has, s.none) = (!o.log.is_empty(), o.log.is_empty());
        if s.guide.is_empty() {
            s.guide = [
                ("width", "Width", "How many cents wide or narrow it is, and whether this piano's curve asks for more or less"),
                ("type", "Matching partials", "Which kind of octave it is nearest to, such as 2 to 1 or 4 to 2"),
                ("beats", "Beats", "How fast the two keys beat against each other, as a number and as a wave"),
            ]
            .map(|(id, title, detail)| Row { id: id.into(), title: title.into(), detail: detail.into(), ..Row::default() })
            .into();
        }
        let Some(h) = o.latest() else { return };
        let r = &h.reading;
        s.name = format!("{} to {}", r.lower, r.upper);
        s.width = wording::cents(r.width);
        let wanted = octave::target_width(self.curves.curve(), r.lower);
        s.width_tone = wanted.map_or(Tone::Plain, |w| crate::curves::tone(r.width - w));
        s.width_detail = format!("{}, {}", wording::give_or_take(h.sigma), if r.width.abs() < 0.05 { "pure 2 to 1" } else if r.width > 0.0 { "wide of pure" } else { "narrow of pure" });
        (s.stage, s.stage_tone) = match (r.confidence < SURE, h.first_look) {
            (true, _) => ("Not sure".into(), Tone::Near),
            (false, true) => ("First look".into(), Tone::Accent),
            (false, false) => ("Settled".into(), Tone::Good),
        };
        let verdict = r.verdict();
        let nearest = verdict.first().map(|v| v.0);
        s.verdict = match verdict.first() {
            Some((t, Verdict::Still)) => format!("A pure {} octave", pair_name(*t)),
            Some((t, Verdict::Wide { beats })) => format!("Nearest to a {} octave, wide by {}", pair_name(*t), wording::beats_long(*beats)),
            Some((t, Verdict::Narrow { beats })) => format!("Nearest to a {} octave, narrow by {}", pair_name(*t), wording::beats_long(*beats)),
            None => String::new(),
        };
        if let Some(w) = wanted {
            let apart = r.width - w;
            let than = if apart.abs() < LEAST_SIGMA { "just as this piano's curve asks".into() } else { format!("{:.1} cents {} than this piano's curve asks", apart.abs(), if apart > 0.0 { "wider" } else { "narrower" }) };
            s.verdict = format!("{}, {than}.", s.verdict);
        }
        s.pairs = r
            .pairs
            .iter()
            .map(|p| {
                let (a, b) = partials(p.pair);
                let c = cents(p.upper_frequency, p.lower_frequency);
                let is_nearest = Some(p.pair) == nearest;
                Row {
                    id: p.pair.name().into(),
                    title: pair_name(p.pair).into(),
                    detail: format!("{} of {} with {} of {}", crate::tune::ordinal(a), r.lower, crate::tune::ordinal(b), r.upper),
                    trailing: format!("{} c, {}", wording::cents(c), wording::beats(p.beats.abs())),
                    tone: if is_nearest { Tone::Good } else { Tone::Plain },
                    badge: if is_nearest { "Nearest".into() } else { String::new() },
                    selected: is_nearest,
                }
            })
            .collect();
    }
}
