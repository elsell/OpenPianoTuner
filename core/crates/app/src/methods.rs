//! The tuning curve and what it is worked out with; and the plan for a tuning: temperament, pitch raise and the steps of an order.

use crate::curves::Table;
use crate::generated::{Choice, MethodsState, PlanState, Row, StepsState};
use crate::store::{Aims, Kind, Pass, Settings, Strike};
use crate::{Core, wording};
use opentuner_dsp::KEY_COUNT;
use std::collections::BTreeMap;
use opentuner_tuning::{BeatPair, Check, CurveMethod, KeyboardFit, Order, PassAdvice, RaiseCap, RaiseOptions, RaiseRule, Step, StringFit, Temperament, sweep_gaps};

/// Fewest swept keys that say which curve lies nearest.
const ENOUGH: usize = 6;

/// Every curve on the strings the targets come from, and the fixed tables, by the ids of the choice, for comparing them.
#[derive(Default)]
pub struct Compared {
    pub curves: Vec<(&'static str, [f64; KEY_COUNT])>,
    from: Option<u64>,
    pub revision: u64,
    /// Which keys nobody struck can be left out.
    gaps: String,
}

#[derive(Default)]
pub struct Steps {
    pub list: Vec<Step>,
    from: String,
}

macro_rules! choices {
    ($kind:ty, $detail:expr) => {
        <$kind>::ALL
            .iter()
            .map(|m| Choice { id: m.id().into(), title: m.title().into(), detail: $detail(*m) })
            .collect()
    };
}
fn known<T>(ids: Option<T>, value: &str) -> Option<String> {
    ids.map(|_| value.to_owned())
}
fn known_curve(v: &str) -> Option<String> {
    known(CurveMethod::from_id(v), v).or(known(Table::from_id(v), v))
}
/// Marks the one that fits nearly everyone.
pub(crate) fn recommend(options: &mut [Choice], id: &str) {
    mark(options, id, "recommended");
}
fn mark(options: &mut [Choice], id: &str, word: &str) {
    if let Some(o) = options.iter_mut().find(|o| o.id == id) {
        o.title = format!("{} ({word})", o.title);
    }
}
/// What a rule asks for at a key of a piano that is 40 cents flat all over, with the keys below already tuned.
pub(crate) fn example_pull(rule: RaiseRule, n: u8) -> f64 {
    let options = RaiseOptions { tuned: std::array::from_fn(|k| k + 1 < usize::from(n)), ..RaiseOptions::default() };
    opentuner_tuning::raise(rule, &[Some(-40.0); KEY_COUNT], &options).map_or(0.0, |p| p.over[usize::from(n) - 1])
}
fn example(rule: RaiseRule) -> String {
    let pull = |n: u8| example_pull(rule, n);
    format!("If all is 40 cents flat: {:.0} cents past at A1, {:.0} at A4, {:.0} at A6.", pull(13), pull(49), pull(73))
}
fn pair(p: &BeatPair) -> String {
    format!("{} with {}", p.lower, p.upper)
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
    fn step_detail(&self, step: &Step, short: bool) -> String {
        let curve = self.curves.curve();
        let mut parts: Vec<String> = if step.hint.is_empty() { Vec::new() } else { vec![step.hint.clone()] };
        for c in &step.checks {
            let Check { interval, window } = c;
            let e = c.expected(curve);
            let mut text = format!("{} {}", pair(interval), wording::beats_long(e.rate));
            if let (Some((slower, faster)), Some((a, b)), true, false) = (window, e.window, e.window_holds, short) {
                text = format!("{text}, faster than {} at {} and slower than {} at {}", pair(slower), wording::beats_long(a), pair(faster), wording::beats_long(b));
            }
            parts.push(text);
        }
        wording::capital(&parts.join("; "))
    }
    pub(crate) fn step_words(&self) -> Option<String> {
        let (at, step) = self.step_at()?;
        let detail = self.step_detail(step, true);
        let start = format!("Step {} of {}, {}", at + 1, self.steps.list.len(), step.key);
        Some(if detail.is_empty() { start } else { format!("{start}: {}", lower_first(&detail)) })
    }
    pub(crate) fn view_steps(&self, s: &mut StepsState) {
        let order = Order::from_id(&self.store.settings.order).unwrap_or_default();
        s.title = order.title().into();
        let now = self.step_at().map(|s| s.0);
        s.list = self
            .steps
            .list
            .iter()
            .enumerate()
            .map(|(i, step)| Row { id: i.to_string(), title: format!("{}. {}", i + 1, step.key), detail: self.step_detail(step, false), selected: Some(i) == now, ..Row::default() })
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
        let about = |m: CurveMethod| m.explanation().to_owned();
        let none = |text: &str| text.to_owned();
        s.curve = set.curve.clone();
        s.curve_options = choices!(CurveMethod, about);
        s.curve_options.extend(Table::ALL.map(|t| Choice { id: t.id().into(), title: t.title().into(), detail: t.explanation().into() }));
        let table = Table::from_id(&set.curve);
        let n = self.curves.measured();
        let widest = (0..KEY_COUNT)
            .map(|i| {
                let measured = || self.compared.curves.iter().filter(|c| Table::from_id(c.0).is_none());
                let at = |f: fn(f64, f64) -> f64, start| measured().map(|c| c.1[i]).fold(start, f);
                (at(f64::max, f64::NEG_INFINITY) - at(f64::min, f64::INFINITY), i)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|w| w.0.is_finite() && w.0 > 0.0);
        let from = if n == 0 { "No targets from this piano yet, so these are for a typical one.".into() } else { format!("From {}; the heavy line is in use.", wording::count(n, "measured key", "measured keys")) };
        let (asked, used) = (CurveMethod::from_id(&set.curve).unwrap_or_default(), self.curves.curve().method);
        let from = if asked == used || table.is_some() { from } else { format!("{} can't be worked out for these strings, so the targets come from the {}. {from}", asked.title(), lower_first(used.title())) };
        s.curve_text = widest.map_or(from.clone(), |(apart, i)| format!("{from} The methods differ most at {}, by {apart:.0} cents.", wording::name(i as u8 + 1)));
        let swept = self.swept();
        s.has_sweep = !swept.is_empty();
        s.show_sweep = on;
        let pass = if self.sweep.pass == Pass::After { "after" } else { "before" };
        s.sweep_detail = format!("{} from the {pass} pass of this visit", wording::count(swept.len(), "key", "keys"));
        if let Some((id, away)) = self.nearest_curve(&swept).filter(|_| on) {
            let title = CurveMethod::from_id(id).map_or_else(|| Table::from_id(id).map_or("", Table::title), CurveMethod::title);
            s.curve_text = format!("This sweep lies nearest to \"{title}\", {away:.1} cents away on average. {}", s.curve_text);
        }

        let keyboard = KeyboardFit::from_id(&set.keyboard_fit).unwrap_or_default();
        s.keyboard_fit = set.keyboard_fit.clone();
        s.keyboard_fit_options = choices!(KeyboardFit, |_| none(""));
        let locked = if self.curves.is_locked() { " The curve is locked, so this moves no target until you unlock it." } else { "" };
        s.keyboard_fit_text = format!("{}{locked}{}", keyboard.explanation(), self.compared.gaps);
        let string = StringFit::from_id(&set.string_fit).unwrap_or_default();
        s.string_fit = set.string_fit.clone();
        s.string_fit_options = choices!(StringFit, |_| none(""));
        s.string_fit_text = format!("{}{locked}", string.explanation());

        s.curve_name = table.map_or(used.title(), Table::title).into();
        let mut plain = set.clone();
        usual_curve(&mut plain, &self.store.settings.usual);
        s.changed = plain != *set;
    }
    pub(crate) fn view_plan(&self, s: &mut PlanState) {
        let (set, order_id) = (self.store.aims(), &self.store.settings.order);
        let none = |text: &str| text.to_owned();
        let temperament = Temperament::from_id(&set.temperament).unwrap_or_default();
        s.temperament = set.temperament.clone();
        if s.temperament_options.is_empty() {
            s.temperament_options = choices!(Temperament, |t: Temperament| format!("Music: {}\n{}", t.music().unwrap_or("any, with no period of its own"), t.explanation()));
            recommend(&mut s.temperament_options, Temperament::Equal.id());
        }
        s.temperament_name = temperament.title().into();
        s.temperament_text = match temperament.music() {
            _ if temperament == Temperament::Equal => "Every key sounds alike. The usual choice.".into(),
            Some(years) => format!("Suits music of {years}."),
            None => "Modern, for music of any period.".into(),
        };
        s.temperament_cents = if temperament == Temperament::Equal {
            "In use: Equal.".into()
        } else {
            let notes = ["A", "A♯", "B", "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯"];
            let each: Vec<String> = notes.iter().zip(1u8..).map(|(name, n)| format!("{name} {}", wording::cents(temperament.offset(crate::curves::key(n))))).collect();
            format!("In use: {}. Cents from equal, on top of the curve: {}.", temperament.title(), each.join(", "))
        };
        s.temperament_graph = if temperament == Temperament::Equal {
            "The graph is this piano's tuning curve. Pick another temperament to see which notes it moves.".into()
        } else {
            format!("The heavy line is this piano's tuning curve in {}, and the thin one is the same curve in Equal.", temperament.title())
        };

        let rule = RaiseRule::from_id(&set.raise).unwrap_or_default();
        let order = Order::from_id(order_id).unwrap_or_default();
        s.raise = set.raise.clone();
        if s.raise_options.is_empty() {
            s.raise_options = choices!(RaiseRule, |r: RaiseRule| match r.tune() {
                Some(order) => format!("Tune: {order}\n{}\n{}", r.explanation(), example(r)),
                None => r.explanation().to_owned(),
            });
            // a place to start, since no published test says which is best
            let start = RaiseRule::SixKeysBelow.id();
            mark(&mut s.raise_options, start, "good default");
            if let Some(o) = s.raise_options.iter_mut().find(|o| o.id == start) {
                o.detail = format!("Not sure? Start here: it comes from a CyberTuner patent of 1998.\n{}", o.detail);
            }
        }
        s.raise_name = rule.title().into();
        s.raise_on = rule != RaiseRule::Off;
        let state = match (&self.curves.raise, s.raise_on) {
            (Some(plan), _) => format!("The before pass is {} in the middle. {}", flat_or_sharp(plan.median), PassAdvice::for_median(plan.median).text()),
            (None, true) => "It needs a before pass of this visit to work from.".into(),
            (None, false) => "You tune straight to the target. Turn it on for a piano more than about 10 cents from pitch.".into(),
        };
        s.raise_text = state;
        s.raise_graph = match (&self.curves.raise, s.raise_on) {
            (Some(_), _) => "The thin line is the target and the heavy one is where to aim. The faint ones are the other ways to guess.",
            (None, true) => "The thin line is the target and the heavy one is where to aim, on a piano 40 cents flat until this visit has a before pass.",
            (None, false) if self.store.in_visit(&self.store.visit().id).any(|s| s.pass != Pass::After) => "The heavy line is the target. The faint ones are where each way to guess would aim.",
            (None, false) => "The heavy line is the target. The faint ones are where each way to guess would aim on a piano 40 cents flat, until this visit has a before pass.",
        }
        .into();
        s.cap = set.cap.clone();
        s.kind = if self.store.piano().kind == Kind::Upright { "upright".into() } else { "grand".into() };
        let made_for = rule.made_for().filter(|o| order != Order::Free && order != *o);
        s.has_raise_warning = made_for.is_some();
        s.raise_warning = made_for.map_or(String::new(), |o| format!("This pitch raise was made for the order \"{}\". In another order its amounts are off.", o.title()));

        s.order = order_id.clone();
        s.order_options = choices!(Order, |_| none(""));
        s.order_text = order.explanation().into();

        let mut plain = set.clone();
        usual_plan(&mut plain, &self.store.settings.usual);
        s.changed = plain != *set || order != Order::default();
    }
    /// Which keys nobody struck can be left out of a sweep.
    fn gap_words(&self) -> String {
        let strings = self.curves.latest_live().map(|l| &l.strings);
        let Some(gaps) = strings.and_then(|s| sweep_gaps(s, self.store.piano().plain_low.map(crate::curves::key))) else { return String::new() };
        let runs = |keys: &[opentuner_dsp::Key]| wording::runs(&keys.iter().map(|k| k.number() as u8).collect::<Vec<_>>());
        let mut text = String::new();
        if !gaps.worth_striking.is_empty() {
            text = format!(" Worth striking, because their neighbours don't settle them: {}.", runs(&gaps.worth_striking));
        }
        if !gaps.safe_to_skip.is_empty() {
            text = format!("{text} Safe to skip: {}.", runs(&gaps.safe_to_skip));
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
/// `12.0 cents flat`.
pub fn flat_or_sharp(cents: f64) -> String {
    match cents {
        c if c.abs() < 0.05 => "on pitch".into(),
        c => format!("{:.1} cents {}", c.abs(), if c < 0.0 { "flat" } else { "sharp" }),
    }
}
/// For the middle of a sentence, unless it starts with a key's name or a person's.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(a), Some(b)) if b.is_lowercase() => a.to_lowercase().chain([b]).chain(chars).collect(),
        _ => text.to_owned(),
    }
}
