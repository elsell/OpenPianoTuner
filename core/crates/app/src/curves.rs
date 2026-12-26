//! Where every key should be: the tuning curve in force, the one the strikes so far would give, and the pitch raise on top.

use crate::generated::Tone;
use crate::store::{Store, Strike};
use opentuner_dsp::{CentsReference, KEY_COUNT, Key, Tuning, cents};
use opentuner_tuning as tuning;
use tuning::{Basis, Curve, CurveMethod, KeyboardFit, KeyboardModel, RaiseCap, RaiseOptions, RaisePlan, RaiseRule, Reading, StringFit, StringStiffness, Temperament};

/// Within this many cents of its target a key is in tune, and within the second it is close.
pub const IN_TUNE: f64 = 1.5;
pub const CLOSE: f64 = 5.0;

pub fn tone(cents: f64) -> Tone {
    match cents.abs() {
        c if c <= IN_TUNE => Tone::Good,
        c if c <= CLOSE => Tone::Near,
        _ => Tone::Off,
    }
}
pub fn key(n: u8) -> Key {
    Key::new(i32::from(n.clamp(1, 88))).expect("on the keyboard")
}
/// Stiffness and curve as the strikes so far give them, for the sweep's charts.
pub struct Live {
    pub strings: Vec<StringStiffness>,
    pub model: KeyboardModel,
    pub basis: Basis,
    pub curve: Curve,
}

pub struct Curves {
    /// What the targets rest on: the strings measured up to this visit, or a locked curve.
    basis: Basis,
    curve: Curve,
    /// The lowest plain string of it, and how many keys it was measured on.
    lowest_plain: Option<Key>,
    measured: usize,
    /// What the targets were last worked out from.
    from: String,
    /// The targets as the engine wants them, by whichever table or curve is chosen.
    engine: Tuning,
    live: Option<Live>,
    /// The store's revision `live` belongs to.
    live_from: (u64, String),
    pub raise: Option<RaisePlan>,
    /// Goes up whenever a target moves.
    pub revision: u64,
}

impl Default for Curves {
    fn default() -> Self {
        let basis = Basis::new(&KeyboardModel::default(), &[]);
        let curve = basis.curve(CurveMethod::default(), Temperament::default(), 440.0);
        Curves { basis, curve, lowest_plain: None, measured: 0, from: String::new(), engine: Tuning::equal(440.0), live: None, live_from: (0, String::new()), raise: None, revision: 0 }
    }
}

/// The chosen methods, read from the settings' ids.
fn methods(s: &Store) -> (CurveMethod, Temperament, StringFit, KeyboardFit) {
    let s = &s.settings;
    (
        CurveMethod::from_id(&s.curve).unwrap_or_default(),
        Temperament::from_id(&s.temperament).unwrap_or_default(),
        StringFit::from_id(&s.string_fit).unwrap_or_default(),
        KeyboardFit::from_id(&s.keyboard_fit).unwrap_or_default(),
    )
}
/// The partial a key's reading is given for: phone microphones are weak in the low bass.
pub fn reported_partial(n: u8) -> f64 {
    match n {
        28.. => 1.0,
        16.. => 2.0,
        _ => 4.0,
    }
}
/// A key's place in the fixed stretch tables, in cents.
fn table(name: &str, n: usize) -> f64 {
    let strength = match name {
        "light" => 1.0,
        "medium" => 2.0,
        _ => 0.0,
    };
    let d = (n as f64 - 48.0) / 39.0;
    strength * if d > 0.0 { 12.0 * d * d } else { -8.0 * d * d }
}
fn readings<'a>(strikes: impl Iterator<Item = &'a Strike>) -> Vec<Reading> {
    strikes.filter_map(|s| s.string.as_ref()?.reading(s.key)).collect()
}

impl Curves {
    /// Works the targets out again if anything they rest on changed.
    pub fn update(&mut self, store: &Store) {
        let piano = store.piano();
        let visit = store.visit();
        let set = &store.settings;
        let lock = piano.lock.as_ref().map_or("", |l| &l.id);
        let (method, temperament, string_fit, keyboard_fit) = methods(store);
        let counted = |s: &&Strike| s.at <= visit.targets_from;
        let n = if lock.is_empty() { store.strikes_of(piano).filter(counted).count() } else { 0 };
        let from = format!("{}|{}|{}|{lock}|{n}|{}|{:?}|{}|{method:?}|{temperament:?}|{string_fit:?}|{keyboard_fit:?}", piano.id, visit.id, visit.targets_from, set.a4, piano.plain_low, set.targets);
        if from == self.from {
            return;
        }
        self.from = from;
        self.revision += 1;
        let locked = piano.lock.as_ref().and_then(|l| Some((l, store.kept(&l.id)?)));
        if let Some((lock, kept, plan)) = locked.and_then(|(l, k)| Some((l, k, k.plan()?))) {
            self.basis = Basis::Locked(Box::new(plan));
            (self.lowest_plain, self.measured) = (kept.lowest_plain.map(key), lock.keys);
        } else {
            let readings = readings(store.strikes_of(piano).filter(counted));
            let model = keyboard_fit.fit(&tuning::measure(&readings, string_fit), piano.plain_low.map(key));
            self.basis = Basis::new(&model, &readings);
            (self.lowest_plain, self.measured) = (model.lowest_plain, model.measured);
        }
        self.curve = self.basis.curve(method, temperament, set.a4);
        self.engine = if set.targets == "measured" {
            self.curve.to_engine()
        } else {
            Tuning { a4: set.a4, stretch_cents: std::array::from_fn(|i| table(&set.targets, i)), inharmonicity: [None; KEY_COUNT], reference: CentsReference::ReportedPartial }
        };
    }

    /// The fit to every strike so far. Takes some milliseconds after a new strike.
    pub fn live(&mut self, store: &Store) -> &Live {
        let piano = store.piano();
        let (method, temperament, string_fit, keyboard_fit) = methods(store);
        let from = (store.revision, format!("{}|{:?}|{}|{method:?}|{temperament:?}|{string_fit:?}|{keyboard_fit:?}", piano.id, piano.plain_low, store.settings.a4));
        if self.live.is_none() || self.live_from != from {
            let readings = readings(store.strikes_of(piano));
            let strings = tuning::measure(&readings, string_fit);
            let model = keyboard_fit.fit(&strings, piano.plain_low.map(key));
            // a slow method's place is held by the usual one until the curve is locked
            let method = if method.is_slow() { CurveMethod::default() } else { method };
            let basis = Basis::new(&model, &readings);
            let curve = basis.curve(method, temperament, store.settings.a4);
            self.live = Some(Live { strings, model, basis, curve });
            self.live_from = from;
        }
        self.live.as_ref().expect("just made")
    }
    pub fn latest_live(&self) -> Option<&Live> {
        self.live.as_ref()
    }
    pub fn live_is_current(&self, store: &Store) -> bool {
        self.live.is_some() && self.live_from.0 == store.revision
    }

    pub fn engine(&self) -> &Tuning {
        &self.engine
    }
    /// The targets. Their method is the usual one where the chosen one can't be worked out for these strings.
    pub fn curve(&self) -> &Curve {
        &self.curve
    }
    pub fn is_locked(&self) -> bool {
        matches!(self.basis, Basis::Locked(_))
    }
    /// The targets another method would give; None where it can't be worked out for these strings.
    pub fn compare(&self, method: CurveMethod) -> Option<Curve> {
        Some(self.basis.curve(method, self.curve.temperament, self.curve.a4)).filter(|c| c.method == method)
    }
    /// The lowest plain string: as the tuner gave it, or as found.
    pub fn lowest_plain(&self, store: &Store) -> Option<Key> {
        store.piano().plain_low.map(key).or(self.lowest_plain)
    }
    /// How many keys the targets rest on.
    pub fn measured(&self) -> usize {
        self.measured
    }
    fn is_measured(&self) -> bool {
        self.engine.reference == CentsReference::NominalFundamental
    }
    /// The curve to draw: where each key's first partial should be, in cents from equal temperament.
    pub fn drawn(&self) -> [f64; KEY_COUNT] {
        if self.is_measured() { self.curve().first_partial } else { self.engine.stretch_cents }
    }
    /// Where a partial of a key belongs when the key is on target, in Hz.
    pub fn partial(&self, k: Key, number: u32) -> f64 {
        if self.is_measured() {
            return self.curve().partial_frequency(k, number);
        }
        // tables say where the partial a key is reported on belongs, and a typical string gives the others
        let b = opentuner_dsp::typical_inharmonicity(f64::from(k.number()));
        let above = |p: f64| p * (1.0 + b * p * p).sqrt();
        let reported = reported_partial(k.number() as u8);
        self.engine.target(k) * reported * above(f64::from(number)) / above(reported)
    }
    /// Cents a saved strike is from the targets now in force.
    pub fn off(&self, s: &Strike) -> f64 {
        if s.frequency <= 0.0 || s.partial == 0 {
            return s.cents;
        }
        let k = key(s.key);
        if self.is_measured() {
            return self.curve().off_target(k, u32::from(s.partial), s.frequency);
        }
        cents(s.frequency, self.partial(k, u32::from(s.partial)))
    }
    /// In tune, close or off, counting a wide unison as not in tune.
    pub fn strike_tone(&self, s: &Strike) -> Tone {
        match tone(self.off(s)) {
            Tone::Good if s.beat_depth >= 2.0 || s.apart > 0.0 => Tone::Near,
            t => t,
        }
    }

    /// How far past its target to pull each key, from how far off the before pass found it.
    pub fn plan_raise(&mut self, store: &Store) {
        let rule = RaiseRule::from_id(&store.settings.raise).unwrap_or_default();
        self.raise = None;
        if rule == RaiseRule::Off {
            return;
        }
        let mut offsets = [None; KEY_COUNT];
        let mut tuned = [false; KEY_COUNT];
        for (k, strikes) in store.by_key(&store.visit().id) {
            let Some(before) = strikes.before else { continue };
            let was = self.off(before);
            offsets[usize::from(k) - 1] = Some(was);
            tuned[usize::from(k) - 1] = strikes.list.iter().any(|s| s.at > before.at && s.pass != crate::store::Pass::Before && (self.off(s) - was).abs() > 2.0);
        }
        let options = RaiseOptions {
            lowest_plain: self.lowest_plain(store),
            piano: match store.piano().kind {
                crate::store::Kind::Grand => tuning::PianoKind::Grand,
                crate::store::Kind::Upright => tuning::PianoKind::Upright,
            },
            cap: RaiseCap::from_id(&store.settings.cap).unwrap_or_default(),
            tuned,
        };
        self.raise = tuning::raise(rule, &offsets, &options);
    }
    /// How far past the target to aim now.
    pub fn aim(&self, n: u8) -> f64 {
        self.raise.as_ref().map_or(0.0, |r| r.over[usize::from(n) - 1])
    }
}
