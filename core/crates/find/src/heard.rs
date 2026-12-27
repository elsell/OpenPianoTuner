//! What some curves need from the strikes besides inharmonicity.

use crate::{Strings, median, steps};
use openpianotuner_math::KEYS;
use openpianotuner_math::anchors::Ladders;

/// One strike as it was heard.
#[derive(Clone, Debug, Default)]
pub struct Strike {
    /// The key struck.
    pub key: usize,
    /// Inharmonicity fitted to it, 0 if none.
    pub b: f64,
    /// Each partial's number, frequency in hertz and level in dB.
    pub partials: Vec<(u32, f64, f64)>,
}

/// How loud each partial of each key struck is, in dB below the key's loudest: the middle of its strikes.
pub(crate) struct Levels(Vec<Option<Vec<f64>>>);

const SILENT: f64 = -60.0;

impl Levels {
    pub fn new(strikes: &[Strike]) -> Levels {
        let of_key = |key| {
            let mut heard = vec![Vec::new(); 64];
            for s in strikes {
                if s.key != key || s.partials.len() < 2 {
                    continue;
                }
                let loudest = s.partials.iter().map(|p| p.2).fold(f64::MIN, f64::max);
                for (k, _, level) in &s.partials {
                    if let Some(partial) = heard.get_mut(*k as usize) {
                        partial.push(level - loudest);
                    }
                }
            }
            let level = |v: Vec<f64>| if v.is_empty() { SILENT } else { median(v) };
            let is_struck = heard.iter().any(|v| !v.is_empty());
            is_struck.then(|| heard.into_iter().map(level).collect())
        };
        Levels((1..=KEYS).map(of_key).collect())
    }

    /// Level of partial `k` of key `n`, averaged over neighbouring keys, or a plain roll-off where nothing was heard.
    pub fn at(&self, n: usize, k: u32) -> f64 {
        let mut weights = 0.15;
        let mut sum = 0.15 * -(f64::from(k) - 1.0) * (1.0 + 0.1 * n as f64);
        for m in n.saturating_sub(4).max(1)..=(n + 4).min(KEYS) {
            if let Some(levels) = &self.0[m - 1] {
                let d = m as f64 - n as f64;
                let w = (-0.5 * d * d / 4.0).exp();
                weights += w;
                sum += w * levels[k as usize];
            }
        }
        (sum / weights).max(SILENT)
    }
}

/// How far the partials of the A's sat above their harmonics: the middle of all strikes. The fitted string stands in where nothing
/// was heard, or where what was heard is too far off it to be true. Partials the method never looks at stay 0.
pub(crate) fn ladders(b: &[u64; KEYS], strikes: &[Strike]) -> Ladders {
    const USED: [&[u32]; 7] = [
        &[8],
        &[4, 6, 8],
        &[2, 3, 4, 6],
        &[3, 4],
        &[2, 4],
        &[2, 4],
        &[],
    ];
    let strings = Strings::new(b);
    let mut ladders = [[0; 9]; 7];
    for (a, used) in USED.iter().enumerate() {
        let n = 12 * a + 1;
        for &k in *used {
            let above = |s: &Strike| {
                let partial = |k| Some(s.partials.iter().find(|p| p.0 == k)?.1);
                Some(1200.0 * (partial(k)? / (f64::from(k) * partial(1)?)).log2())
            };
            let expected = strings.rise(n, k);
            let heard: Vec<f64> = strikes
                .iter()
                .filter(|s| s.key == n && s.b > 0.0)
                .filter_map(above)
                .collect();
            let heard = if heard.is_empty() {
                expected
            } else {
                median(heard)
            };
            let is_true = (heard - expected).abs() < 3.0 + 0.15 * expected;
            ladders[a][k as usize] = steps(if is_true { heard } else { expected });
        }
    }
    ladders
}
