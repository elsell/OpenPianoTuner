//! Choosing between tuning methods, the pitch raise, and the steps of a tuning order.

use crate::generated::{Choice, MethodsState, Row, StepsState};
use crate::store::{Kind, Settings};
use crate::{Core, wording};
use opentuner_dsp::KEY_COUNT;
use opentuner_tuning::{BeatPair, Check, CurveMethod, KeyboardFit, Order, PassAdvice, RaiseCap, RaiseRule, Step, StringFit, Temperament, sweep_gaps};

/// Every curve on the strings the targets come from, for comparing them.
#[derive(Default)]
pub struct Compared {
    pub curves: Vec<(CurveMethod, [f64; KEY_COUNT])>,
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
fn pair(p: &BeatPair) -> String {
    format!("{} with {}", p.lower, p.upper)
}

impl Core {
    pub(crate) fn set_method(&mut self, change: impl FnOnce(&mut Settings), moves_targets: bool) {
        let before = self.store.settings.clone();
        change(&mut self.store.settings);
        if self.store.settings == before {
            return;
        }
        if moves_targets {
            // picking a curve only makes sense with targets that come from one
            self.store.settings.targets = "measured".into();
        }
        self.store.save_settings();
        if moves_targets {
            self.stop_following();
            self.tune.clear();
            self.sweep.forget_fits();
            self.targets_changed();
        } else {
            self.curves.plan_raise(&self.store);
            self.plan_steps();
        }
    }
    pub(crate) fn set_curve(&mut self, v: &str) {
        let Some(id) = known(CurveMethod::from_id(v), v) else { return };
        self.set_method(|s| s.curve = id, true);
    }
    pub(crate) fn set_temperament(&mut self, v: &str) {
        let Some(id) = known(Temperament::from_id(v), v) else { return };
        self.set_method(|s| s.temperament = id, true);
    }
    pub(crate) fn set_keyboard_fit(&mut self, v: &str) {
        let Some(id) = known(KeyboardFit::from_id(v), v) else { return };
        self.set_method(|s| s.keyboard_fit = id, true);
    }
    pub(crate) fn set_string_fit(&mut self, v: &str) {
        let Some(id) = known(StringFit::from_id(v), v) else { return };
        self.set_method(|s| s.string_fit = id, true);
    }
    pub(crate) fn set_raise(&mut self, v: &str) {
        let Some(id) = known(RaiseRule::from_id(v), v) else { return };
        self.set_method(|s| s.raise = id, false);
    }
    pub(crate) fn set_cap(&mut self, v: &str) {
        let Some(id) = known(RaiseCap::from_id(v), v) else { return };
        self.set_method(|s| s.cap = id, false);
    }
    pub(crate) fn set_order(&mut self, v: &str) {
        let Some(id) = known(Order::from_id(v), v) else { return };
        self.set_method(
            |s| {
                s.order = id;
                s.step = 0;
            },
            false,
        );
    }
    pub(crate) fn set_kind(&mut self, v: &str) {
        let kind = if v == "upright" { Kind::Upright } else { Kind::Grand };
        self.store.change_this_piano(|p| p.kind = kind);
        self.curves.plan_raise(&self.store);
    }
    pub(crate) fn reset_methods(&mut self) {
        self.set_method(usual, true);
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

    // ---- the Methods screen ----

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
            .filter_map(|m| Some((m, if m == used.method { used.first_partial } else { self.curves.compare(m)?.first_partial })))
            .collect();
        self.stale = true;
    }
    pub(crate) fn view_methods(&self, s: &mut MethodsState) {
        let set = &self.store.settings;
        let about = |m: CurveMethod| m.explanation().to_owned();
        let none = |text: &str| text.to_owned();
        s.curve = set.curve.clone();
        s.curve_options = choices!(CurveMethod, about);
        let n = self.curves.measured();
        let widest = (0..KEY_COUNT)
            .map(|i| {
                let at = |f: fn(f64, f64) -> f64, start| self.compared.curves.iter().map(|c| c.1[i]).fold(start, f);
                (at(f64::max, f64::NEG_INFINITY) - at(f64::min, f64::INFINITY), i)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|w| w.0.is_finite() && w.0 > 0.0);
        let from = if n == 0 { "No targets from this piano yet, so these are for a typical one.".into() } else { format!("From {}; the heavy line is in use.", wording::count(n, "measured key", "measured keys")) };
        let (asked, used) = (CurveMethod::from_id(&set.curve).unwrap_or_default(), self.curves.curve().method);
        let from = if asked == used { from } else { format!("{} can't be worked out for these strings, so the targets come from the {}. {from}", asked.title(), lower_first(used.title())) };
        s.curve_text = widest.map_or(from.clone(), |(apart, i)| format!("{from} The methods differ most at {}, by {apart:.0} cents.", wording::name(i as u8 + 1)));

        let temperament = Temperament::from_id(&set.temperament).unwrap_or_default();
        s.temperament = set.temperament.clone();
        s.temperament_options = choices!(Temperament, |_| none(""));
        s.temperament_text = if temperament == Temperament::Equal {
            "Every fifth the same size, so every key sounds alike.".into()
        } else {
            let notes = ["A", "A♯", "B", "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯"];
            let each: Vec<String> = notes.iter().zip(1u8..).map(|(name, n)| format!("{name} {}", wording::cents(temperament.offset(crate::curves::key(n))))).collect();
            format!("Cents from equal, on top of the curve: {}.", each.join(", "))
        };

        let rule = RaiseRule::from_id(&set.raise).unwrap_or_default();
        let order = Order::from_id(&set.order).unwrap_or_default();
        s.raise = set.raise.clone();
        s.raise_options = choices!(RaiseRule, |_| none(""));
        s.raise_on = rule != RaiseRule::Off;
        let state = match (&self.curves.raise, s.raise_on) {
            (Some(plan), _) => format!(" The before pass is {} in the middle. {}", flat_or_sharp(plan.median), PassAdvice::for_median(plan.median).text()),
            (None, true) => " It needs a before pass of this visit to work from.".into(),
            (None, false) => String::new(),
        };
        s.raise_text = format!("{}{state}", rule.explanation());
        s.cap = set.cap.clone();
        s.kind = if self.store.piano().kind == Kind::Upright { "upright".into() } else { "grand".into() };
        let made_for = rule.made_for().filter(|o| order != Order::Free && order != *o);
        s.has_raise_warning = made_for.is_some();
        s.raise_warning = made_for.map_or(String::new(), |o| format!("This pitch raise was made for the order \"{}\". In another order its amounts are off.", o.title()));

        s.order = set.order.clone();
        s.order_options = choices!(Order, |_| none(""));
        s.order_text = order.explanation().into();

        let keyboard = KeyboardFit::from_id(&set.keyboard_fit).unwrap_or_default();
        s.keyboard_fit = set.keyboard_fit.clone();
        s.keyboard_fit_options = choices!(KeyboardFit, |_| none(""));
        let locked = if self.curves.is_locked() { " The curve is locked, so this moves no target until you unlock it." } else { "" };
        s.keyboard_fit_text = format!("{}{locked}{}", keyboard.explanation(), self.compared.gaps);
        let string = StringFit::from_id(&set.string_fit).unwrap_or_default();
        s.string_fit = set.string_fit.clone();
        s.string_fit_options = choices!(StringFit, |_| none(""));
        s.string_fit_text = format!("{}{locked}", string.explanation());

        let raise = if s.raise_on { format!("pitch raise by {}", lower_first(rule.title())) } else { "no pitch raise".into() };
        let order = if order == Order::Free { "any order".into() } else { lower_first(order.title()) };
        let temper = if temperament == Temperament::Equal { "equal temperament" } else { temperament.title() };
        s.summary = format!("{}, {temper}, {raise}, {order}.", used.title());
        let mut plain = set.clone();
        usual(&mut plain);
        s.changed = plain != *set;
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

fn usual(s: &mut Settings) {
    let d = Settings::default();
    (s.curve, s.temperament, s.raise, s.cap) = (d.curve, d.temperament, d.raise, d.cap);
    (s.order, s.step, s.keyboard_fit, s.string_fit) = (d.order, d.step, d.keyboard_fit, d.string_fit);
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
