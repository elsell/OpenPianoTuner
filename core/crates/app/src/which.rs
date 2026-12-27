//! Is this the piano that is open? A warning when the strings say otherwise, and moving strikes to where they belong.

use crate::generated::{Choice, PianoState, Row, Screen, Tone};
use crate::store::{Strike, Visit};
use crate::words::{self, Say, say};
use crate::{Core, Effect};
use openpianotuner_dsp::{LoadedPiano, StringReading, check_loaded_piano, recognise_piano, split_latest_visit};
use std::collections::BTreeSet;

/// Fewest strikes on each side that are worth comparing.
const LEAST: usize = 5;
const NEW_PIANO: &str = "new";

#[derive(Clone, Debug, PartialEq)]
enum Doubt {
    /// The strikes just made aren't this piano's.
    Other,
    /// These saved visits don't belong with the rest.
    Mixed(Vec<String>),
}

#[derive(Default)]
pub struct Which {
    doubt: Option<Doubt>,
    /// The piano in the list whose strings these are.
    fits: Option<String>,
    checked: (u64, String),
    /// The groups ticked and the target picked on the Move screen.
    ticked: BTreeSet<String>,
    to: String,
    done: Say,
}

/// Strikes that can be moved together.
struct Group {
    id: String,
    visit: Visit,
    whole: bool,
    latest: bool,
    strikes: Vec<String>,
    first: f64,
    last: f64,
    lowest: u8,
    highest: u8,
}

fn string(s: &Strike) -> Option<StringReading> {
    let b = s.string.as_ref()?;
    Some(StringReading { key: crate::curves::key(s.key), inharmonicity: b.b, frequency: b.fundamental, partials: b.used, ln_sigma: Some(b.sigma) })
}

impl Core {
    /// Compares the strikes just made with the saved ones. Takes about a millisecond for each visit.
    pub(crate) fn check_which_piano(&mut self) {
        let piano = self.store.piano();
        let checked = (self.store.revision, piano.id.clone());
        if self.which.checked == checked {
            return;
        }
        self.which.checked = checked;
        let (before, now) = split_latest_visit(self.store.strikes_of(piano).collect(), |s| s.at / 1000.0);
        let visit = &self.store.visit().id;
        let mut doubt = None;
        if before.len() >= LEAST && now.len() >= LEAST {
            let these: Vec<StringReading> = now.iter().filter_map(|s| string(s)).collect();
            let those: Vec<(String, StringReading)> = before.iter().filter_map(|s| Some((s.visit.clone(), string(s)?))).collect();
            doubt = match check_loaded_piano(&these, &those).0 {
                LoadedPiano::Fits => None,
                LoadedPiano::Other => (piano.known_in != *visit).then_some(Doubt::Other),
                LoadedPiano::Mixed(visits) => (!visits.iter().all(|v| piano.known_visits.contains(v))).then_some(Doubt::Mixed(visits)),
            };
        }
        self.which.fits = doubt.as_ref().and_then(|d| {
            let homeless: Vec<StringReading> = match d {
                Doubt::Other => now.iter().filter_map(|s| string(s)).collect(),
                Doubt::Mixed(visits) => self.store.strikes.iter().filter(|s| visits.contains(&s.visit)).filter_map(string).collect(),
            };
            let others: Vec<(String, Vec<StringReading>)> =
                self.store.pianos.iter().filter(|p| p.id != piano.id).map(|p| (p.id.clone(), self.store.strikes_of(p).filter_map(string).collect())).collect();
            recognise_piano(&homeless, &others)
        });
        self.stale |= self.which.doubt != doubt;
        self.which.doubt = doubt;
    }
    /// The person says that the strikes belong here.
    pub(crate) fn keep_strikes_here(&mut self) {
        let visit = self.store.visit().id.clone();
        match self.which.doubt.take() {
            Some(Doubt::Other) => self.store.change_this_piano(|p| p.known_in = visit),
            Some(Doubt::Mixed(visits)) => self.store.change_this_piano(|p| p.known_visits.extend(visits)),
            None => {}
        }
        self.effects.push(Effect::Close);
    }

    fn move_groups(&self) -> Vec<Group> {
        let piano = self.store.piano();
        let latest: BTreeSet<String> = split_latest_visit(self.store.strikes_of(piano).collect(), |s| s.at / 1000.0).1.into_iter().map(|s| s.id.clone()).collect();
        let mut out = Vec::new();
        for v in piano.visits.iter().rev() {
            let (new, old): (Vec<&Strike>, Vec<&Strike>) = self.store.in_visit(&v.id).partition(|s| latest.contains(&s.id));
            let whole = new.is_empty() || old.is_empty();
            for (list, latest) in [(new, true), (old, false)] {
                let (Some(first), Some(last)) = (list.first(), list.last()) else { continue };
                out.push(Group {
                    id: format!("{}{}", v.id, if latest { "+" } else { "" }),
                    visit: v.clone(),
                    whole,
                    latest,
                    first: first.at,
                    last: last.at,
                    lowest: list.iter().map(|s| s.key).min().unwrap_or(1),
                    highest: list.iter().map(|s| s.key).max().unwrap_or(88),
                    strikes: list.iter().map(|s| s.id.clone()).collect(),
                });
            }
        }
        out
    }
    /// Opens the Move screen with what the warning is about already ticked.
    pub(crate) fn prepare_move(&mut self) {
        let doubted = |g: &Group| match &self.which.doubt {
            Some(Doubt::Other) => g.latest,
            Some(Doubt::Mixed(visits)) => visits.contains(&g.visit.id),
            None => false,
        };
        let ticked = self.move_groups().iter().filter(|g| doubted(g)).map(|g| g.id.clone()).collect();
        self.which.ticked = ticked;
        self.which.to = self.which.fits.clone().unwrap_or_default();
        self.which.done = Say::Nothing;
    }
    pub(crate) fn tick_group(&mut self, id: &str) {
        if !self.which.ticked.remove(id) {
            self.which.ticked.insert(id.to_owned());
        }
        self.which.done = Say::Nothing;
    }
    pub(crate) fn set_move_to(&mut self, piano: String) {
        self.which.to = piano;
    }
    fn move_to(&self) -> String {
        let here = &self.store.piano().id;
        let known = self.store.pianos.iter().any(|p| p.id == self.which.to && p.id != *here);
        if known || self.which.to == NEW_PIANO { self.which.to.clone() } else { self.store.pianos.iter().find(|p| p.id != *here).map_or(NEW_PIANO.into(), |p| p.id.clone()) }
    }
    pub(crate) fn move_strikes(&mut self) {
        let groups: Vec<Group> = self.move_groups().into_iter().filter(|g| self.which.ticked.contains(&g.id)).collect();
        if groups.is_empty() || self.self_check.is_some() {
            return;
        }
        let from = self.store.piano().id.clone();
        let mut to = self.move_to();
        let made = to == NEW_PIANO;
        if made {
            to = self.store.add_piano(&self.word(say::piano_numbered(self.store.pianos.len() + 1)), None);
        }
        let mut arriving = Vec::new();
        let mut moved = 0;
        for g in &groups {
            moved += g.strikes.len();
            if g.whole {
                arriving.push(g.visit.clone());
            } else {
                // a part of a visit becomes a visit of its own
                let visit = Visit { began: g.first, targets_from: g.first, ..self.store.new_visit(g.visit.check) };
                self.store.refile(&g.strikes, &visit.id);
                arriving.push(visit);
            }
        }
        let gone: Vec<String> = groups.iter().filter(|g| g.whole).map(|g| g.visit.id.clone()).collect();
        let fresh = self.store.new_visit(false);
        self.store.change_piano(&to, |p| {
            // a new piano's own empty visit gives way to the ones that arrive
            if made {
                p.visits.clear();
            }
            p.visits.extend(arriving);
            p.visits.sort_by(|a, b| a.began.total_cmp(&b.began));
        });
        self.store.change_piano(&from, |p| {
            p.visits.retain(|v| !gone.contains(&v.id));
            if !p.visits.iter().any(|v| !v.check) {
                p.visits.push(fresh);
            }
        });
        let source = self.store.piano_by_id(&from).expect("still there");
        let stale = source.lock.as_ref().is_some_and(|l| groups.iter().any(|g| g.first <= l.at));
        let (from_name, to_name) = (source.name.clone(), self.store.piano_by_id(&to).map_or(String::new(), |p| p.name.clone()));
        let mut done = say::moved(say::strikes(moved), &to_name);
        if self.which.doubt == Some(Doubt::Other) {
            // a session begun on the wrong piano goes on with the right one
            done = say::two_sentences(done, say::moved_open());
            self.open_piano(&to);
        } else {
            self.open_piano(&from);
        }
        if stale {
            done = say::two_sentences(done, say::moved_locked(&from_name));
        }
        self.which = Which { done, ..Which::default() };
    }

    fn day(&self, at: f64) -> (i64, usize, i64) {
        let (year, month, day, _) = words::parts(at, self.device.minutes_from_utc);
        (year, month, day)
    }
    fn days(&self, visits: &[String]) -> Vec<Say> {
        let mut days: Vec<f64> = Vec::new();
        for s in self.store.strikes.iter().filter(|s| visits.contains(&s.visit)) {
            if !days.iter().any(|d| self.day(*d) == self.day(s.at)) {
                days.push(s.at);
            }
        }
        if days.len() > 3 { vec![say::day_range(days[0], days[days.len() - 1])] } else { days.into_iter().map(Say::Day).collect() }
    }
    pub(crate) fn view_which(&self, s: &mut PianoState) {
        let name = &self.store.piano().name;
        let fits = self.which.fits.as_ref().and_then(|id| self.store.piano_by_id(id)).map(|p| &p.name);
        s.has_wrong_piano = self.which.doubt.is_some() && self.tab != Screen::Client;
        s.wrong_piano = self.word(match &self.which.doubt {
            None => Say::Nothing,
            Some(Doubt::Other) => fits.map_or_else(|| say::wrong_piano(name), |f| say::wrong_piano_fits(name, f)),
            Some(Doubt::Mixed(visits)) => say::wrong_piano_mixed(name, self.days(visits)),
        });
        s.move_intro = self.word(match (&self.which.doubt, self.which.done.is_nothing()) {
            (_, false) => self.which.done.clone(),
            (Some(Doubt::Other), _) => say::move_why_other(name),
            (Some(Doubt::Mixed(_)), _) => say::move_why_mixed(name),
            (None, _) => say::move_why(),
        });
        let groups = self.move_groups();
        s.move_groups = groups
            .iter()
            .map(|g| {
                let days = if self.day(g.first) == self.day(g.last) { Say::Day(g.first) } else { say::day_range(g.first, g.last) };
                Row {
                    id: g.id.clone(),
                    title: self.word(say::move_group(days, say::strikes(g.strikes.len()))),
                    detail: self.word(words::key_range(g.lowest, g.highest)),
                    badge: if g.latest { self.word(say::move_latest()) } else { String::new() },
                    selected: self.which.ticked.contains(&g.id),
                    tone: Tone::Plain,
                    trailing: String::new(),
                    heading: false,
                }
            })
            .collect();
        s.move_to = self.move_to();
        let here = &self.store.piano().id;
        s.move_to_options = self.store.pianos.iter().filter(|p| p.id != *here).map(|p| Choice { id: p.id.clone(), title: p.name.clone(), detail: String::new() }).collect();
        s.move_to_options.push(Choice { id: NEW_PIANO.into(), title: self.word(say::move_new()), detail: String::new() });
        s.can_move = groups.iter().any(|g| self.which.ticked.contains(&g.id)) && self.self_check.is_none();
    }
}
