//! Looking a piano over: what the strikes of a visit say by themselves, and each part of the piano as it was found.

use super::activity::About;
use super::books::{Found, Inspection};
use crate::curves::{CLOSE, IN_TUNE};
use crate::generated::{InspectionState, Choice, PartState, Row, Screen, Tone};
use crate::store::{Kind, Pass, Piano, Strike, Visit};
use crate::timing::Times;
use crate::words::{Say, number, say, way};
use crate::{Core, Effect};

/// The parts that are looked at, in the order of the list: from what is seen first to what takes a torch.
pub const PARTS: [&str; 13] = ["case", "keys", "action", "hammers", "dampers", "strings", "pins", "bridges", "soundboard", "plate", "pedals", "legs", "room"];
const HOW: [&str; 3] = ["fine", "needs", "done"];
/// Fewest keys that say something about the whole piano.
const LEAST: usize = 12;
/// A key that is this many cents from where it was left didn't hold.
const SLIPPED: f64 = 3.0;
/// Most keys named in one line.
const NAMED: usize = 6;

/// One thing the strikes say, and the part to look at because of it.
struct Finding {
    id: &'static str,
    title: Say,
    detail: Say,
    fine: bool,
    part: &'static str,
}

impl Core {
    pub(crate) fn inspection_open(&mut self, part: &str) {
        self.desk.part = part.to_owned();
        self.desk.photo_trouble = None;
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Part));
    }
    /// A tap on the picture of the piano.
    pub(crate) fn inspection_pick(&mut self, x: f64, y: f64) {
        let kind = self.visit_on_desk().0.kind;
        if let Some(part) = self.charts.part_at(kind, x, y) {
            self.inspection_open(part);
        }
    }
    fn change_inspection(&mut self, change: impl FnOnce(&mut Inspection)) {
        let (piano, visit) = self.visit_on_desk();
        let (piano, visit) = (piano.id.clone(), visit.id.clone());
        if self.store.change(&visit, change) {
            self.log("inspected", About { piano: &piano, visit: &visit, ..About::default() });
        }
    }
    fn change_part(&mut self, change: impl FnOnce(&mut Found)) {
        let part = self.desk.part.clone();
        self.change_inspection(|i| {
            change(i.parts.entry(part.clone()).or_default());
            i.parts.retain(|_, f| *f != Found::default());
        });
    }
    pub(crate) fn part_how(&mut self, how: String) {
        self.change_part(|f| f.how = how);
    }
    pub(crate) fn part_note(&mut self, note: String) {
        self.change_part(|f| f.note = note);
    }
    /// Every part nothing was said about is fine, but for those that something speaks against.
    pub(crate) fn inspection_rest_is_fine(&mut self) {
        let open: Vec<&str> = self.parts_on_desk().into_iter().filter(|p| p.1.how.is_empty() && p.2.is_none()).map(|p| p.0).collect();
        self.change_inspection(|i| {
            for part in open {
                "fine".clone_into(&mut i.parts.entry(part.to_owned()).or_default().how);
            }
        });
    }

    /// Every part as it was found at the visit looked at, and what speaks against it while nobody has said how it is: something
    /// measured, or the visit before.
    fn parts_on_desk(&self) -> Vec<(&'static str, Found, Option<Say>)> {
        let (piano, visit) = self.visit_on_desk();
        let of = |v: &str| self.store.books.inspections.get(v);
        let now = of(&visit.id);
        let measured = self.measured(piano, visit);
        let before: Vec<&Visit> = piano.visits.iter().rev().filter(|v| v.began < visit.began).collect();
        PARTS
            .into_iter()
            .map(|part| {
                let found = now.and_then(|i| i.parts.get(part)).cloned().unwrap_or_default();
                if !found.how.is_empty() {
                    return (part, found, None);
                }
                let last = before.iter().find_map(|v| Some((v, of(&v.id)?.parts.get(part).filter(|f| !f.how.is_empty())?)));
                let last = last.filter(|l| l.1.how == "needs").map(|(v, f)| {
                    let when = self.at(self.day_of(v));
                    if f.note.trim().is_empty() { say::part_last_needs(when) } else { say::part_last_needs_note(when, f.note.trim()) }
                });
                let against = measured.iter().find(|m| m.part == part && !m.fine).map(|m| m.detail.clone());
                (part, found, last.or(against))
            })
            .collect()
    }

    /// What the strikes of a visit say of the piano. Lines that would rest on too few keys stay away.
    fn measured(&self, piano: &Piano, visit: &Visit) -> Vec<Finding> {
        let is_open = piano.id == self.store.piano().id;
        // the targets of another piano aren't at hand, but every strike knows how far it was from its own
        let off = |s: &Strike| if is_open { self.curves.off(s) } else { s.cents };
        let keys = self.store.by_key(&visit.id);
        let mut all = Vec::new();
        let before: Vec<f64> = keys.values().filter_map(|k| k.before).map(off).collect();
        if before.len() >= LEAST {
            let mean = before.iter().sum::<f64>() / before.len() as f64;
            let detail = say::measured_pitch_is(number(mean.abs(), 0), way(mean, 0.5));
            all.push(Finding { id: "pitch", title: say::measured_pitch(), detail, fine: mean.abs() <= CLOSE, part: "" });
        }
        let last: Vec<(u8, &Strike)> = keys.iter().filter_map(|(n, k)| Some((*n, k.best()?))).collect();
        let was_tuned = keys.values().filter(|k| k.after.is_some()).count() >= LEAST;
        if was_tuned {
            let near = last.iter().filter(|(_, s)| off(s).abs() <= IN_TUNE).count();
            let detail = say::measured_in_tune_are(near, last.len(), number(IN_TUNE, 1));
            all.push(Finding { id: "tune", title: say::measured_in_tune(), detail, fine: 10 * near >= 9 * last.len(), part: "" });
        }
        let mut list = |id, title, detail: &dyn Fn(Vec<Say>) -> Say, none: Say, keys: Vec<u8>, part| {
            let fine = keys.is_empty();
            all.push(Finding { id, title, detail: if fine { none } else { detail(name(&keys)) }, fine, part });
        };
        if last.len() >= LEAST {
            let beating = last.iter().filter(|(_, s)| !s.is_clean()).map(|(n, _)| *n).collect();
            list("unisons", say::measured_unisons(), &say::measured_unisons_beat, say::measured_unisons_clean(), beating, if was_tuned { "strings" } else { "" });
        }
        // where a key was left while tuning, against the pass after it
        let held: Vec<(u8, f64)> = keys.iter().filter_map(|(n, k)| {
            let after = k.after.filter(|s| s.pass == Pass::After)?;
            let left = k.list.iter().rfind(|s| s.pass == Pass::None && s.at < after.at && s.partial == after.partial)?;
            Some((*n, off(after) - off(left)))
        }).collect();
        if held.len() >= LEAST {
            let slipped = held.iter().filter(|h| h.1.abs() > SLIPPED).map(|h| h.0).collect();
            list("held", say::measured_held(), &|keys| say::measured_held_not(number(SLIPPED, 0), keys), say::measured_held_all(), slipped, "pins");
        }
        let times = self.store.time_log(&visit.id).map(Times::new).unwrap_or_default();
        if times.keys.len() >= LEAST {
            let slow: Vec<u8> = times.difficult();
            if !slow.is_empty() {
                list("slow", say::measured_slow(), &say::measured_slow_are, Say::Nothing, slow, "");
            }
        }
        all
    }

    pub(super) fn view_inspection(&self, s: &mut InspectionState) {
        let (piano, visit) = self.visit_on_desk();
        let measured = self.measured(piano, visit);
        s.has_measured = !measured.is_empty();
        s.not_measured = !s.has_measured;
        s.measured = measured
            .into_iter()
            .map(|m| Row {
                id: m.id.into(),
                title: self.word(m.title),
                detail: self.word(m.detail),
                trailing: self.word(if m.fine { say::part_how("fine") } else { say::part_look() }),
                tone: if m.fine { Tone::Good } else { Tone::Near },
                ..Row::default()
            })
            .collect();
        let parts = self.parts_on_desk();
        let count = |how: &str| parts.iter().filter(|p| p.1.how == how).count();
        let (open, needs) = (count(""), count("needs"));
        s.summary = self.word(match () {
            () if open == parts.len() => say::inspection_none(),
            () if needs > 0 => say::inspection_needs(needs),
            () if open > 0 => say::inspection_open(open),
            () => say::inspection_fine(),
        });
        s.can_finish = parts.iter().any(|p| p.1.how.is_empty() && p.2.is_none());
        s.finish = self.word(if open == parts.len() { say::inspection_all_fine() } else { say::inspection_rest_fine() });
        s.parts = parts
            .into_iter()
            .map(|(part, found, against)| {
                let photos = self.store.books.photos.values().filter(|p| p.visit == visit.id && p.part == part).count();
                let note = found.note.trim();
                Row {
                    id: part.into(),
                    title: self.word(say::part_name(part)),
                    detail: if note.is_empty() { against.as_ref().map_or(String::new(), |a| self.word(a.clone())) } else { super::visits::beginning(note) },
                    trailing: self.word(if found.how.is_empty() { against.map_or(Say::Nothing, |_| say::part_look()) } else { say::part_how(known(&found.how)) }),
                    tone: tone(&found.how),
                    badge: if photos == 0 { String::new() } else { self.word(say::photos(photos)) },
                    ..Row::default()
                }
            })
            .collect();
    }
    pub(super) fn view_part(&self, s: &mut PartState) {
        let parts = self.parts_on_desk();
        let Some((part, found, against)) = parts.into_iter().find(|p| p.0 == self.desk.part) else { return };
        let (piano, visit) = self.visit_on_desk();
        s.title = self.word(say::part_name(part));
        s.subtitle = self.word(say::two_facts(Say::Text(piano.name.clone()), Say::Date(self.at(self.day_of(visit)))));
        s.how_options = HOW.map(|h| Choice { id: h.into(), title: self.word(say::part_how(h)), detail: String::new() }).into();
        (s.how, s.note) = (found.how, found.note);
        s.has_against = against.is_some();
        s.against = against.map_or(String::new(), |a| self.word(a));
        s.photos = self.photo_rows(|p| p.piano == piano.id && p.part == part, false);
    }
    /// Every part's colour on the picture of the piano, and how many photos it has.
    pub(crate) fn parts_drawn(&self) -> (Kind, Vec<(&'static str, Option<Tone>, usize)>) {
        let (piano, visit) = self.visit_on_desk();
        let photos = |part: &str| self.store.books.photos.values().filter(|p| p.visit == visit.id && p.part == part).count();
        let parts = self.parts_on_desk().into_iter().map(|(part, f, against)| {
            let said = (!f.how.is_empty()).then(|| tone(&f.how));
            (part, said.or(against.map(|_| Tone::Near)), photos(part))
        });
        (piano.kind, parts.collect())
    }
}

fn tone(how: &str) -> Tone {
    match how {
        "" => Tone::Near, // only shown when something speaks against it
        "needs" => Tone::Off,
        _ => Tone::Good,
    }
}
/// The ways this app knows. A newer app may have written another.
fn known(how: &str) -> &'static str {
    HOW.into_iter().find(|h| *h == how).unwrap_or("done")
}
/// The keys by name, and how many more there are.
fn name(keys: &[u8]) -> Vec<Say> {
    let mut names: Vec<Say> = keys.iter().take(NAMED).map(|n| Say::Key(*n)).collect();
    if keys.len() > NAMED {
        names.push(say::last_more(keys.len() - NAMED));
    }
    names
}
