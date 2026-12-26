//! Tuning curves: where every string should be, from the stiffness of the strings.

mod heard;
mod least_squares;
mod listening;
mod registers;
mod strings;
mod windows;

use opentuner_dsp::{CentsReference, Key, Tuning};
use opentuner_math as proven;

use crate::choice::choices;
use crate::keyboard::{KeyboardModel, per_key};
use crate::math::{PerKey, steps};
use crate::string::Reading;
use crate::temperament::Temperament;
pub use heard::HeardPartials;
use strings::Strings;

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
    /// Takes about a second: work it out once per change, not once per strike.
    pub fn is_slow(self) -> bool {
        self == CurveMethod::LowestEntropy
    }
}

/// What curves need besides stiffness: the reference pitch, and for some the partials as they were heard.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveContext {
    /// Pitch of A4 in Hz.
    pub a4: f64,
    /// Pitch and loudness of the partials heard. Without any, curves assume a plain roll-off and the fitted strings.
    pub heard: HeardPartials,
}

impl CurveContext {
    /// Context from the readings the stiffness was fitted to.
    pub fn new(a4: f64, readings: &[Reading]) -> CurveContext {
        CurveContext {
            a4,
            heard: HeardPartials::new(readings),
        }
    }
}

/// Targets for all 88 strings, in equal temperament. See [`Curve::with_temperament`] for the others.
pub fn curve(method: CurveMethod, model: &KeyboardModel, context: &CurveContext) -> Curve {
    let strings = Strings::new(context.a4, model);
    let curve = match method {
        CurveMethod::OctaveBlend => blend(&strings),
        CurveMethod::IntervalWeighted => least_squares::interval_weighted(&strings),
        CurveMethod::PureTwelfths => least_squares::pure_twelfths(&strings),
        CurveMethod::TwoIntervals => least_squares::two_intervals(&strings),
        CurveMethod::RegisterMix => registers::register_mix(&strings),
        CurveMethod::SixAs => registers::six_as(&strings, &context.heard),
        CurveMethod::LeastRoughness => listening::least_roughness(&strings, &context.heard),
        CurveMethod::LowestEntropy => listening::lowest_entropy(&strings, &context.heard),
    };
    // these two on the two smooth lines are even already, and stay exactly as they were worked out
    let is_smooth = matches!(
        method,
        CurveMethod::OctaveBlend | CurveMethod::IntervalWeighted
    );
    if is_smooth && model.strings.is_none() {
        curve
    } else {
        windows::even_beats(curve)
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
    /// The partials tuners listen to for thirds, fourths, fifths, sixths, octaves (4:2) and double octaves; `None` for other
    /// intervals.
    pub fn between(lower: Key, upper: Key) -> Option<BeatPair> {
        let partials = match upper.number() - lower.number() {
            3 => (6, 5),
            4 => (5, 4),
            5 => (4, 3),
            7 => (3, 2),
            8 => (8, 5),
            9 => (5, 3),
            12 => (4, 2),
            24 => (4, 1),
            _ => return None,
        };
        Some(BeatPair {
            lower,
            upper,
            partials,
        })
    }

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
    /// The most any key from F3 to G♯4 was moved, in cents, so that thirds and sixths speed up evenly.
    pub evened: f64,
}

impl Curve {
    /// The same stretch with another temperament. The A's stay where they are.
    pub fn with_temperament(&self, temperament: Temperament) -> Curve {
        let mut curve = self.clone();
        curve.temperament = temperament;
        for key in Key::all() {
            let (n, move_by) = (
                key.index(),
                temperament.offset(key) - self.temperament.offset(key),
            );
            curve.cents[n] += move_by;
            curve.first_partial[n] += move_by;
        }
        curve
    }

    /// Target of a string's nominal fundamental in Hz.
    pub fn frequency(&self, key: Key) -> f64 {
        self.partial(key, 1, 0.0)
    }

    /// Target of partial `partial` (1 to 64) of a string in Hz.
    pub fn partial_frequency(&self, key: Key, partial: u32) -> f64 {
        self.partial(key, partial, self.inharmonicity[key.index()])
    }

    fn partial(&self, key: Key, k: u32, stiffness: f64) -> f64 {
        let k = u64::from(k.clamp(1, 64));
        let (x, a4) = (steps::cents(self.cents[key.index()]), steps::hertz(self.a4));
        proven::curve::partial_freq(x, k, a4, key.index(), steps::stiffness(stiffness))
            .map_or(f64::NAN, steps::from_hertz)
    }

    /// Beats a second to expect when both keys are on target: positive when the interval is wide, negative when narrow.
    pub fn beats(&self, pair: BeatPair) -> f64 {
        self.partial_frequency(pair.upper, pair.partials.1)
            - self.partial_frequency(pair.lower, pair.partials.0)
    }

    /// Width of an interval in cents from beatless: positive when wide.
    pub fn interval_width(&self, pair: BeatPair) -> f64 {
        let k = |k: u32| u64::from(k.clamp(1, 64));
        steps::from_cents(proven::curve::interval_width(
            &self.cents.map(steps::cents),
            &self.inharmonicity.map(steps::stiffness),
            pair.lower.index(),
            pair.upper.index(),
            k(pair.partials.0),
            k(pair.partials.1),
        ))
    }

    /// Cents a string is from its target, going by the frequency of one of its partials (1 to 64).
    pub fn off_target(&self, key: Key, partial: u32, frequency: f64) -> f64 {
        let n = key.index();
        steps::from_cents(proven::targets::off_target(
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

    /// Moves a key's target.
    fn shift(&mut self, index: usize, cents: f64) {
        self.cents[index] += cents;
        self.first_partial[index] += cents;
    }
}

/// The proven octave blend.
fn blend(strings: &Strings) -> Curve {
    let stiffness = strings.stiffness.map(steps::stiffness);
    let cents = proven::curve::blend(&stiffness).expect("stiffness is held to 1");
    let cents = steps::all_from_cents(&cents);
    let first_partial =
        per_key(|key| cents[key.index()] + 600.0 * (1.0 + strings.stiffness[key.index()]).log2());
    strings.finish(CurveMethod::OctaveBlend, cents, first_partial)
}
