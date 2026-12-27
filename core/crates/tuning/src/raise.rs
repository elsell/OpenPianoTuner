//! Pitch raise: how far past its target to pull each string, so that it lands there once the rest of the piano is up.
//!
//! The proven crate works out every rule; for the bridge model, from how `opentuner-find` says the bridge gives.

use opentuner_dsp::{KEY_COUNT, Key};
use opentuner_find::bridge;
use opentuner_math::raise as proven;

use crate::choice::choices;
use crate::keyboard::USUAL_BREAK;
use crate::math::{PerKey, median, steps};
use crate::order::Order;

choices! {
    /// How to work out the pull past the target.
    RaiseRule {
        /// No pitch raise.
        Off: "off", "Off", "",
            "Tune straight to the target. Fine for a piano within about 10 cents of pitch.";
        /// Percent of the mean of the six keys below.
        SixKeysBelow: "reyburn", "Six keys below", "Reyburn (CyberTuner patent)",
            "Averages how flat the six keys below were, and aims past by a share of that: about 12% in the bass, up to 38% in the treble.";
        /// Percent of a fading mean.
        LastSeven: "tunelab", "Last seven keys", "TuneLab manual, classic mode",
            "The same idea, but this key counts too and the nearest count most. It follows sooner where a piano is flat in patches.";
        /// Percent of the key's own offset.
        OwnFlatness: "verituner", "Its own flatness", "Verituner guide",
            "Goes by this key alone: 10% of how flat it was on wound strings, 30% on plain ones, 36% from F5 up. One bad reading goes straight into the target.";
        /// A share of one key's offset for the next eight.
        EveryEighth: "sat", "Every eighth key", "Accu-Tuner manual",
            "One key's flatness serves for it and the next seven: a quarter of it, or a third just above the break. Coarse, as it misses how those keys differ.";
        /// How the soundboard gives.
        BridgeModel: "matrix", "Bridge model", "Hinrichsen and Wick 2016",
            "Works out how far the strings still to come will press the bridge down, so it aims less far past. Calculated from typical pianos, not measured on yours.";
    }
}

impl RaiseRule {
    /// The tuning order the rule was made for; `None` when any will do.
    pub fn made_for(self) -> Option<Order> {
        match self {
            RaiseRule::SixKeysBelow | RaiseRule::LastSeven | RaiseRule::EveryEighth => {
                Some(Order::UpFromA0)
            }
            RaiseRule::OwnFlatness => Some(Order::TenorThenBass),
            RaiseRule::Off | RaiseRule::BridgeModel => None,
        }
    }

    /// How to tune with it, since each rule counts on what is already done.
    pub fn tune(self) -> Option<&'static str> {
        Some(match self.made_for() {
            Some(Order::UpFromA0) => "from A0 up to C8, unisons as you go",
            Some(_) => "from the tenor up to C8, then the bass downward",
            None if self == RaiseRule::Off => return None,
            None => "in any order",
        })
    }

    /// Number of the rule in the proven crate.
    fn proven_id(self) -> Option<u8> {
        match self {
            RaiseRule::SixKeysBelow => Some(1),
            RaiseRule::LastSeven => Some(2),
            RaiseRule::OwnFlatness => Some(3),
            RaiseRule::EveryEighth => Some(4),
            RaiseRule::Off | RaiseRule::BridgeModel => None,
        }
    }
}

choices! {
    /// The most any string is pulled past its target.
    RaiseCap {
        /// 20 and 35 cents.
        Usual: "usual", "Usual", "pianoscope",
            "Never more than 20 cents past the target on wound strings, or 35 on plain ones.";
        /// 10 and 20 cents.
        Gentle: "gentle", "Gentle", "",
            "Never more than 10 cents past the target on wound strings, or 20 on plain ones. For old or rusty strings.";
    }
}

impl RaiseCap {
    /// Cents past the target for wound and for plain strings.
    pub fn cents(self) -> (f64, f64) {
        match self {
            RaiseCap::Usual => (20.0, 35.0),
            RaiseCap::Gentle => (10.0, 20.0),
        }
    }
}

/// The shape of the bridges, for [`RaiseRule::BridgeModel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PianoKind {
    /// A grand.
    #[default]
    Grand,
    /// An upright.
    Upright,
}

/// What the rules need to know besides how flat the piano is.
#[derive(Clone, Debug, PartialEq)]
pub struct RaiseOptions {
    /// Lowest plain string, where known.
    pub lowest_plain: Option<Key>,
    /// Grand or upright.
    pub piano: PianoKind,
    /// The most to pull past the target.
    pub cap: RaiseCap,
    /// Keys already tuned. Only the bridge model asks: they no longer pull the others down.
    pub tuned: PerKey<bool>,
}

impl Default for RaiseOptions {
    fn default() -> Self {
        RaiseOptions {
            lowest_plain: None,
            piano: PianoKind::default(),
            cap: RaiseCap::default(),
            tuned: [false; KEY_COUNT],
        }
    }
}

/// A pitch raise worked out for the whole piano.
#[derive(Clone, Debug, PartialEq)]
pub struct RaisePlan {
    /// The rule used.
    pub rule: RaiseRule,
    /// Cents to add to each target. Never past the cap.
    pub over: PerKey<f64>,
    /// Keys the cap held back.
    pub capped: PerKey<bool>,
    /// Offsets before tuning, with keys nobody measured filled in from their neighbours.
    pub before: PerKey<f64>,
    /// Middle offset before tuning, for [`PassAdvice`].
    pub median: f64,
}

/// The most the proven rules take, for readings and caps: an octave.
const OCTAVE: f64 = 1200.0;

/// Plans a pitch raise. `offsets` holds the cents of each key from its target before anything was tuned (negative when flat). A
/// reading more than an octave out counts as not measured. `None` when the rule is [`RaiseRule::Off`] or nothing was measured.
pub fn raise(
    rule: RaiseRule,
    offsets: &PerKey<Option<f64>>,
    options: &RaiseOptions,
) -> Option<RaisePlan> {
    if rule == RaiseRule::Off {
        return None;
    }
    let measured = offsets.map(|v| v.filter(|v| v.abs() <= OCTAVE));
    let before = proven::fill(
        &measured.map(|v| steps::cents(v.unwrap_or(0.0))),
        &measured.map(|v| v.is_some()),
    )?;
    let plain = options.lowest_plain.map_or(USUAL_BREAK, Key::number) as usize;
    let gives = (rule == RaiseRule::BridgeModel)
        .then(|| bridge(options.piano == PianoKind::Upright, plain));
    let held_to = |(on_wound, on_plain): (f64, f64)| {
        let (on_wound, on_plain) = (steps::cents(on_wound), steps::cents(on_plain));
        match &gives {
            Some(gives) => {
                proven::bridge(gives, &before, &options.tuned, plain, on_wound, on_plain)
            }
            None => proven::raise(rule.proven_id()?, &before, plain, on_wound, on_plain),
        }
    };
    let wanted = held_to((OCTAVE, OCTAVE))?;
    let over = held_to(options.cap.cents())?;
    let before = before.map(steps::from_cents);
    Some(RaisePlan {
        rule,
        over: over.map(steps::from_cents),
        capped: std::array::from_fn(|n| over[n] != wanted[n]),
        before,
        median: median(before.to_vec()),
    })
}

/// How many passes to make, from the middle offset before tuning: what the manuals agree on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PassAdvice {
    /// Under 3 cents.
    CloseToPitch,
    /// Up to 10 cents.
    OnePass,
    /// Up to 25 cents.
    RaiseThenFine,
    /// Up to 50 cents.
    RaiseSweepFine,
    /// Over 50 cents.
    RoughFirst,
}

impl PassAdvice {
    /// Advice for a piano whose middle key is this many cents off.
    pub fn for_median(cents: f64) -> PassAdvice {
        match cents.abs() {
            a if a < 3.0 => PassAdvice::CloseToPitch,
            a if a <= 10.0 => PassAdvice::OnePass,
            a if a <= 25.0 => PassAdvice::RaiseThenFine,
            a if a <= 50.0 => PassAdvice::RaiseSweepFine,
            _ => PassAdvice::RoughFirst,
        }
    }

    /// The advice in words.
    pub fn text(self) -> &'static str {
        match self {
            PassAdvice::CloseToPitch => "Close to pitch. Tune straight to the target.",
            PassAdvice::OnePass => {
                "One pass, either straight to the target or with a small pitch raise."
            }
            PassAdvice::RaiseThenFine => "One pass with the pitch raise on, then a fine pass.",
            PassAdvice::RaiseSweepFine => {
                "One pass with the pitch raise on, then sweep again and fine tune."
            }
            PassAdvice::RoughFirst => {
                "More than 50 cents off. Make a rough pass first, then sweep again and tune. Old or rusty strings can break."
            }
        }
    }
}
