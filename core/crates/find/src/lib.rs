//! The searching half of the tuning curves, in ordinary decimals. Not proven.
//!
//! Nothing here decides a target by itself. The best-fit curves are only proposals, which `openpianotuner_math::fit::best_fit` accepts or
//! refuses, and the moves that put thirds in order are checked by `smooth::settle`. For least roughness and lowest entropy this crate
//! only says how loud each partial is and how its energy spreads. The searches themselves are in the proven crate.
//!
//! Keys are numbered 1 to 88 here, as in the published formulas. Lists of all keys start at 0.

mod best_fit;
mod bridge;
mod entropy;
mod heard;
mod in_order;
mod roughness;

pub use bridge::bridge;
pub use heard::Strike;

use heard::Levels;
use openpianotuner_math::targets::{CURVES, Plan};
use openpianotuner_math::{B_ONE, CENT, KEYS, anchors, curve, fit, mix, octaves, smooth};

/// What a piano's curves are worked out from.
#[derive(Clone, Debug)]
pub struct Piano {
    /// Inharmonicity of each string, in the proven crate's steps.
    pub b: [u64; KEYS],
    /// The lowest plain string.
    pub lowest_plain: usize,
    /// `b` follows single strings and not two smooth lines, so every curve needs its thirds put in order.
    pub follows_strings: bool,
    /// The partials as heard, for the curves that go by them.
    pub strikes: Vec<Strike>,
}

impl Piano {
    /// One curve in equal temperament, in the proven crate's steps. `None` when it was refused. The ids are the order of
    /// [`Plan::curves`]: octave blend, interval-weighted, pure twelfths, register mix, six A's, two intervals, least roughness,
    /// lowest entropy, Reblitz's octaves.
    pub fn curve(&self, id: usize, a4: f64) -> Option<[i64; KEYS]> {
        let b = &self.b;
        if !(200.0..1000.0).contains(&a4)
            || !(1..=KEYS).contains(&self.lowest_plain)
            || !curve::valid(b)
        {
            return None;
        }
        let best = |kind| {
            let x = best_fit::propose(kind, b, self.lowest_plain);
            fit::best_fit(kind, b, self.lowest_plain, &x).then_some(x)
        };
        let levels = || Levels::new(&self.strikes);
        let even = |x: Option<[i64; KEYS]>| smooth::even(b, &x?);
        let x = match id {
            0 => curve::blend(b),
            1 => best(fit::WEIGHTED),
            2 => even(best(fit::TWELFTHS)),
            3 => even(mix::register_mix(b)),
            4 => anchors::six_as(b, &heard::ladders(b, &self.strikes)),
            5 => even(best(fit::TWO)),
            6 => even(
                roughness::widths(b, a4, &levels())
                    .and_then(|widths| octaves::from_octaves(b, &widths)),
            ),
            7 => even(entropy::lowest(b, a4, &levels())),
            8 => best(fit::BOOK),
            _ => None,
        }?;
        if matches!(id, 0 | 1 | 8) && !self.follows_strings {
            return Some(x);
        }
        let pitch = (a4 * 4_294_967_296.0).round() as u64;
        smooth::settle(b, &x, pitch, &in_order::moves(b, &x, a4))
    }

    /// Every curve at once, to keep when the tuner locks. Lowest entropy takes most of the time.
    pub fn plan(&self, a4: f64) -> Plan {
        Plan {
            b: self.b,
            curves: std::array::from_fn::<_, CURVES, _>(|id| self.curve(id, a4)),
        }
    }
}

/// Inharmonicity in ordinary numbers.
struct Strings([f64; KEYS]);

impl Strings {
    fn new(b: &[u64; KEYS]) -> Strings {
        Strings(b.map(|v| v as f64 / B_ONE as f64))
    }

    /// Cents partial `k` of key `n` sits above k times the first partial.
    fn rise(&self, n: usize, k: u32) -> f64 {
        let (b, k) = (self.0[n - 1], f64::from(k));
        600.0 * ((1.0 + k * k * b) / (1.0 + b)).log2()
    }
}

/// Cents in the proven crate's steps.
fn steps(cents: f64) -> i64 {
    (cents * CENT as f64).round() as i64
}

/// Equal-tempered pitch of key `n`, moved by some cents.
fn pitch(a4: f64, n: usize, cents: f64) -> f64 {
    a4 * ((n as f64 - 49.0) / 12.0 + cents / 1200.0).exp2()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}
