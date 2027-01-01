//! Open Piano Tuner's tuning methods: from the partials of each strike to where every string should be.
//!
//! 1. [`read_partials`] finds the partials of an accepted strike. Its [`Reading`] is what to save; everything else is worked
//!    out from readings.
//! 2. [`measure`] and [`KeyboardFit::fit`] give the stiffness of every string from them.
//! 3. A [`Basis`] gives any [`Curve`] on those strings. [`Basis::plan`] is what a lock saves.
//! 4. [`Curve::to_engine`] is what the audio engine takes, and [`Curve::beats`] the beats to expect from an interval.
//!
//! [`raise()`] plans a pitch raise, [`Order::steps`] gives a tuning order with its checks, [`octave::hear`] listens to two keys
//! an octave apart, and [`last_tuning`] works out how the piano was probably tuned before.
//!
//! Curves, temperaments, pitch raises, orders, beats and offsets from target come from `openpianotuner-math`, whose
//! arithmetic is proven. The rest is ordinary floating point. Cents are from equal temperament unless said otherwise. No input or
//! output, no clock, no threads.

mod choice;
mod curve;
mod keyboard;
mod last_tuning;
mod math;
pub mod octave;
mod order;
mod raise;
mod string;
mod temperament;

pub use curve::{Basis, BeatPair, Curve, CurveMethod, with_newer_curves};
pub use keyboard::{KeyboardFit, KeyboardModel, SweepGaps, sweep_gaps};
pub use last_tuning::{
    Air, LastTuning, LastTuningError, MovedString, PastStretch, PastTemperament, SweptKey,
    TemperamentFamily, last_tuning,
};
pub use math::PerKey;
pub use openpianotuner_dsp::{KEY_COUNT, Key};
pub use openpianotuner_math::targets::Plan;
pub use order::{Check, ExpectedBeats, Hint, Mind, Order, Step};
pub use raise::{PassAdvice, PianoKind, RaiseCap, RaiseOptions, RaisePlan, RaiseRule, raise};
pub use string::{
    Partial, Reading, StringFit, StringStiffness, TopReading, measure, read_partials, read_top,
};
pub use temperament::Temperament;
