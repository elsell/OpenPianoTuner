//! How the bridge gives (Hinrichsen and Wick 2016), written from the published geometry: string lengths and bridge positions.

use openpianotuner_math::KEYS;

/// Lengths in mm.
struct Shape {
    bass: f64,
    left: f64,
    right: f64,
    /// A wound string crosses its bridge where the plain one this many keys above its own number, counted from the break, does.
    bass_shift: usize,
}
const FIRST_PLAIN: f64 = 1200.0;
const TOP: f64 = 50.0;
const REST: f64 = 100.0;
/// Average drop of a key when all the others go up by one.
const MEAN: f64 = 0.22;

/// Cents each key (row) drops when another (column) goes up by one, with 40 fractional bits.
pub fn bridge(is_upright: bool, lowest_plain: usize) -> Box<[[u64; KEYS]; KEYS]> {
    let shape = if is_upright {
        Shape {
            bass: 1200.0,
            left: 450.0,
            right: 50.0,
            bass_shift: 10,
        }
    } else {
        Shape {
            bass: 1250.0,
            left: 500.0,
            right: 30.0,
            bass_shift: 3,
        }
    };
    let wound = lowest_plain.saturating_sub(1).clamp(12, 40);
    // plain strings are (g + h k) 2^(-k/12) long, fixed by the first and the last
    let p = FIRST_PLAIN * (wound as f64 / 12.0).exp2();
    let q = TOP * ((KEYS - 1) as f64 / 12.0).exp2();
    let h = (q - p) / (KEYS - 1 - wound) as f64;
    let g = p - h * wound as f64;
    let length: [f64; KEYS] = std::array::from_fn(|k| {
        if k < wound {
            shape.bass
        } else {
            (g + h * k as f64) * (-(k as f64) / 12.0).exp2()
        }
    });
    // where each string crosses its bridge
    let mut position = [0.0; KEYS];
    position[wound] = shape.left;
    for k in wound + 1..KEYS {
        position[k] = position[k - 1] + f64::hypot(13.6, length[k] - length[k - 1]);
    }
    let total = position[KEYS - 1] + shape.right;
    // with a very high break the last wound strings would be past the end of the bridge: they get its last place
    let on = |k: usize| {
        position[if k < wound {
            (k + wound + shape.bass_shift).min(KEYS - 1)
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
        strings(k) * (b / total) * x * (total * total - x * x - b * b) / (length[j] + REST)
    };
    let sum: f64 = (0..KEYS)
        .map(|j| (0..KEYS).map(|k| bend(j, k)).sum::<f64>())
        .sum();
    let bending = 0.8 * MEAN / (sum / KEYS as f64);
    let inverse = length.iter().map(|l| 1.0 / l).sum::<f64>() / KEYS as f64;
    // 3.141 is the prototype's pi, kept so that the answers agree
    #[allow(clippy::approx_constant)]
    let tilting = MEAN * 0.2 / ((2.0 * 3.141f64).sqrt() * 20.0 * inverse * 0.7);
    let tilt = |j: usize, k: usize| {
        let d = j as f64 - k as f64;
        if (j < wound) == (k < wound) {
            tilting * (-d * d / 800.0).exp() / length[j]
        } else {
            0.0
        }
    };
    let drop = |j, k| ((bending * bend(j, k) + tilt(j, k)) * (1u64 << 40) as f64).round() as u64;
    let rows: Vec<[u64; KEYS]> = (0..KEYS)
        .map(|j| std::array::from_fn(|k| drop(j, k)))
        .collect();
    rows.try_into().expect("88 rows")
}
