//! The tuning curve and what it is worked out with; and the plan for a tuning: temperament, pitch raise and the steps of an order.

use crate::curves::Table;
use crate::generated::{Choice, MethodsState, PlanState, Row, StepsState};
use crate::store::{Aims, Kind, Pass, Settings, Strike};
use crate::words::{self, Say, cents, n, number, say};
use crate::{Core, names};
use openpianotuner_dsp::KEY_COUNT;
use std::collections::BTreeMap;
use openpianotuner_tuning::{Check, CurveMethod, Hint, KeyboardFit, Mind, Order, PassAdvice, RaiseCap, RaiseOptions, RaiseRule, Step, StringFit, Temperament, sweep_gaps};

/// Fewest swept keys that say which curve lies nearest.
const ENOUGH: usize = 6;

/// Every curve on the strings the targets come from, and the fixed tables, by the ids of the choice, for comparing them.
#[derive(Default)]
pub struct Compared {
    pub curves: Vec<(&'static str, [f64; KEY_COUNT])>,
    from: Option<u64>,
    pub revision: u64,
    /// Which keys nobody struck can be left out.
    gaps: Vec<Say>,
}

#[derive(Default)]
pub struct Steps {
    pub list: Vec<Step>,
    from: String,
}

fn known<T>(ids: Option<T>, value: &str) -> Option<String> {
    ids.map(|_| value.to_owned())
}
fn known_curve(v: &str) -> Option<String> {
    known(CurveMethod::from_id(v), v).or(known(Table::from_id(v), v))
}
/// What a rule asks for at a key of a piano that is 40 cents flat all over, with the keys below already tuned.
pub(crate) fn example_pull(rule: RaiseRule, n: u8) -> f64 {
    let options = RaiseOptions { tuned: std::array::from_fn(|k| k + 1 < usize::from(n)), ..RaiseOptions::default() };
    openpianotuner_tuning::raise(rule, &[Some(-40.0); KEY_COUNT], &options).map_or(0.0, |p| p.over[usize::from(n) - 1])
}
/// What a rule does, how to tune with it, since each counts on what is already done, and what it comes to.
fn raise_detail(rule: RaiseRule) -> Say {
    let about = names::raise(rule).about;
    let order = match rule.made_for() {
        Some(Order::UpFromA0) => "up",
        Some(_) => "tenor",
        None if rule == RaiseRule::Off => return about,
        None => "any",
    };
    let pull = |n: u8| number(example_pull(rule, n), 0);
    say::raise_detail(order, about, pull(13), pull(49), pull(73))
}
/// One sentence after another.
fn sentences(all: impl IntoIterator<Item = Say>) -> Say {
    all.into_iter().reduce(say::two_sentences).unwrap_or_default()
}
/// How to set a key, `at` the start of a sentence or in the middle of one.
fn hint_words(hint: &Hint, at: &'static str) -> Say {
    let Hint::From { key, apart, up, mind } = hint else { return say::step_fork(at) };
    let interval = match apart {
        3 => "minor-third",
        4 => "third",
        5 => "fourth",
        7 => "fifth",
        9 => "sixth",
        _ => "octave",
    };
    let step = say::step_from(interval, if *up { "up" } else { "down" }, n(*key), at);
    match mind {
        None => step,
        Some(Mind::Wide42) => say::step_wide_4_2(step),
        Some(Mind::Wide63) => say::step_wide_6_3(step),
        Some(Mind::ShareOut(low, high)) => say::step_share_out(step, n(*low), n(*high)),
        Some(Mind::NoBeat) => say::step_no_beat(step),
        Some(Mind::Even) => say::step_even(step),
        Some(Mind::Closes(low, high)) => say::step_circle(step, n(*low), n(*high)),
    }
}

impl Core {
    /// Changes what the open piano is set to.
    pub(crate) fn set_aims(&mut self, change: impl FnOnce(&mut Aims), moves_targets: bool) {
        let mut aims = self.store.aims().clone();
        change(&mut aims);
        if aims == *self.store.aims() {
            return;
        }
        self.store.change_this_piano(|p| p.aims = Some(aims));
        if moves_targets {
            self.stop_following();
            self.tune.clear();
            self.sweep.forget_fits();
            self.targets_changed();
        } else {
            self.curves.plan_raise(&self.store);
        }
    }
    /// Changes what new pianos start with.
    pub(crate) fn set_usual(&mut self, change: impl FnOnce(&mut Aims)) {
        change(&mut self.store.settings.usual);
        self.store.save_settings();
    }
    pub(crate) fn set_curve(&mut self, v: &str) {
        let Some(id) = known_curve(v) else { return };
        self.set_aims(|s| s.curve = id, true);
    }
    pub(crate) fn set_usual_curve(&mut self, v: &str) {
        let Some(id) = known_curve(v) else { return };
        self.set_usual(|s| s.curve = id);
    }
    pub(crate) fn set_temperament(&mut self, v: &str) {
        let Some(id) = known(Temperament::from_id(v), v) else { return };
        self.set_aims(|s| s.temperament = id, true);
    }
    pub(crate) fn set_usual_temperament(&mut self, v: &str) {
        let Some(id) = known(Temperament::from_id(v), v) else { return };
        self.set_usual(|s| s.temperament = id);
    }
    pub(crate) fn set_keyboard_fit(&mut self, v: &str) {
        let Some(id) = known(KeyboardFit::from_id(v), v) else { return };
        self.set_aims(|s| s.keyboard_fit = id, true);
    }
    pub(crate) fn set_string_fit(&mut self, v: &str) {
        let Some(id) = known(StringFit::from_id(v), v) else { return };
        self.set_aims(|s| s.string_fit = id, true);
    }
    pub(crate) fn set_raise(&mut self, v: &str) {
        let Some(id) = known(RaiseRule::from_id(v), v) else { return };
        self.set_aims(|s| s.raise = id, false);
    }
    pub(crate) fn set_cap(&mut self, v: &str) {
        let Some(id) = known(RaiseCap::from_id(v), v) else { return };
        self.set_aims(|s| s.cap = id, false);
    }
    pub(crate) fn set_order(&mut self, v: &str) {
        let Some(id) = known(Order::from_id(v), v) else { return };
        if self.store.settings.order != id {
            (self.store.settings.order, self.store.settings.step) = (id, 0);
            self.store.save_settings();
            self.plan_steps();
        }
    }
    pub(crate) fn set_kind(&mut self, v: &str) {
        let kind = if v == "upright" { Kind::Upright } else { Kind::Grand };
        self.store.change_this_piano(|p| p.kind = kind);
        self.curves.plan_raise(&self.store);
    }
    pub(crate) fn reset_methods(&mut self) {
        let usual = self.store.settings.usual.clone();
        self.set_aims(|a| usual_curve(a, &usual), true);
    }
    pub(crate) fn reset_plan(&mut self) {
        self.set_order(&Settings::default().order);
        let usual = self.store.settings.usual.clone();
        self.set_aims(|a| usual_plan(a, &usual), true);
    }
    pub(crate) fn show_sweep_on_curves(&mut self, on: bool) {
        self.store.settings.sweep_on_curves = on;
        self.store.save_settings();
    }

    // ---- the tuning order ----

    pub(crate) fn plan_steps(&mut self) {
        let order = Order::from_id(&self.store.settings.order).unwrap_or_default();
        let low = self.curves.lowest_plain(&self.store);
        let from = format!("{order:?}{low:?}");
        if self.steps.from != from {
            self.steps = Steps { list: order.steps(low), from };
        }
    }
    fn step_at(&self) -> Option<(usize, &Step)> {
        let list = &self.steps.list;
        let at = self.store.settings.step.min(list.len().checked_sub(1)?);
        Some((at, &list[at]))
    }
    pub(crate) fn go_to_step(&mut self, at: usize) {
        if self.steps.list.is_empty() {
            return;
        }
        let at = at.min(self.steps.list.len() - 1);
        self.store.settings.step = at;
        self.store.save_settings();
        let n = self.steps.list[at].key.number() as u8;
        self.tune.key = n;
        if self.tune.lock.is_some() {
            self.tune.lock = Some(n);
        }
        self.stop_following();
        self.tune.clear();
        self.tune.shown.key = Some(n);
        self.test_follows_screen();
    }
    pub(crate) fn step_by(&mut self, by: i64) {
        let at = self.step_at().map_or(0, |s| s.0) as i64;
        self.go_to_step((at + by).max(0) as usize);
    }
    /// What to do and hear at one step.
    fn step_detail(&self, step: &Step, short: bool) -> Option<Say> {
        let curve = self.curves.curve();
        let hint = step.hint.iter().map(|h| hint_words(h, if short { "middle" } else { "start" }));
        let checks = step.checks.iter().map(|c| {
            let Check { interval, window } = c;
            let e = c.expected(curve);
            let (lower, upper, beats) = (n(interval.lower), n(interval.upper), words::beats_long(e.rate));
            if let (Some((slow, fast)), Some((a, b)), true, false) = (window, e.window, e.window_holds, short) {
                return say::step_check_between(lower, upper, beats, n(slow.lower), n(slow.upper), words::beats_long(a), n(fast.lower), n(fast.upper), words::beats_long(b));
            }
            say::step_check(lower, upper, beats)
        });
        hint.chain(checks).reduce(say::step_both)
    }
    pub(crate) fn step_words(&self) -> Option<Say> {
        let (at, step) = self.step_at()?;
        let (at, of, key) = (at + 1, self.steps.list.len(), n(step.key));
        Some(match self.step_detail(step, true) {
            None => say::step_now(at, of, key),
            Some(what) => say::step_now_do(at, of, key, what),
        })
    }
    pub(crate) fn view_steps(&self, s: &mut StepsState) {
        let order = Order::from_id(&self.store.settings.order).unwrap_or_default();
        s.title = self.word(names::order(order).title);
        let now = self.step_at().map(|s| s.0);
        s.list = self
            .steps
            .list
            .iter()
            .enumerate()
            .map(|(i, step)| Row { id: i.to_string(), title: self.word(say::step_title(i + 1, n(step.key))), detail: self.word(self.step_detail(step, false).unwrap_or_default()), selected: Some(i) == now, ..Row::default() })
            .collect();
    }

    // ---- the Methods and Plan screens ----

    /// Works out every curve for comparison. Takes some hundred milliseconds, so it runs only when asked for.
    pub(crate) fn compare_methods(&mut self) {
        self.compared.gaps = self.gap_words();
        if self.compared.from == Some(self.curves.revision) {
            return;
        }
        self.compared.from = Some(self.curves.revision);
        self.compared.revision += 1;
        let used = self.curves.curve();
        self.compared.curves = CurveMethod::ALL
            .into_iter()
            .filter(|m| *m == used.method || self.curves.is_locked() || !m.is_slow())
            .filter_map(|m| Some((m.id(), if m == used.method { used.first_partial } else { self.curves.compare(m)?.first_partial })))
            .chain(Table::ALL.map(|t| (t.id(), self.curves.compare_table(t))))
            .collect();
        self.stale = true;
    }
    /// The id of the curve the targets come from: another than the one asked for where that can't be worked out.
    pub(crate) fn curve_in_use(&self) -> &'static str {
        Table::from_id(&self.store.aims().curve).map_or_else(|| self.curves.curve().method.id(), Table::id)
    }
    /// Where the current pass of the sweep found the strings: each key's latest strike, in cents from equal temperament.
    pub(crate) fn swept(&self) -> BTreeMap<u8, f64> {
        let now = |s: &&Strike| s.pass == self.sweep.pass;
        self.store.in_visit(&self.store.visit().id).filter(now).filter_map(|s| Some((s.key, self.curves.first_partial_at(s)?))).collect()
    }
    /// Which curve the sweep lies nearest to, and how far from it on average.
    fn nearest_curve(&self, swept: &BTreeMap<u8, f64>) -> Option<(&'static str, f64)> {
        let away = |c: &[f64; KEY_COUNT]| swept.iter().map(|(n, v)| (v - c[usize::from(*n) - 1]).abs()).sum::<f64>() / swept.len() as f64;
        self.compared.curves.iter().filter(|_| swept.len() >= ENOUGH).map(|c| (c.0, away(&c.1))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub(crate) fn view_methods(&self, s: &mut MethodsState) {
        let (set, on) = (self.store.aims(), self.store.settings.sweep_on_curves);
        let option = |id: &str, named: names::Named, says_more: bool| Choice { id: id.into(), title: self.word(named.title), detail: if says_more { self.word(named.about) } else { String::new() } };
        s.curve = set.curve.clone();
        let methods = CurveMethod::ALL.into_iter().map(|m| option(m.id(), names::curve(m), true));
        s.curve_options = methods.chain(Table::ALL.into_iter().map(|t| option(t.id(), names::table(t), true))).collect();
        let table = Table::from_id(&set.curve);
        let measured = self.curves.measured();
        let widest = (0..KEY_COUNT)
            .map(|i| {
                let all = || self.compared.curves.iter().filter(|c| Table::from_id(c.0).is_none());
                let at = |f: fn(f64, f64) -> f64, start| all().map(|c| c.1[i]).fold(start, f);
                (at(f64::max, f64::NEG_INFINITY) - at(f64::min, f64::INFINITY), i)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|w| w.0.is_finite() && w.0 > 0.0);
        let mut text = Vec::new();
        let (asked, used) = (CurveMethod::from_id(&set.curve).unwrap_or_default(), self.curves.curve().method);
        if asked != used && table.is_none() {
            text.push(say::curves_cannot(names::curve(asked).title, names::curve_inside(used)));
        }
        text.push(if measured == 0 { say::curves_typical() } else { say::curves_from(measured) });
        text.extend(widest.map(|(apart, i)| say::curves_differ(i as u8 + 1, number(apart, 0))));
        let swept = self.swept();
        s.has_sweep = !swept.is_empty();
        s.show_sweep = on;
        let keys = say::keys(swept.len());
        s.sweep_detail = self.word(if self.sweep.pass == Pass::After { say::curves_sweep_after(keys) } else { say::curves_sweep_before(keys) });
        if let Some((id, away)) = self.nearest_curve(&swept).filter(|_| on) {
            let named = CurveMethod::from_id(id).map(names::curve).or(Table::from_id(id).map(names::table));
            text.insert(0, say::curves_nearest(named.map(|n| n.title).unwrap_or_default(), number(away, 1)));
        }
        s.curve_text = self.word(sentences(text));

        let keyboard = KeyboardFit::from_id(&set.keyboard_fit).unwrap_or_default();
        s.keyboard_fit = set.keyboard_fit.clone();
        s.keyboard_fit_options = KeyboardFit::ALL.map(|f| option(f.id(), names::keyboard_fit(f), false)).into();
        let locked = || self.curves.is_locked().then(say::fit_locked);
        s.keyboard_fit_text = self.word(sentences([names::keyboard_fit(keyboard).about].into_iter().chain(locked()).chain(self.compared.gaps.iter().cloned())));
        let string = StringFit::from_id(&set.string_fit).unwrap_or_default();
        s.string_fit = set.string_fit.clone();
        s.string_fit_options = StringFit::ALL.map(|f| option(f.id(), names::string_fit(f), false)).into();
        s.string_fit_text = self.word(sentences([names::string_fit(string).about].into_iter().chain(locked())));

        s.curve_name = self.word(table.map_or_else(|| names::curve(used), names::table).title);
        let mut plain = set.clone();
        usual_curve(&mut plain, &self.store.settings.usual);
        s.changed = plain != *set;
    }
    pub(crate) fn view_plan(&self, s: &mut PlanState) {
        let (set, order_id) = (self.store.aims(), &self.store.settings.order);
        let temperament = Temperament::from_id(&set.temperament).unwrap_or_default();
        s.temperament = set.temperament.clone();
        if s.temperament_options.is_empty() {
            let detail = |t| say::temperament_detail(names::music(t).unwrap_or_else(say::temperament_any_music), names::temperament(t).about);
            s.temperament_options = Temperament::ALL.map(|t| Choice { id: t.id().into(), title: self.word(names::temperament_in_list(t)), detail: self.word(detail(t)) }).into();
        }
        let title = || names::temperament(temperament).title;
        s.temperament_name = self.word(title());
        s.temperament_text = self.word(match names::music(temperament) {
            _ if temperament == Temperament::Equal => say::temperament_text_equal(),
            Some(years) => say::temperament_text(years),
            None => say::temperament_text_modern(),
        });
        s.temperament_cents = self.word(if temperament == Temperament::Equal {
            say::temperament_in_use_equal()
        } else {
            let each = (1..=12).map(|n| say::temperament_note(n, cents(temperament.offset(crate::curves::key(n)))));
            say::temperament_in_use(title(), each.collect())
        });
        s.temperament_graph = self.word(if temperament == Temperament::Equal { say::temperament_graph_equal() } else { say::temperament_graph(title()) });

        let rule = RaiseRule::from_id(&set.raise).unwrap_or_default();
        let order = Order::from_id(order_id).unwrap_or_default();
        s.raise = set.raise.clone();
        if s.raise_options.is_empty() {
            let option = |r| {
                let (title, detail) = (names::raise(r).title, raise_detail(r));
                // a place to start, since no published test says which is best
                let (title, detail) = if r == RaiseRule::SixKeysBelow { (say::raise_good_default(title), say::raise_start_here(detail)) } else { (title, detail) };
                Choice { id: r.id().into(), title: self.word(title), detail: self.word(detail) }
            };
            s.raise_options = RaiseRule::ALL.map(option).into();
        }
        s.raise_name = self.word(names::raise(rule).title);
        s.raise_on = rule != RaiseRule::Off;
        s.raise_text = self.word(match (&self.curves.raise, s.raise_on) {
            (Some(plan), _) => say::raise_before(words::flat_or_sharp(plan.median), names::advice(PassAdvice::for_median(plan.median))),
            (None, true) => say::raise_needs_sweep(),
            (None, false) => say::raise_not_on(),
        });
        s.raise_graph = self.word(match (&self.curves.raise, s.raise_on) {
            (Some(_), _) => say::raise_graph(),
            (None, true) => say::raise_graph_example(),
            (None, false) if self.store.in_visit(&self.store.visit().id).any(|s| s.pass != Pass::After) => say::raise_graph_off(),
            (None, false) => say::raise_graph_off_example(),
        });
        s.cap = set.cap.clone();
        s.kind = if self.store.piano().kind == Kind::Upright { "upright".into() } else { "grand".into() };
        let made_for = rule.made_for().filter(|o| order != Order::Free && order != *o);
        s.has_raise_warning = made_for.is_some();
        s.raise_warning = made_for.map_or(String::new(), |o| self.word(say::raise_other_order(names::order(o).title)));

        s.order = order_id.clone();
        s.order_options = Order::ALL.map(|o| Choice { id: o.id().into(), title: self.word(names::order(o).title), detail: String::new() }).into();
        s.order_text = self.word(names::order(order).about);

        let mut plain = set.clone();
        usual_plan(&mut plain, &self.store.settings.usual);
        s.changed = plain != *set || order != Order::default();
    }
    /// Which keys nobody struck can be left out of a sweep.
    fn gap_words(&self) -> Vec<Say> {
        let strings = self.curves.latest_live().map(|l| &l.strings);
        let Some(gaps) = strings.and_then(|s| sweep_gaps(s, self.store.piano().plain_low.map(crate::curves::key))) else { return Vec::new() };
        let runs = |keys: &[openpianotuner_dsp::Key]| words::runs(&keys.iter().map(|k| n(*k)).collect::<Vec<_>>());
        let mut text = Vec::new();
        if !gaps.worth_striking.is_empty() {
            text.push(say::fit_worth_striking(runs(&gaps.worth_striking)));
        }
        if !gaps.safe_to_skip.is_empty() {
            text.push(say::fit_safe_to_skip(runs(&gaps.safe_to_skip)));
        }
        text
    }
}

/// The curve as new pianos start with it, and the rest as it is.
fn usual_curve(s: &mut Aims, usual: &Aims) {
    (s.curve, s.keyboard_fit, s.string_fit) = (usual.curve.clone(), usual.keyboard_fit.clone(), usual.string_fit.clone());
}
fn usual_plan(s: &mut Aims, usual: &Aims) {
    (s.temperament, s.raise, s.cap) = (usual.temperament.clone(), usual.raise.clone(), usual.cap.clone());
}
