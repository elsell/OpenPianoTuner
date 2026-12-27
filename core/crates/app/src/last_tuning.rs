//! What the before pass says about how the piano was tuned last time.

use crate::generated::{LastState, Row, Tone};
use crate::store::{Pass, Strike};
use crate::words::{Say, cents, n, number, say, way};
use crate::{Core, names};
use openpianotuner_tuning::{Air, CurveMethod, LastTuning, LastTuningError, PastStretch, SweptKey, Temperament, last_tuning};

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
            let stretch = live.basis.curve(CurveMethod::IntervalWeighted, Temperament::Equal, 440.0).first_partial;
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
        s.headline = self.word(match (f.family, f.likely) {
            (Some(x), _) => say::last_is(x.id()),
            (None, Some(x)) => say::last_is_probably(x.id()),
            (None, None) => say::last_unknown(),
        });
        let mut text = vec![say::last_from(say::keys(f.keys), self.last.visit)];
        if f.likely.is_none() {
            let scatter = number(f.scatter, 0);
            text.push(if f.is_too_uneven { say::last_uneven(scatter) } else { say::last_drifted(scatter) });
        }
        match f.stretch {
            Some(PastStretch::Stretched) => text.push(say::last_stretched()),
            Some(PastStretch::None) => text.push(say::last_not_stretched()),
            None => {}
        }
        text.push(say::last_pitch(number(f.level.abs(), 0), way(f.level, 0.5), number(f.a4_then.0, 0), number(f.a4_then.1, 0)));
        if let Some(air) = f.air {
            text.push(if air == Air::Wetter { say::last_wetter() } else { say::last_drier() });
        }
        if !f.moved.is_empty() {
            let mut keys: Vec<Say> = f.moved.iter().take(MOVED_SHOWN).map(|m| say::key_and_cents(n(m.key), cents(m.cents))).collect();
            if f.moved.len() > MOVED_SHOWN {
                keys.push(say::last_more(f.moved.len() - MOVED_SHOWN));
            }
            text.push(say::last_out_of_line(keys));
        }
        s.summary = self.word(text.into_iter().reduce(say::two_sentences).unwrap_or_default());
        let mut families = f.families.clone();
        families.sort_by(|a, b| b.1.total_cmp(&a.1));
        let row = |id: &str, title: Say, detail: Say, share: f64, selected: bool| Row { id: id.into(), title: self.word(title), detail: self.word(detail), trailing: self.word(say::percent(number((100.0 * share).max(0.0), 0))), tone: Tone::Plain, badge: String::new(), selected, heading: false };
        s.methods = families
            .iter()
            .enumerate()
            .map(|(i, (x, share))| {
                let mut nearest = f.temperaments.iter().filter(|t| t.0.family() == Some(*x)).map(|t| names::past_temperament(t.0));
                let detail = nearest.next().zip(nearest.next()).map_or(Say::Nothing, |(first, second)| say::last_nearest(first, second));
                row(x.id(), say::last_family(x.id()), detail, *share, i == 0 && *share >= f.none_of_these)
            })
            .chain([row("other", say::last_other(), Say::Nothing, f.none_of_these, families.first().is_none_or(|x| x.1 < f.none_of_these))])
            .collect();
    }
}
