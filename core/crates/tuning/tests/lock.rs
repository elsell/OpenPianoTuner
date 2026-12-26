//! A locked target never moves.

use opentuner_tuning::*;

/// A strike whose partials depend a little on `seed`.
fn strike(number: i32, seed: u32) -> Reading {
    let key = Key::new(number).expect("a key");
    let b = KeyboardModel::default().inharmonicity(key) * (1.0 + 0.02 * f64::from(seed % 7));
    let fundamental = 440.0 * (f64::from(number - 49) / 12.0).exp2();
    let partials = (1..=8)
        .map(|k| {
            let (n, wobble) = (f64::from(k), f64::from((k * 5 + seed * 3) % 11));
            Partial {
                number: k,
                frequency: n * fundamental * (1.0 + b * n * n).sqrt() * (wobble * 2e-4).exp2(),
                level: -3.0 * n - wobble,
                used: true,
            }
        })
        .collect();
    let ln_sigma = 0.1;
    Reading {
        key,
        fundamental,
        inharmonicity: b,
        ln_sigma,
        used: 8,
        partials,
        top: None,
    }
}

fn sweep(seed: u32) -> Vec<Reading> {
    (1..=88)
        .step_by(4)
        .map(|n| strike(n, seed + n as u32))
        .collect()
}

#[test]
fn locked_targets_never_move() {
    for method in CurveMethod::ALL {
        let mut targets = Targets::new(
            440.0,
            Basis {
                readings: sweep(1),
                ..Basis::default()
            },
        );
        targets.set_method(method);
        targets.set_temperament(Temperament::Young1);
        targets.lock();
        let held = targets.curve().clone();

        // other strikes, and none of the old ones; and a look at everything else on the way
        targets.measure(sweep(2), Key::new(30));
        targets.set_fits(StringFit::PartialPairs, KeyboardFit::FollowReadings);
        targets.set_method(CurveMethod::PureTwelfths);
        targets.set_temperament(Temperament::Equal);
        targets.set_fits(StringFit::default(), KeyboardFit::default());
        targets.set_method(method);
        targets.set_temperament(Temperament::Young1);
        assert_eq!(targets.curve(), &held, "{}", method.id());

        // the same after saving the lock and starting again
        let saved = targets.locked().expect("a lock").clone();
        let mut again = Targets::new(
            440.0,
            Basis {
                readings: sweep(3),
                ..Basis::default()
            },
        );
        again.restore_lock(saved);
        again.set_temperament(Temperament::Young1);
        again.set_method(method);
        assert_eq!(again.curve(), &held, "{}", method.id());

        targets.unlock();
        assert_ne!(targets.curve(), &held, "{}", method.id());
    }
}
