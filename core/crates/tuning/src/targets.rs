//! The targets a piano is tuned to, and the lock on them.

use opentuner_dsp::Key;
use opentuner_math as proven;

use crate::curve::{Curve, CurveContext, CurveMethod, curve};
use crate::keyboard::{KeyboardFit, KeyboardModel};
use crate::math::steps;
use crate::string::{Reading, StringFit, StringStiffness, measure};
use crate::temperament::Temperament;

/// Everything a curve depends on besides the method: the strikes, and how they are read. A lock keeps one of these whole.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Basis {
    /// The strikes.
    pub readings: Vec<Reading>,
    /// How a string's stiffness comes from its partials.
    pub string_fit: StringFit,
    /// How stiffness is filled in over the keyboard.
    pub keyboard_fit: KeyboardFit,
    /// Lowest plain string, if the tuner gave it.
    pub lowest_plain: Option<Key>,
}

impl Basis {
    /// Stiffness of the keys struck.
    pub fn strings(&self) -> Vec<StringStiffness> {
        measure(&self.readings, self.string_fit)
    }

    /// Stiffness of the whole keyboard.
    pub fn model(&self) -> KeyboardModel {
        self.keyboard_fit.fit(&self.strings(), self.lowest_plain)
    }
}

/// The targets, kept ready.
///
/// While locked, nothing measured afterwards moves them. The lock keeps the strikes themselves and not only the stiffness,
/// because some curves also listen to the partials; another method or temperament is worked out from the strikes as they were
/// at the lock, and going back gives the same targets again. Only the reference pitch, which the tuner sets on purpose, still
/// counts. For the default curve the lock on the targets is the proven crate's.
#[derive(Clone)]
pub struct Targets {
    a4: f64,
    method: CurveMethod,
    temperament: Temperament,
    live: Basis,
    kept: Option<Basis>,
    model: KeyboardModel,
    /// The default curve's targets and the lock on them.
    proven: proven::targets::Targets,
    curve: Curve,
}

impl std::fmt::Debug for Targets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Targets")
            .field("is_locked", &self.is_locked())
            .field("basis", self.basis())
            .field("curve", &self.curve)
            .finish_non_exhaustive()
    }
}

impl Targets {
    /// Targets from the strikes so far, unlocked, on the default curve in equal temperament.
    pub fn new(a4: f64, basis: Basis) -> Targets {
        let model = basis.model();
        let method = CurveMethod::default();
        let curve = curve(method, &model, &CurveContext::new(a4, &basis.readings));
        Targets {
            a4,
            method,
            temperament: Temperament::default(),
            live: basis,
            kept: None,
            proven: proven::targets::Targets::new(&stiffness(&model)),
            model,
            curve,
        }
    }

    /// Sets the pitch of A4.
    pub fn set_reference(&mut self, a4: f64) {
        self.a4 = a4;
        self.work_out();
    }

    /// Picks another curve.
    pub fn set_method(&mut self, method: CurveMethod) {
        self.method = method;
        self.work_out();
    }

    /// Picks another temperament.
    pub fn set_temperament(&mut self, temperament: Temperament) {
        self.temperament = temperament;
        self.curve = self.curve.with_temperament(temperament);
        self.use_proven();
    }

    /// Reads the strikes another way: the ones kept by the lock, and the live ones.
    pub fn set_fits(&mut self, string: StringFit, keyboard: KeyboardFit) {
        for basis in self.kept.iter_mut().chain([&mut self.live]) {
            (basis.string_fit, basis.keyboard_fit) = (string, keyboard);
        }
        self.read_strings();
    }

    /// New strikes. While unlocked they move the targets, so call it at the start of a visit or after a sweep and not after
    /// every strike.
    pub fn measure(&mut self, readings: Vec<Reading>, lowest_plain: Option<Key>) {
        self.live.readings = readings;
        self.live.lowest_plain = lowest_plain;
        if self.kept.is_none() {
            self.read_strings();
        } else {
            self.proven.measure(&stiffness(&self.live.model()));
        }
    }

    /// Holds the targets where they are.
    pub fn lock(&mut self) {
        if self.kept.is_none() {
            self.kept = Some(self.live.clone());
            self.proven.lock();
        }
    }

    /// Puts a saved lock back.
    pub fn restore_lock(&mut self, kept: Basis) {
        self.kept = Some(kept);
        self.proven.lock();
        self.read_strings();
    }

    /// Lets the targets follow the strikes again.
    pub fn unlock(&mut self) {
        if self.kept.take().is_some() {
            self.proven.unlock();
            self.read_strings();
        }
    }

    /// Whether the targets are held.
    pub fn is_locked(&self) -> bool {
        self.kept.is_some()
    }

    /// What the lock keeps, to save it.
    pub fn locked(&self) -> Option<&Basis> {
        self.kept.as_ref()
    }

    /// What the targets are worked out from now: what the lock keeps, or the live strikes.
    pub fn basis(&self) -> &Basis {
        self.kept.as_ref().unwrap_or(&self.live)
    }

    /// Stiffness of the keyboard behind the targets.
    pub fn model(&self) -> &KeyboardModel {
        &self.model
    }

    /// The targets.
    pub fn curve(&self) -> &Curve {
        &self.curve
    }

    /// Another curve on the same strikes and temperament, to compare.
    pub fn compare(&self, method: CurveMethod) -> Curve {
        let context = CurveContext::new(self.a4, &self.basis().readings);
        curve(method, &self.model, &context).with_temperament(self.temperament)
    }

    fn read_strings(&mut self) {
        self.model = self.basis().model();
        if self.kept.is_some() {
            self.proven.kept = stiffness(&self.model);
        } else {
            self.proven.measure(&stiffness(&self.model));
        }
        self.work_out();
    }

    fn work_out(&mut self) {
        self.curve = self.compare(self.method);
        self.use_proven();
    }

    fn use_proven(&mut self) {
        self.proven.set_temperament(self.temperament as usize);
        // on two smooth lines the default curve is nothing but the proven targets
        if self.method == CurveMethod::OctaveBlend
            && self.model.strings.is_none()
            && let Some(cents) = self.proven.cents()
        {
            self.curve.cents = steps::all_from_cents(&cents);
        }
    }
}

fn stiffness(model: &KeyboardModel) -> [u64; proven::KEYS] {
    model.all().map(steps::stiffness)
}
