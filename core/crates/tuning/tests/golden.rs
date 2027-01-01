//! The proofs are about whole-number steps. This is the check that our door to them, `curve.rs` and `raise.rs`, gets the units and the
//! choice of steps right: `golden.txt` holds answers of the prototype the methods were first written in.

use openpianotuner_tuning::*;

fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|v| v.parse().expect(v))
        .collect()
}

fn list<T>(values: &[f64], each: impl Fn(f64) -> T) -> PerKey<T> {
    std::array::from_fn(|i| each(values[i]))
}

fn key(n: f64) -> Key {
    Key::new(n as i32).expect("a key")
}

/// Strikes written as key, B, number of partials, and number, hertz and dB of each.
fn strikes(mut v: &[f64]) -> Vec<Reading> {
    let mut readings = Vec::new();
    while let [n, b, count, rest @ ..] = v {
        let (partials, others) = rest.split_at(3 * *count as usize);
        let partial = |p: &[f64]| Partial {
            number: p[0] as u32,
            frequency: p[1],
            level: p[2],
            used: true,
        };
        readings.push(Reading {
            key: key(*n),
            fundamental: 0.0,
            inharmonicity: *b,
            ln_sigma: 0.1,
            used: *count as usize,
            partials: partials.chunks(3).map(partial).collect(),
            top: None,
        });
        v = others;
    }
    readings
}

/// Targets on strings of this stiffness.
fn targets(
    b: &[f64],
    lowest_plain: Option<Key>,
    readings: &[Reading],
    method: usize,
    temperament: usize,
    a4: f64,
) -> Vec<f64> {
    let model = KeyboardModel {
        lowest_plain,
        strings: Some(list(b, |v| v)),
        ..KeyboardModel::default()
    };
    // the prototype's curves, in its order: ours has the one it didn't have yet in front
    let method = CurveMethod::ALL[method + 1];
    let curve = Basis::new(&model, readings).curve(method, Temperament::ALL[temperament], a4);
    assert_eq!(curve.method, method, "refused");
    curve.cents.to_vec()
}

/// One key's string and target on an otherwise empty curve.
fn set(curve: &mut Curve, n: f64, b: f64, cents: f64) {
    let i = key(n).index();
    (curve.inharmonicity[i], curve.cents[i]) = (b, cents);
}

#[test]
fn answers_match_the_prototype() {
    let flat = Basis::new(&KeyboardModel::default(), &[]).curve(
        CurveMethod::default(),
        Temperament::Equal,
        440.0,
    );
    for (i, line) in include_str!("golden.txt").lines().enumerate() {
        let (kind, line) = line.split_once(' ').expect("a kind");
        let parts: Vec<Vec<f64>> = line.split('|').map(numbers).collect();
        let (h, want) = (&parts[0], &parts[parts.len() - 1]);
        let mut slack = 1e-7;
        let raised = |rule, piano, tuned| {
            let offsets = list(&parts[1], |v| (!v.is_nan()).then_some(v));
            let cap = RaiseCap::ALL
                .into_iter()
                .find(|c| c.cents() == (h[2], h[3]))
                .expect("a cap");
            let options = RaiseOptions {
                lowest_plain: Some(key(h[1])),
                piano,
                cap,
                tuned,
            };
            raise(rule, &offsets, &options)
                .expect("a plan")
                .over
                .to_vec()
        };
        let got = match kind {
            "targets" => targets(&parts[1], None, &[], 0, h[0] as usize, 440.0),
            "curve" => {
                // the proven weights of "Many intervals at once" are rounded to three-millionths, and the prototype's "Least
                // roughness" left out partials from three critical bandwidths apart, where a little roughness is left
                if h[0] == 1.0 || h[0] == 6.0 {
                    slack = 1e-4;
                }
                targets(
                    &parts[1],
                    Some(key(h[1])),
                    &strikes(&parts[2]),
                    h[0] as usize,
                    0,
                    h[2],
                )
            }
            "off" => {
                let mut curve = Curve {
                    a4: h[2],
                    ..flat.clone()
                };
                set(&mut curve, h[3], h[4], h[5]);
                vec![curve.off_target(key(h[3]), h[1] as u32, h[0])]
            }
            "beats" => {
                slack = 1e-6;
                let mut curve = flat.clone();
                set(&mut curve, h[0], h[4], h[6]);
                set(&mut curve, h[1], h[5], h[7]);
                vec![curve.beats(BeatPair {
                    lower: key(h[0]),
                    upper: key(h[1]),
                    partials: (h[2] as u32, h[3] as u32),
                })]
            }
            "raise" => raised(
                RaiseRule::ALL[h[0] as usize],
                PianoKind::Grand,
                [false; KEY_COUNT],
            ),
            "bridge" => raised(
                RaiseRule::BridgeModel,
                PianoKind::Upright,
                list(&parts[2], |v| v > 0.5),
            ),
            other => panic!("line {}: {other}", i + 1),
        };
        assert_eq!(got.len(), want.len(), "line {}", i + 1);
        for (got, want) in got.iter().zip(want) {
            assert!(
                (got - want).abs() <= slack,
                "line {}: got {got}, want {want}",
                i + 1
            );
        }
    }
}
