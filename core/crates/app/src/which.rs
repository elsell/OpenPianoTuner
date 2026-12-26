//! Is this the piano that is open? A warning when the strings say otherwise, and moving strikes to where they belong.

use crate::generated::{Choice, PianoState, Row, Screen, Tone};
use crate::store::{Strike, Visit};
use crate::{Core, Effect, wording};
use opentuner_dsp::{LoadedPiano, StringReading, check_loaded_piano, recognise_piano, split_latest_visit};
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
    done: String,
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
        self.which.done.clear();
    }
    pub(crate) fn tick_group(&mut self, id: &str) {
        if !self.which.ticked.remove(id) {
            self.which.ticked.insert(id.to_owned());
        }
        self.which.done.clear();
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
            to = self.store.add_piano(&format!("Piano {}", self.store.pianos.len() + 1), None);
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
        let mut done = format!("{} moved to {to_name}.", wording::count(moved, "strike", "strikes"));
        if self.which.doubt == Some(Doubt::Other) {
            // a session begun on the wrong piano goes on with the right one
            done.push_str(" That piano is open now.");
            self.open_piano(&to);
        } else {
            self.open_piano(&from);
        }
        if stale {
            done.push_str(&format!(" {from_name}'s curve was locked with them in it: unlock it on Sweep and lock it again."));
        }
        self.which = Which { done, ..Which::default() };
    }

    fn days(&self, visits: &[String]) -> String {
        let mut days: Vec<String> = Vec::new();
        for s in self.store.strikes.iter().filter(|s| visits.contains(&s.visit)) {
            let d = self.local().day(s.at);
            if !days.contains(&d) {
                days.push(d);
            }
        }
        if days.len() > 3 { format!("{} to {}", days[0], days[days.len() - 1]) } else { wording::listed(&days) }
    }
    pub(crate) fn view_which(&self, s: &mut PianoState) {
        let name = &self.store.piano().name;
        let fits = self.which.fits.as_ref().and_then(|id| self.store.piano_by_id(id)).map(|p| &p.name);
        s.has_wrong_piano = self.which.doubt.is_some() && self.tab != Screen::Client;
        s.wrong_piano = match &self.which.doubt {
            None => String::new(),
            Some(Doubt::Other) => format!("This may not be {name}. Its saved strings don't match these{}", fits.map_or(".".into(), |f| format!(", but those of {f} do."))),
            Some(Doubt::Mixed(visits)) => format!("Some strikes saved under {name}, from {}, may be another piano's.", self.days(visits)),
        };
        s.move_intro = match (&self.which.doubt, self.which.done.is_empty()) {
            (_, false) => self.which.done.clone(),
            (Some(Doubt::Other), _) => format!("Too many of these strings differ from the ones saved for {name}. Pitch isn't counted, so drift or a pitch raise doesn't cause this. New strings can."),
            (Some(Doubt::Mixed(_)), _) => format!("The strikes just made match some of those saved for {name}, but not the ones ticked here."),
            (None, _) => "Readings and sound move together, and nothing is lost: they can be moved back the same way.".into(),
        };
        let groups = self.move_groups();
        s.move_groups = groups
            .iter()
            .map(|g| {
                let (a, b) = (self.local().day(g.first), self.local().day(g.last));
                let days = if a == b { a } else { format!("{a} to {b}") };
                Row {
                    id: g.id.clone(),
                    title: format!("{days}, {}", wording::count(g.strikes.len(), "strike", "strikes")),
                    detail: if g.lowest == g.highest { wording::name(g.lowest) } else { format!("{} to {}", wording::name(g.lowest), wording::name(g.highest)) },
                    badge: if g.latest { "Latest".into() } else { String::new() },
                    selected: self.which.ticked.contains(&g.id),
                    tone: Tone::Plain,
                    trailing: String::new(),
                }
            })
            .collect();
        s.move_to = self.move_to();
        let here = &self.store.piano().id;
        s.move_to_options = self.store.pianos.iter().filter(|p| p.id != *here).map(|p| Choice { id: p.id.clone(), title: p.name.clone(), detail: String::new() }).collect();
        s.move_to_options.push(Choice { id: NEW_PIANO.into(), title: "A new piano".into(), detail: String::new() });
        s.can_move = groups.iter().any(|g| self.which.ticked.contains(&g.id)) && self.self_check.is_none();
    }
}
