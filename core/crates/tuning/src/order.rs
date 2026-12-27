//! Tuning orders: which key next, what to tune it from, and what to listen to. The orders and checks are the proven crate's.

use openpianotuner_dsp::Key;
use openpianotuner_math::{order as proven, tables};

use crate::choice::choices;
use crate::curve::{BeatPair, Curve};
use crate::keyboard::USUAL_BREAK;

// words-ok below: whose idea each is, for whoever reads the code
choices! {
    /// The order to tune the keys in.
    Order {
        /// No guide.
        Free: "free", "";
        /// Every key in turn.
        UpFromA0: "up", "CyberTuner, TuneLab, pianoscope";
        /// Plain strings up, then wound strings down.
        TenorThenBass: "tenor", "Verituner, PianoMeter";
        /// Stacked thirds and fourths.
        Thirds: "sanderson", "Sanderson and Baldassin";
        /// Each interval between two others.
        BeatWindows: "cerisano", "Cerisano 2015";
        /// The traditional circle.
        FourthsAndFifths: "roeder", "The traditional circle, as Roeder gives it";
    }
}

/// One step of an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The key to tune.
    pub key: Key,
    /// The key it is tuned from, always one that is done by then. `None`: the fork, or its own target.
    pub from: Option<Key>,
    /// What to do. `None` when there is nothing to say.
    pub hint: Option<Hint>,
    /// Intervals to listen to.
    pub checks: Vec<Check>,
}

/// How to set the key of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    /// To the fork, or to its own target.
    Fork,
    /// By an interval from a key that is done.
    From {
        /// The key that is done.
        key: Key,
        /// How many keys apart they are.
        apart: i32,
        /// The new key is above it.
        up: bool,
        /// What else to mind.
        mind: Option<Mind>,
    },
}

/// What to mind at a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mind {
    /// A cent wide as a 4:2 octave.
    Wide42,
    /// A cent wide as a 6:3 octave.
    Wide63,
    /// Check these two: a quarter of the error belongs to each of the last four fourths.
    ShareOut(Key, Key),
    /// No beat at all.
    NoBeat,
    /// From here the thirds speed up evenly.
    Even,
    /// Check these two, where the circle closes.
    Closes(Key, Key),
}

/// An interval to listen to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check {
    /// The interval.
    pub interval: BeatPair,
    /// One it must beat faster than, and one it must beat slower than.
    pub window: Option<(BeatPair, BeatPair)>,
}

/// Beats a second to expect from a [`Check`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpectedBeats {
    /// Of the interval itself.
    pub rate: f64,
    /// Of the slower and the faster one.
    pub window: Option<(f64, f64)>,
    /// The three really come in that order on this curve. When they don't, go by the rate alone.
    pub window_holds: bool,
}

impl Check {
    /// Rates on a curve, never negative.
    pub fn expected(&self, curve: &Curve) -> ExpectedBeats {
        let rate = curve.beats(self.interval).abs();
        let window = self
            .window
            .map(|(slower, faster)| (curve.beats(slower).abs(), curve.beats(faster).abs()));
        ExpectedBeats {
            rate,
            window,
            window_holds: window.is_some_and(|(slower, faster)| slower < rate && rate < faster),
        }
    }
}

impl Order {
    /// All 88 steps; none for [`Order::Free`]. The lowest plain string only matters to [`Order::TenorThenBass`].
    pub fn steps(self, lowest_plain: Option<Key>) -> Vec<Step> {
        if let Some((id, keys, from)) = self.tables() {
            return (0..keys.len())
                .filter_map(|i| {
                    let key = Key::new(keys[i].into())?;
                    let from = Key::new(from[i].into());
                    let hint = Some(self.hint(key, from));
                    Some(Step {
                        key,
                        from,
                        hint,
                        checks: checks(id, i),
                    })
                })
                .collect();
        }
        let plain = lowest_plain.map_or(USUAL_BREAK, Key::number).clamp(2, 52) as usize;
        let key_at = |i: usize| match self {
            Order::UpFromA0 => Key::new(proven::up(i) as i32),
            Order::TenorThenBass => Key::new(proven::tenor(i, plain) as i32),
            _ => None,
        };
        (0..Key::all().count())
            .filter_map(key_at)
            .map(|key| Step {
                key,
                from: None,
                hint: None,
                checks: Vec::new(),
            })
            .collect()
    }

    /// Number in the table of checks, the keys, and what each is tuned from.
    fn tables(self) -> Option<(u8, &'static [u8; 88], &'static [u8; 88])> {
        match self {
            Order::Thirds => Some((0, &tables::SANDERSON_KEYS, &tables::SANDERSON_FROM)),
            Order::BeatWindows => Some((1, &tables::CERISANO_KEYS, &tables::CERISANO_FROM)),
            Order::FourthsAndFifths => Some((2, &tables::ROEDER_KEYS, &tables::ROEDER_FROM)),
            _ => None,
        }
    }

    fn hint(self, key: Key, from: Option<Key>) -> Hint {
        let Some(from) = from else {
            return Hint::Fork;
        };
        let apart = key.number() - from.number();
        let pair = |low, high| Some((Key::new(low)?, Key::new(high)?));
        let mind = match (self, key.number()) {
            (Order::Thirds, 37) => Some(Mind::Wide42),
            (Order::Thirds, 25) => Some(Mind::Wide63),
            (Order::Thirds, 35) => pair(35, 39).map(|(g3, b3)| Mind::ShareOut(g3, b3)),
            (Order::BeatWindows, 37) => Some(Mind::NoBeat),
            (Order::BeatWindows, 41) => Some(Mind::Even),
            (Order::FourthsAndFifths, 47) => pair(42, 47).map(|(d4, g4)| Mind::Closes(d4, g4)),
            _ => None,
        };
        Hint::From {
            key: from,
            apart: apart.abs(),
            up: apart > 0,
            mind,
        }
    }
}

fn checks(order: u8, step: usize) -> Vec<Check> {
    tables::CHECKS
        .iter()
        .filter(|row| row[0] == order && usize::from(row[1]) == step)
        .filter_map(|row| {
            let slower = BeatPair::from_table(&row[2..6]);
            let faster = BeatPair::from_table(&row[10..14]);
            Some(Check {
                interval: BeatPair::from_table(&row[6..10])?,
                window: slower.zip(faster),
            })
        })
        .collect()
}
