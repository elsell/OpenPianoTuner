//! Tuning curves: where every string should be, from the stiffness of the strings.
//!
//! The curves come from `opentuner-math`, whose arithmetic is proven, with `opentuner-find` to propose the ones it only checks. This
//! file is the door to them: it picks one, and changes units.

use opentuner_dsp::{CentsReference, Key, Tuning};
use opentuner_find::{Piano, Strike};
use opentuner_math::targets::{Plan, Targets, off_target};
use opentuner_math::{KEYS, curve as proven};

use crate::choice::choices;
use crate::keyboard::{KeyboardModel, USUAL_BREAK};
use crate::math::{PerKey, steps};
use crate::string::Reading;
use crate::temperament::Temperament;

// in the order of the curves in a Plan
choices! {
    /// How the targets are worked out.
    CurveMethod {
        /// The default, proven to be worked out exactly.
        OctaveBlend: "blend", "Octave blend", "Rigaud, David and Daudet 2013",
            "Works outward from A4 in octaves: 6:3 and wider in the bass, 4:2 in the middle, easing to 2:1 at the top.";
        /// Many intervals at once by least squares.
        IntervalWeighted: "iw", "Many intervals at once", "OpenTuner, after Verituner and PianoMeter",
            "Finds the best compromise between octaves, twelfths, double octaves, fifths and fourths over the whole piano at once.";
        /// 3:1 twelfths.
        PureTwelfths: "p12", "Pure twelfths", "Stopper; the default in CyberTuner",
            "Makes every octave and a fifth still. Octaves come out slightly wide and the piano sounds open.";
        /// Weighted mixes outward from a temperament octave.
        RegisterMix: "verituner", "A mix for each register", "Carpenter (Verituner patent), Koval's 2024 weights",
            "Sets A3 to A4 first, then each key outward from two or three intervals, with a different mix in the bass, middle and treble.";
        /// Ladders of partials of the A's.
        SixAs: "reyburn", "Six A's", "Reyburn (CyberTuner patent)",
            "Builds the tuning from the A's alone and fills in the keys between them. Quick to measure, but only as good as those few readings.";
        /// 6:3 at the bottom, 4:1 at the top.
        TwoIntervals: "two", "Two intervals", "After the TuneLab manuals",
            "The smoothest curve that keeps 6:3 octaves still at the bottom and double octaves still at the top.";
        /// Sensory dissonance.
        LeastRoughness: "dissonance", "Least roughness", "Giordano 2015",
            "Makes each octave as wide as sounds smoothest, going by how loud this piano's own partials are.";
        /// Entropy of the summed spectrum.
        LowestEntropy: "entropy", "Tightest partials", "Hinrichsen 2012",
            "Moves every key by small steps until the partials of the whole piano line up as tightly as they can. Takes a moment to work out.";
    }
}

impl CurveMethod {
    /// Takes far longer than the others: work it out once per change, not once per strike.
    pub fn is_slow(self) -> bool {
        self == CurveMethod::LowestEntropy
    }
}

/// What the targets rest on.
#[derive(Clone)]
pub enum Basis {
    /// The strings as measured so far. Curves are worked out from them when asked for.
    Strings(Box<Piano>),
    /// The finished numbers of every curve, as kept when the tuner locked them. They are never worked out again, so nothing
    /// measured later can move a target.
    Locked(Box<Plan>),
}

impl Basis {
    /// The strings of a piano: the stiffness fitted to them, and the strikes themselves for the curves that listen to partials.
    pub fn new(model: &KeyboardModel, readings: &[Reading]) -> Basis {
        let strike = |r: &Reading| Strike {
            key: r.key.number() as usize,
            b: r.inharmonicity,
            partials: r
                .partials
                .iter()
                .map(|p| (p.number, p.frequency, p.level))
                .collect(),
        };
        Basis::Strings(Box::new(Piano {
            b: model.all().map(steps::stiffness),
            lowest_plain: model.lowest_plain.map_or(USUAL_BREAK, Key::number) as usize,
            follows_strings: model.strings.is_some(),
            strikes: readings.iter().map(strike).collect(),
        }))
    }

    /// Every curve finished, to save when the tuner locks them.
    pub fn plan(&self, a4: f64) -> Plan {
        match self {
            Basis::Strings(piano) => piano.plan(a4),
            Basis::Locked(plan) => **plan,
        }
    }

    /// The targets by one method. Where it can't be worked out for these strings they are the default's, and
    /// [`Curve::method`] says so.
    pub fn curve(&self, method: CurveMethod, temperament: Temperament, a4: f64) -> Curve {
        let targets = |method: CurveMethod| {
            let id = method as usize;
            let mut targets = Targets::new(&match self {
                Basis::Strings(piano) => {
                    let mut plan = Plan {
                        b: piano.b,
                        curves: Default::default(),
                    };
                    plan.curves[id] = piano.curve(id, a4);
                    plan
                }
                Basis::Locked(plan) => **plan,
            });
            targets.set_curve(id);
            targets.set_temperament(temperament as usize);
            Some((method, targets.cents()?, targets.stiffness()))
        };
        let default = CurveMethod::default();
        let (method, cents, b) = targets(method)
            .or_else(|| targets(default))
            .unwrap_or((default, [0; KEYS], [0; KEYS])); // no real strings get here
        Curve {
            method,
            temperament,
            a4,
            cents: cents.map(steps::from_cents),
            first_partial: std::array::from_fn(|n| {
                steps::from_cents(cents[n] + proven::offset_of(b[n], 1))
            }),
            inharmonicity: b.map(steps::from_stiffness),
        }
    }
}

/// Two keys, and the partials of them that beat against each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeatPair {
    /// The lower key.
    pub lower: Key,
    /// The upper key.
    pub upper: Key,
    /// The partial of the lower key and the partial of the upper key that nearly meet.
    pub partials: (u32, u32),
}

impl BeatPair {
    /// From a table of the proven crate: lower key, upper key, their partials; `None` for zeros.
    pub(crate) fn from_table(row: &[u8]) -> Option<BeatPair> {
        Some(BeatPair {
            lower: Key::new(row[0].into())?,
            upper: Key::new(row[1].into())?,
            partials: (row[2].into(), row[3].into()),
        })
    }
}

/// Targets for all 88 strings.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    /// How they were worked out.
    pub method: CurveMethod,
    /// The temperament on top.
    pub temperament: Temperament,
    /// Pitch of A4's first partial in Hz.
    pub a4: f64,
    /// Target of each string's nominal fundamental, in cents from equal temperament.
    pub cents: PerKey<f64>,
    /// Target of each string's first partial, which is what is heard. This is the curve to draw.
    pub first_partial: PerKey<f64>,
    /// Inharmonicity it was worked out with.
    pub inharmonicity: PerKey<f64>,
}

impl Curve {
    /// Target of partial `partial` (1 to 64) of a string in Hz.
    pub fn partial_frequency(&self, key: Key, partial: u32) -> f64 {
        let n = key.index();
        let k = u64::from(partial.clamp(1, 64));
        let (x, a4) = (steps::cents(self.cents[n]), steps::hertz(self.a4));
        let b = steps::stiffness(self.inharmonicity[n]);
        proven::partial_freq(x, k, a4, n, b).map_or(f64::NAN, steps::from_hertz)
    }

    /// Beats a second to expect when both keys are on target: positive when the interval is wide, negative when narrow.
    pub fn beats(&self, pair: BeatPair) -> f64 {
        self.partial_frequency(pair.upper, pair.partials.1)
            - self.partial_frequency(pair.lower, pair.partials.0)
    }

    /// Cents a string is from its target, going by the frequency of one of its partials (1 to 64).
    pub fn off_target(&self, key: Key, partial: u32, frequency: f64) -> f64 {
        let n = key.index();
        steps::from_cents(off_target(
            steps::hertz(frequency),
            u64::from(partial.clamp(1, 64)),
            steps::hertz(self.a4),
            n,
            steps::stiffness(self.inharmonicity[n]),
            steps::cents(self.cents[n]),
        ))
    }

    /// The same targets in the form the audio engine takes.
    pub fn to_engine(&self) -> Tuning {
        Tuning {
            a4: self.a4,
            stretch_cents: self.cents,
            inharmonicity: self.inharmonicity.map(Some),
            reference: CentsReference::NominalFundamental,
        }
    }
}
