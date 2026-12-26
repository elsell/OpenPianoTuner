//! Thirds and sixths between F3 and A4 that speed up in order.

use std::f64::consts::LN_2;

use opentuner_dsp::Key;
use opentuner_math::tables::CHECKS;

use crate::curve::{BeatPair, Curve};
use crate::math::{partial, ratio};

/// Beats a second by which each interval should outrun the one before.
const MARGIN: f64 = 0.12;
/// It counts as in order from this much on.
const ENOUGH: f64 = 0.05;
/// A key that would have to move further than this many cents means the strings are too uneven for it.
const TOO_FAR: f64 = 3.0;

/// Pairs of intervals, the slower first: the windows of the order [`BeatWindows`](crate::Order::BeatWindows), then the
/// major thirds up from F3.
fn pairs() -> Vec<(BeatPair, BeatPair)> {
    let mut pairs = Vec::new();
    for row in CHECKS.iter().filter(|row| row[0] == 1) {
        let [slower, middle, faster] =
            [&row[2..6], &row[6..10], &row[10..14]].map(BeatPair::from_table);
        if let (Some(slower), Some(middle), Some(faster)) = (slower, middle, faster) {
            pairs.extend([(slower, middle), (middle, faster)]);
        }
    }
    let third = |lower: i32| BeatPair::between(Key::new(lower)?, Key::new(lower + 4)?);
    pairs.extend((33..45).filter_map(|n| Some((third(n)?, third(n + 1)?))));
    pairs
}

/// Where a curve leaves the thirds and sixths between F3 and A4 speeding up in the wrong order on this piano's strings, the
/// keys F3 to G♯4 move by the least that puts them right, usually under half a cent: least squares with inequalities, one at
/// a time. A4 never moves.
pub(super) fn even_beats(mut curve: Curve) -> Curve {
    let pairs = pairs();
    let at: [f64; 88] = std::array::from_fn(|i| {
        curve.a4 * ((i as f64 - 48.0) / 12.0 + curve.cents[i] / 1200.0).exp2()
    });
    let stiffness = curve.inharmonicity;
    let frequency = |moves: &[f64; 88], key: Key, k: u32| {
        let n = key.index();
        partial(at[n] * ratio(moves[n]), stiffness[n], f64::from(k))
    };
    // minor thirds are narrow, so theirs count the other way
    let sign = |z: BeatPair| {
        if z.upper.number() - z.lower.number() == 3 {
            -1.0
        } else {
            1.0
        }
    };
    let ends = |moves: &[f64; 88], z: BeatPair| {
        let upper = sign(z) * frequency(moves, z.upper, z.partials.1);
        let lower = sign(z) * frequency(moves, z.lower, z.partials.0);
        (upper, lower)
    };
    let gap = |moves: &[f64; 88], slower: BeatPair, faster: BeatPair| {
        let rate = |z| {
            let (upper, lower) = ends(moves, z);
            upper - lower
        };
        rate(faster) - rate(slower)
    };
    let mut moves = [0.0; 88];
    if pairs
        .iter()
        .all(|(slower, faster)| gap(&moves, *slower, *faster) > ENOUGH)
    {
        return curve;
    }
    let mut pull = vec![0.0; pairs.len()];
    for _ in 0..400 {
        let mut worst: f64 = 0.0;
        for ((slower, faster), pull) in pairs.iter().zip(&mut pull) {
            // how the gap changes per cent each key moves
            let per_cent = LN_2 / 1200.0;
            let mut slopes: Vec<(usize, f64)> = Vec::with_capacity(4);
            let ((fu, fl), (su, sl)) = (ends(&moves, *faster), ends(&moves, *slower));
            for (key, slope) in [
                (faster.upper, fu),
                (faster.lower, -fl),
                (slower.upper, -su),
                (slower.lower, sl),
            ] {
                if key == Key::A4 {
                    continue;
                }
                match slopes.iter_mut().find(|(n, _)| *n == key.index()) {
                    Some((_, v)) => *v += slope * per_cent,
                    None => slopes.push((key.index(), slope * per_cent)),
                }
            }
            let square: f64 = slopes.iter().map(|(_, v)| v * v).sum();
            let need = MARGIN - gap(&moves, *slower, *faster);
            let step = (need / square).max(-*pull);
            worst = worst.max(need);
            if step != 0.0 {
                *pull += step;
                for (n, v) in slopes {
                    moves[n] += step * v;
                }
            }
        }
        if worst < 0.01 {
            break;
        }
    }
    if moves.iter().any(|v| !(v.abs() <= TOO_FAR)) {
        return curve;
    }
    for (n, move_by) in moves.iter().enumerate() {
        curve.shift(n, *move_by);
    }
    curve.evened = moves.iter().fold(0.0, |most, v| most.max(v.abs()));
    curve
}
