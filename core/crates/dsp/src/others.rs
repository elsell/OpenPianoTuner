//! Hears another sound over a ringing string: a hum, a voice, music, something that falls.
//!
//! Where a string's partials are is known once it was read: each a little sharp of a whole multiple, by an amount that only
//! that string has. They can only fade, and a pin takes them all along by the same number of cents. Whatever else sounds
//! leaves signs: power beside the partials, partials that come up again or go different ways, some that go where a voice's
//! would. No sign is sure by itself. Which of them together mean another sound was learned from free recordings of pianos
//! with and without hums, speech, instruments and rooms over them, and with pins being turned.

use std::collections::VecDeque;
use std::sync::LazyLock;

use crate::math::db;
use crate::spectrum::Workspace;
use crate::trees::Trees;

/// Signs looked at.
pub(crate) const SIGNS: usize = 18;
/// Log odds above which another sound is there, and below which it has gone.
const THERE: f64 = -0.5;
const GONE: f64 = -1.5;
/// Where they start, and how much one look moves them.
const START: f64 = -4.0;
const EACH: f64 = 0.35;
/// Seconds it has to be gone.
const GONE_FOR: f64 = 0.25;
/// Looks at the sound beside the string that are remembered.
const LOOKS: usize = 40;
/// The sound looked at, in Hz.
const LOWEST: f64 = 70.0;
const HIGHEST: f64 = 5000.0;
/// Half the width of a partial in the spectrum, in steps of one over the length of the sound.
const HALF_WIDTH: f64 = 2.2;

static TREES: LazyLock<Trees> = LazyLock::new(Trees::for_other_sounds);

/// Power on the string's partials, beside them, and of the strongest beside them, in dB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beside {
    pub own: f64,
    pub other: f64,
    pub top: f64,
}

/// Listens for another sound over one string.
#[derive(Clone, Debug)]
pub(crate) struct Watch {
    work: Workspace,
    /// What was there before the strike.
    before: Option<Beside>,
    beside: VecDeque<Beside>,
    odds: f64,
    /// Seconds it has been there, and seconds since it seems to have gone.
    there: Option<f64>,
    gone: f64,
}

impl Watch {
    pub fn new() -> Watch {
        Watch {
            work: Workspace::default(),
            before: None,
            beside: VecDeque::new(),
            odds: START,
            there: None,
            gone: 0.0,
        }
    }

    /// The string was struck; `sound` ended just before, and its partials are at `places` (Hz).
    pub fn strike(&mut self, sound: &[f32], sample_rate: f64, places: &[f64]) {
        self.beside.clear();
        (self.odds, self.there, self.gone) = (START, None, 0.0);
        self.before = (sound.len() >= 256).then(|| self.look(sound, sample_rate, places));
    }

    /// Seconds that another sound has been there, if it is.
    pub fn there(&self) -> Option<f64> {
        self.there
    }

    /// The power on and beside the partials in a stretch of sound.
    pub fn look(&mut self, sound: &[f32], sample_rate: f64, places: &[f64]) -> Beside {
        let size = sound.len().next_power_of_two();
        let power = self.work.spectrum(sound, 0, sound.len(), size);
        let bin = sample_rate / size as f64;
        let half = HALF_WIDTH * size as f64 / sound.len() as f64;
        let mut own = vec![false; power.len()];
        for f in places {
            let from = ((f / bin - half).max(0.0) as usize).min(own.len());
            let to = ((f / bin + half) as usize + 1).min(own.len());
            own[from..to].fill(true);
        }
        let (mut on, mut off, mut top) = (0.0, 0.0, 0.0f64);
        for i in (LOWEST / bin) as usize..((HIGHEST / bin) as usize).min(power.len()) {
            if own[i] {
                on += power[i];
            } else {
                off += power[i];
                top = top.max(power[i]);
            }
        }
        Beside { own: db(on), other: db(off), top: db(top) }
    }

    /// Takes in one look: the signs the partials give, the sound beside them, seconds since the strike and since the last look.
    pub fn step(&mut self, partials: [f64; 10], now: Beside, age: f64, faded: f64, seconds: f64) {
        self.beside.push_back(now);
        if self.beside.len() > LOOKS {
            self.beside.pop_front();
        }
        let least = self.beside.iter().map(|b| b.other).fold(f64::INFINITY, f64::min);
        let before = self.before.unwrap_or(now);
        let mut signs = [0.0; SIGNS];
        signs[..10].copy_from_slice(&partials);
        signs[10..].copy_from_slice(&[
            (now.other - before.other).clamp(-30.0, 60.0),
            (now.top - before.top).clamp(-30.0, 60.0),
            (now.own - before.other).clamp(-30.0, 90.0),
            age,
            now.own - now.other,
            now.other - least,
            now.own - now.top,
            faded,
        ]);
        self.odds += EACH * (TREES.log_odds(&signs) - self.odds);
        self.there = match self.there {
            Some(there) => {
                self.gone = if self.odds < GONE { self.gone + seconds } else { 0.0 };
                (self.gone < GONE_FOR).then_some(there + seconds)
            }
            None => {
                self.gone = 0.0;
                (self.odds > THERE).then_some(0.0)
            }
        };
    }
}
