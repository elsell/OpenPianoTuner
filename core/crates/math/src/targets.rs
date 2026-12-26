//! The targets a piano is being tuned to, and the lock on them.

use crate::curve::{blend, temper};
use crate::KEYS;

/// Everything the targets depend on. A lock keeps its own copy of the strings' inharmonicity, so nothing measured, dropped or
/// re-read afterwards can move a locked target, and going back to a method always gives that method's targets back.
#[derive(Clone, Copy)]
pub struct Targets {
    pub live: [u64; KEYS],
    pub locked: bool,
    pub kept: [u64; KEYS],
    pub temperament: usize,
}

impl Targets {
    pub fn new(b: &[u64; KEYS]) -> Targets {
        Targets { live: *b, locked: false, kept: *b, temperament: 0 }
    }
    /// New readings of the strings.
    pub fn measure(&mut self, b: &[u64; KEYS]) {
        self.live = *b;
    }
    pub fn lock(&mut self) {
        self.kept = self.live;
        self.locked = true;
    }
    pub fn unlock(&mut self) {
        self.locked = false;
    }
    pub fn set_temperament(&mut self, id: usize) {
        self.temperament = id;
    }
    /// The targets now, in cents from equal temperament. Lean: `locked_targets_fixed`.
    pub fn cents(&self) -> Option<[i64; KEYS]> {
        let x = if self.locked { blend(&self.kept) } else { blend(&self.live) };
        match x {
            Some(x) => Some(temper(&x, self.temperament)),
            None => None,
        }
    }
}

/// How far a string is from its target, in cents: where its fundamental is, less where it should be. Lean: `off_target_spec`.
pub fn off_target(f: u64, k: u64, a4: u64, n: usize, b: u64, target: i64) -> i64 {
    crate::curve::fundamental_cents(f, k, a4, n, b) - target
}
