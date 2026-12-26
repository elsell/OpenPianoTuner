//! Tuning orders: which key next, what to tune it from, and what to listen to. The orders and checks are the proven crate's.

use opentuner_dsp::Key;
use opentuner_math::{order as proven, tables};

use crate::choice::choices;
use crate::curve::{BeatPair, Curve};
use crate::keyboard::USUAL_BREAK;

choices! {
    /// The order to tune the keys in.
    Order {
        /// No guide.
        Free: "free", "My own order", "",
            "No guide. Strike any key.";
        /// Every key in turn.
        UpFromA0: "up", "A0 up to C8", "CyberTuner, TuneLab, pianoscope",
            "Every key in turn, with its unisons. Most pitch raise methods expect this order.";
        /// Plain strings up, then wound strings down.
        TenorThenBass: "tenor", "Tenor up, then bass down", "Verituner, PianoMeter",
            "From the lowest plain string up to C8, then from the top of the wound strings down to A0.";
        /// Stacked thirds and fourths.
        Thirds: "sanderson", "Temperament in thirds", "Sanderson and Baldassin",
            "Splits the octaves between A2 and A4 into thirds, then fills in with fourths. Any error shows up at the last step, where you share it out.";
        /// Each interval between two others.
        BeatWindows: "cerisano", "Beat windows", "Cerisano 2015",
            "Each new key must beat faster than one interval and slower than another, so every step is a yes or no.";
        /// The traditional circle.
        FourthsAndFifths: "roeder", "Fourths and fifths", "The traditional circle, as Roeder gives it",
            "Goes around by fourths and fifths from A3 and ends where it began.";
    }
}

/// One step of an order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The key to tune.
    pub key: Key,
    /// The key it is tuned from, always one that is done by then. `None`: the fork, or its own target.
    pub from: Option<Key>,
    /// What to do, in words. Empty when there is nothing to say.
    pub hint: String,
    /// Intervals to listen to.
    pub checks: Vec<Check>,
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
    /// Sets a temperament around the middle first, then works outward by octaves.
    pub fn has_temperament(self) -> bool {
        self.tables().is_some()
    }

    /// All 88 steps; none for [`Order::Free`]. The lowest plain string only matters to [`Order::TenorThenBass`].
    pub fn steps(self, lowest_plain: Option<Key>) -> Vec<Step> {
        if let Some((id, keys, from)) = self.tables() {
            return (0..keys.len())
                .filter_map(|i| {
                    let key = Key::new(keys[i].into())?;
                    let from = Key::new(from[i].into());
                    let hint = self.hint(key, from);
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
                hint: String::new(),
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

    fn hint(self, key: Key, from: Option<Key>) -> String {
        let Some(from) = from else {
            return "Set it to your fork, or to its target".to_owned();
        };
        let apart = key.number() - from.number();
        let interval = match apart.abs() {
            3 => "Minor third",
            4 => "Third",
            5 => "Fourth",
            7 => "Fifth",
            9 => "Sixth",
            _ => "Octave",
        };
        let direction = if apart > 0 { "up" } else { "down" };
        let note = match (self, key.number()) {
            (Order::Thirds, 37) => ", a cent wide as a 4:2 octave",
            (Order::Thirds, 25) => ", a cent wide as a 6:3 octave",
            (Order::Thirds, 35) => {
                ". Then check G3–B3: a quarter of its error belongs to each of the last four fourths"
            }
            (Order::BeatWindows, 37) => ", with no beat",
            (Order::BeatWindows, 41) => ". The thirds speed up evenly from here",
            (Order::FourthsAndFifths, 47) => ". Then check D4–G4, where the circle closes",
            _ => "",
        };
        format!("{interval} {direction} from {from}{note}")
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
