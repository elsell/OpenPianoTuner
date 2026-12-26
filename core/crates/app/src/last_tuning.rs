//! What the before pass says about how the piano was tuned last time.

use crate::generated::{LastState, Row, Tone};
use crate::store::{Pass, Strike};
use crate::{Core, wording};
use opentuner_tuning::{Air, LastTuning, LastTuningError, PastStretch, SweptKey, TemperamentFamily, last_tuning};

/// Fewest keys the analysis needs.
const LEAST: usize = 40;
const MOVED_SHOWN: usize = 8;

#[derive(Default)]
pub struct Last {
    pub found: Option<Result<LastTuning, LastTuningError>>,
    /// Each key's distance from a stretched equal temperament at the level the piano has drifted to.
    pub dots: Vec<(u8, f64)>,
    from: (u64, String),
    keys: usize,
    /// When the visit it looked at began.
    visit: f64,
    pub revision: u64,
}

impl Core {
    /// The newest visit with a before pass long enough, and that pass.
    fn swept_before(&self) -> Option<(f64, Vec<&Strike>)> {
        let visits = self.store.piano().visits.iter().rev().filter(|v| !v.check);
        let mut best: Option<(f64, Vec<&Strike>)> = None;
        for v in visits {
            let swept: Vec<&Strike> = self.store.by_key(&v.id).values().filter_map(|k| k.before.filter(|s| s.pass == Pass::Before)).collect();
            if swept.len() >= LEAST {
                return Some((v.began, swept));
            }
            if best.as_ref().is_none_or(|b| swept.len() > b.1.len()) {
                best = Some((v.began, swept));
            }
        }
        best
    }
    /// Takes some tenths of a second, so it runs when the keyboard is quiet or the screen opens.
    pub(crate) fn find_last_tuning(&mut self) {
        let from = (self.store.revision, self.store.piano().id.clone());
        if self.last.from == from {
            return;
        }
        let low = self.store.piano().plain_low.map(crate::curves::key);
        self.curves.live(&self.store);
        let Some(live) = self.curves.latest_live() else { return };
        let swept = self.swept_before();
        let keys: Vec<SweptKey> = swept.iter().flat_map(|s| &s.1).filter_map(|s| Some(SweptKey::from_frequency(crate::curves::key(s.key), s.string.as_ref()?.fundamental, s.sigma, &live.model))).collect();
        // the same strikes give the same answer, and it takes a while
        if self.last.keys == keys.len() && self.last.found.is_some() && self.last.from.1 == from.1 && self.sweep.running {
            return;
        }
        let found = if keys.len() < LEAST { Err(LastTuningError::TooFewKeys { have: keys.len(), needed: LEAST }) } else { last_tuning(&keys, &live.model, low.or(live.model.lowest_plain)) };
        let dots = found.as_ref().map_or(Vec::new(), |f| {
            let stretch = opentuner_tuning::curve(opentuner_tuning::CurveMethod::IntervalWeighted, &live.model, &opentuner_tuning::CurveContext::new(440.0, &[])).first_partial;
            keys.iter().map(|k| (k.key.number() as u8, k.cents - stretch[k.key.index()] - f.level)).collect()
        });
        self.last = Last { found: Some(found), dots, from, keys: keys.len(), visit: swept.map_or(0.0, |s| s.0), revision: self.last.revision + 1 };
        self.stale = true;
    }

    pub(crate) fn view_last(&self, s: &mut LastState) {
        let Some(Ok(f)) = &self.last.found else {
            (s.has, s.none) = (false, true);
            return;
        };
        (s.has, s.none) = (true, false);
        let family = |f: TemperamentFamily| match f {
            TemperamentFamily::Equal => "equal temperament, or very close to it",
            TemperamentFamily::Mild => "a mildly unequal temperament",
            TemperamentFamily::Strong => "a strongly unequal temperament",
            TemperamentFamily::Meantone => "a meantone temperament",
        };
        s.headline = match (f.family, f.likely) {
            (Some(x), _) => wording::capital(family(x)),
            (None, Some(x)) => format!("Probably {}", family(x)),
            (None, None) => "Can't tell which temperament".into(),
        };
        let mut text = vec![format!("From {} of the before pass on {}.", wording::count(f.keys, "key", "keys"), self.local().date(self.last.visit))];
        if f.likely.is_none() {
            text.push(if f.is_too_uneven {
                format!("The keys have drifted too unevenly, about {:.0} cents each, for any pattern to be trusted.", f.scatter)
            } else {
                format!("The keys have drifted about {:.0} cents each on their own, as much as the temperaments differ.", f.scatter)
            });
        }
        match f.stretch {
            Some(PastStretch::Stretched) => text.push("The octaves were stretched, as a tuner or a tuning app does it.".into()),
            Some(PastStretch::None) => text.push("The octaves weren't stretched, as with a plain chromatic tuner.".into()),
            None => {}
        }
        let now = if f.level.abs() < 0.5 { "at A440".into() } else { format!("{:.0} cents {} of A440", f.level.abs(), if f.level < 0.0 { "flat" } else { "sharp" }) };
        text.push(format!("The middle now sits {now}, so the last A4 was somewhere from {:.0} to {:.0} Hz.", f.a4_then.0, f.a4_then.1));
        if let Some(air) = f.air {
            let (word, way) = if air == Air::Wetter { ("wetter", "sharp") } else { ("drier", "flat") };
            text.push(format!("The room is probably {word} than it was then: the notes just above the bass strings went {way} of the rest."));
        }
        if !f.moved.is_empty() {
            let mut names: Vec<String> = f.moved.iter().take(MOVED_SHOWN).map(|m| format!("{} {}", m.key, wording::cents(m.cents))).collect();
            if f.moved.len() > MOVED_SHOWN {
                names.push(format!("{} more", f.moved.len() - MOVED_SHOWN));
            }
            text.push(format!("Out of line with their neighbours: {}.", wording::listed(&names)));
        }
        s.summary = text.join(" ");
        let mut families = f.families.clone();
        families.sort_by(|a, b| b.1.total_cmp(&a.1));
        let row = |id: &str, title: String, detail: String, share: f64, selected: bool| Row { id: id.into(), title, detail, trailing: format!("{:.0}%", (100.0 * share).max(0.0)), tone: Tone::Plain, badge: String::new(), selected };
        s.methods = families
            .iter()
            .enumerate()
            .map(|(i, (x, share))| {
                let nearest: Vec<String> = f.temperaments.iter().filter(|t| t.0.family() == Some(*x)).take(2).map(|t| t.0.title().to_owned()).collect();
                row(x.id(), wording::capital(x.title()), if nearest.len() > 1 { format!("Nearest: {}", nearest.join(", then ")) } else { String::new() }, *share, i == 0 && *share >= f.none_of_these)
            })
            .chain([row("other", "None of these".into(), String::new(), f.none_of_these, families.first().is_none_or(|x| x.1 < f.none_of_these))])
            .collect();
    }
}
