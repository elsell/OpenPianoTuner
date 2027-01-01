//! The targets a piano is being tuned to, and the lock on them.

use crate::curve::temper;
use crate::KEYS;

/// How many curves the app offers.
pub const CURVES: usize = 9;

/// Everything worked out from one set of readings: each string's inharmonicity and all the curves (None where one was refused).
#[derive(Clone, Copy)]
pub struct Plan {
    pub b: [u64; KEYS],
    pub curves: [Option<[i64; KEYS]>; CURVES],
}

/// A lock keeps the finished numbers of every curve, not the readings they came from. So nothing measured, dropped or worked out
/// again afterwards can move a locked target, whichever curve is in use, and going back to a curve gives its targets back.
#[derive(Clone, Copy)]
pub struct Targets {
    pub live: Plan,
    pub locked: bool,
    pub kept: Plan,
    pub curve: usize,
    pub temperament: usize,
}

impl Targets {
    pub fn new(p: &Plan) -> Targets {
        Targets { live: *p, locked: false, kept: *p, curve: 0, temperament: 0 }
    }
    /// New readings of the strings.
    pub fn measure(&mut self, p: &Plan) {
        self.live = *p;
    }
    /// Locks what is there now. On a locked piano this does nothing: unlock first.
    pub fn lock(&mut self) {
        if !self.locked {
            self.kept = self.live;
            self.locked = true;
        }
    }
    pub fn unlock(&mut self) {
        self.locked = false;
    }
    pub fn set_curve(&mut self, id: usize) {
        self.curve = id;
    }
    pub fn set_temperament(&mut self, id: usize) {
        self.temperament = id;
    }
    /// The inharmonicity to read strings with now.
    pub fn stiffness(&self) -> [u64; KEYS] {
        if self.locked { self.kept.b } else { self.live.b }
    }
    /// The targets now, in cents from equal temperament. Lean: `locked_targets_fixed`, `targets_spec`.
    pub fn cents(&self) -> Option<[i64; KEYS]> {
        if self.curve >= CURVES {
            return None;
        }
        let x = if self.locked { self.kept.curves[self.curve] } else { self.live.curves[self.curve] };
        match x {
            Some(x) => if crate::raise::in_range(&x) { Some(temper(&x, self.temperament)) } else { None },
            None => None,
        }
    }
}

/// How far a string is from its target, in cents: where its fundamental is, less where it should be. Lean: `off_target_spec`.
pub fn off_target(f: u64, k: u64, a4: u64, n: usize, b: u64, target: i64) -> i64 {
    crate::curve::fundamental_cents(f, k, a4, n, b) - target
}
