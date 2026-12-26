//! OpenTuner's tuning methods: from the partials of each strike to where every string should be.
//!
//! 1. [`read_partials`] finds the partials of an accepted strike. Its [`Reading`] is what to save; everything else is worked
//!    out from readings.
//! 2. [`Targets`] holds the readings, the chosen methods and the lock, and keeps the [`Curve`] ready.
//! 3. [`Curve::to_engine`] is what the audio engine takes, and [`Curve::beats`] the beats to expect from an interval.
//!
//! [`raise()`] plans a pitch raise, [`Order::steps`] gives a tuning order with its checks, [`octave::hear`] listens to two keys
//! an octave apart, and [`last_tuning`] works out how the piano was probably tuned before.
//!
//! The default curve, the temperaments, four pitch raise rules and all caps, the orders, interval widths and offsets from target
//! come from `opentuner-math`, whose arithmetic is proven; the rest is ordinary floating point, compared with the prototype it was
//! ported from (`tests/differential.rs`). Cents are from equal temperament unless said otherwise. No input or output, no clock,
//! no threads.

mod choice;
mod curve;
mod keyboard;
mod last_tuning;
mod math;
pub mod octave;
mod order;
mod raise;
mod string;
mod targets;
mod temperament;

pub use curve::{BeatPair, Curve, CurveContext, CurveMethod, HeardPartials, curve};
pub use keyboard::{KeyboardFit, KeyboardModel, SweepGaps, sweep_gaps};
pub use last_tuning::{
    Air, LastTuning, LastTuningError, MovedString, PastStretch, PastTemperament, SweptKey,
    TemperamentFamily, last_tuning,
};
pub use math::PerKey;
pub use opentuner_dsp::{KEY_COUNT, Key};
pub use order::{Check, ExpectedBeats, Order, Step};
pub use raise::{PassAdvice, PianoKind, RaiseCap, RaiseOptions, RaisePlan, RaiseRule, raise};
pub use string::{
    Partial, Reading, StringFit, StringStiffness, TopReading, measure, read_partials, read_top,
};
pub use targets::{Basis, Targets};
pub use temperament::Temperament;
