//! Pitch raise: how far past its target to pull each string, so that it lands there once the rest of the piano is up.
//!
//! Four of the rules and every cap are worked out by the proven crate.

use opentuner_dsp::{KEY_COUNT, Key};
use opentuner_math::raise as proven;

use crate::choice::choices;
use crate::keyboard::{USUAL_BREAK, per_key};
use crate::math::{PerKey, median, steps};
use crate::order::Order;

choices! {
    /// How to work out the pull past the target.
    RaiseRule {
        /// No pitch raise.
        Off: "off", "Off", "",
            "Tune straight to the target.";
        /// Percent of the mean of the six keys below.
        SixKeysBelow: "reyburn", "Six keys below", "Reyburn (CyberTuner patent)",
            "Goes by how flat the six keys below were, with its own percentage for each key. Tune from A0 up to C8, with the unisons as you go.";
        /// Percent of a fading mean.
        LastSeven: "tunelab", "Last seven keys", "TuneLab manual, classic mode",
            "Goes by the last seven keys, the nearest counting most, with more in the treble than the bass. Tune from A0 up to C8, with the unisons as you go.";
        /// Percent of the key's own offset.
        OwnFlatness: "verituner", "Its own flatness", "Verituner guide",
            "Adds part of how flat the key itself was: 10% on wound strings, 30% on plain ones, 36% from F5 up. Tune from the tenor up to C8, then the bass downward.";
        /// A share of one key's offset for the next eight.
        EveryEighth: "sat", "Every eighth key", "Accu-Tuner manual",
            "Reads one key and uses a quarter of its flatness for the next eight, or a third just above the break. Tune from A0 up to C8.";
        /// How the soundboard gives.
        BridgeModel: "matrix", "Bridge model", "Hinrichsen and Wick 2016",
            "Works out how the bridge gives as each string is pulled up. Tune in any order. It pulls less past the target than the others do.";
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

/// Plans a pitch raise. `offsets` holds the cents of each key from its target before anything was tuned (negative when flat).
/// `None` when the rule is [`RaiseRule::Off`], when nothing was measured, or when a key is more than an octave out.
pub fn raise(
    rule: RaiseRule,
    offsets: &PerKey<Option<f64>>,
    options: &RaiseOptions,
) -> Option<RaisePlan> {
    if rule == RaiseRule::Off {
        return None;
    }
    let measured = offsets.map(|v| v.filter(|v| v.is_finite()));
    let filled = proven::fill(
        &measured.map(|v| steps::cents(v.unwrap_or(0.0))),
        &measured.map(|v| v.is_some()),
    )?;
    let before = steps::all_from_cents(&filled);
    let plain = options.lowest_plain.map_or(USUAL_BREAK, Key::number) as usize;
    let (wound_cap, plain_cap) = options.cap.cents();
    let (wound_cap, plain_cap) = (steps::cents(wound_cap), steps::cents(plain_cap));
    // the largest cap the proven rules take: an octave
    let uncapped = steps::cents(1200.0);
    let (wanted, over) = match rule.proven_id() {
        Some(id) => (
            proven::raise(id, &filled, plain, uncapped, uncapped)?,
            proven::raise(id, &filled, plain, wound_cap, plain_cap)?,
        ),
        None => {
            let wanted = bridge_model(&before, options).map(steps::cents);
            (
                wanted,
                proven::cap_all(&wanted, plain, wound_cap, plain_cap)?,
            )
        }
    };
    // a hair past the cap is rounding
    let held = |n: usize| steps::from_cents((wanted[n] - over[n]).abs()) > 1e-9;
    Some(RaisePlan {
        rule,
        over: steps::all_from_cents(&over),
        capped: per_key(|key| held(key.index())),
        before,
        median: median(before.to_vec()),
    })
}

/// Hinrichsen and Wick 2016: each key drops when another is raised, because the bridge bends and tilts; 22% on average.
/// Written from the published geometry (string lengths and bridge positions).
fn bridge_model(before: &PerKey<f64>, options: &RaiseOptions) -> PerKey<f64> {
    let drops = bridge_drops(options.piano, options.lowest_plain);
    per_key(|key| {
        let n = key.index();
        let mut sum = 0.0;
        for (k, drop) in drops[n].iter().enumerate() {
            if !options.tuned[k] || k == n {
                sum += drop * before[k];
            }
        }
        -sum
    })
}

/// Cents each key (row) drops when another (column) is raised by one.
fn bridge_drops(piano: PianoKind, lowest_plain: Option<Key>) -> Vec<PerKey<f64>> {
    const K: usize = KEY_COUNT;
    const MEAN: f64 = 0.22;
    // lengths in mm
    struct Shape {
        first_plain: f64,
        top: f64,
        bass: f64,
        rest: f64,
        left: f64,
        right: f64,
        bass_shift: usize,
    }
    let shape = match piano {
        PianoKind::Upright => Shape {
            first_plain: 1200.0,
            top: 50.0,
            bass: 1200.0,
            rest: 100.0,
            left: 450.0,
            right: 50.0,
            bass_shift: 10,
        },
        PianoKind::Grand => Shape {
            first_plain: 1200.0,
            top: 50.0,
            bass: 1250.0,
            rest: 100.0,
            left: 500.0,
            right: 30.0,
            bass_shift: 3,
        },
    };
    let wound = lowest_plain
        .map_or(29, Key::number)
        .saturating_sub(1)
        .clamp(12, 40) as usize;
    // plain strings are (g + h k) 2^(-k/12) long, fixed by the first and the last
    let p = shape.first_plain * (wound as f64 / 12.0).exp2();
    let q = shape.top * ((K - 1) as f64 / 12.0).exp2();
    let h = (q - p) / (K - 1 - wound) as f64;
    let g = p - h * wound as f64;
    let length: PerKey<f64> = std::array::from_fn(|k| {
        if k < wound {
            shape.bass
        } else {
            (g + h * k as f64) * (-(k as f64) / 12.0).exp2()
        }
    });
    // where each string crosses its bridge
    let mut position = [0.0; K];
    position[wound] = shape.left;
    for k in wound + 1..K {
        position[k] = position[k - 1] + f64::hypot(13.6, length[k] - length[k - 1]);
    }
    let total = position[K - 1] + shape.right;
    let on = |k: usize| {
        position[if k < wound {
            k + wound + shape.bass_shift
        } else {
            k
        }]
    };
    let strings = |k: usize| match k {
        ..8 => 1.0,
        _ if k < wound => 2.0,
        _ => 3.0,
    };
    // a beam on two supports with the load at the other key
    let bend = |j: usize, k: usize| {
        let x = on(j).min(on(k));
        let b = total - on(j).max(on(k));
        (b / total) * x * (total * total - x * x - b * b)
    };
    let mut drops = vec![[0.0; K]; K];
    let mut sum = 0.0;
    for (j, row) in drops.iter_mut().enumerate() {
        for (k, drop) in row.iter_mut().enumerate() {
            *drop = strings(k) * bend(j, k) / (length[j] + shape.rest);
            sum += *drop;
        }
    }
    let bending = 0.8 * MEAN / (sum / K as f64);
    let inverse = wound as f64 / shape.bass + length[wound..].iter().map(|l| 1.0 / l).sum::<f64>();
    // 3.141 is the prototype's pi, kept so that the answers agree
    #[allow(clippy::approx_constant)]
    const ROUGH_PI: f64 = 3.141;
    let tilting = MEAN * 0.2 / ((2.0 * ROUGH_PI).sqrt() * 20.0 * (inverse / K as f64) * 0.7);
    for (j, row) in drops.iter_mut().enumerate() {
        for (k, drop) in row.iter_mut().enumerate() {
            let tilt = if (j < wound) == (k < wound) {
                let d = j as f64 - k as f64;
                tilting * (-d * d / 800.0).exp() / length[j]
            } else {
                0.0
            };
            *drop = bending * *drop + tilt;
        }
    }
    drops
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
