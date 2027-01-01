//! Whether "Reblitz's octaves" comes out as the book says a tuner should hear it, on a typical piano and on made-up ones from long grand
//! to small upright, give or take half a cent; and whether a lock from before this curve keeps every target.

use openpianotuner_tuning::*;

/// Repeatable pianos: the typical one first.
fn pianos() -> Vec<KeyboardModel> {
    let mut seed = 1_u64;
    let mut between = |low: f64, high: f64| {
        seed = seed * 16807 % 2_147_483_647;
        low + (high - low) * seed as f64 / 2_147_483_647.0
    };
    let made_up = (0..200).map(|_| KeyboardModel {
        bass_level: between(-8.0, -5.5),
        treble_shift: between(-0.3, 0.9),
        break_step: between(-0.5, 1.0),
        lowest_plain: Key::new(between(15.0, 33.0) as i32),
        ..KeyboardModel::default()
    });
    std::iter::once(KeyboardModel::default())
        .chain(made_up)
        .collect()
}

fn reblitz(piano: &KeyboardModel) -> Curve {
    let curve =
        Basis::new(piano, &[]).curve(CurveMethod::ReblitzOctaves, Temperament::Equal, 440.0);
    assert_eq!(curve.method, CurveMethod::ReblitzOctaves, "refused");
    curve
}

/// Beats a second of partial `partials.0` of key `lower` against partial `partials.1` of a key `up` above it: positive when wide.
fn beats(curve: &Curve, lower: i32, up: i32, partials: (u32, u32)) -> f64 {
    let key = |n| Key::new(n).expect("a key");
    curve.beats(BeatPair {
        lower: key(lower),
        upper: key(lower + up),
        partials,
    })
}

/// The same in cents.
fn cents(curve: &Curve, lower: i32, up: i32, partials: (u32, u32)) -> f64 {
    let at = curve.partial_frequency(Key::new(lower).expect("a key"), partials.0);
    1200.0 * (1.0 + beats(curve, lower, up, partials) / at).log2()
}

#[test]
fn it_is_what_the_book_describes() {
    for (i, piano) in pianos().iter().enumerate() {
        let c = reblitz(piano);
        let is = |what: &str, got: f64, low: f64, high: f64| {
            assert!(
                (low..=high).contains(&got),
                "piano {i}: {what} is {got:.2}, not {low} to {high}"
            );
        };
        is(
            "A4",
            c.partial_frequency(Key::new(49).unwrap(), 1),
            439.9999,
            440.0001,
        );
        // the four thirds from F3 to A4 beat about 7, 9, 11 and 14 times a second, each faster than the one below
        for (lower, about) in [(33, 7.0), (37, 8.7), (41, 11.0), (45, 14.0)] {
            is(
                "a third",
                beats(&c, lower, 4, (5, 4)),
                about - 1.0,
                about + 1.0,
            );
        }
        for n in 33..45 {
            is(
                "a step between thirds",
                beats(&c, n + 1, 4, (5, 4)) - beats(&c, n, 4, (5, 4)),
                0.1,
                1.0,
            );
        }
        is("F3 to F4", cents(&c, 33, 12, (4, 2)), -0.25, 0.25);
        is("A3 to A4", cents(&c, 37, 12, (4, 2)), -0.25, 0.25);
        for n in 50..=56 {
            is(
                "an octave up to E5",
                cents(&c, n - 12, 12, (4, 2)),
                -0.5,
                0.8,
            );
            is("a fifth up to E5", cents(&c, n - 7, 7, (3, 2)), -2.5, 0.0);
            is("a fourth up to E5", cents(&c, n - 5, 5, (4, 3)), 0.0, 3.0);
        }
        for n in 57..=74 {
            is(
                "an octave up to A#6",
                cents(&c, n - 12, 12, (2, 1)),
                0.0,
                3.0,
            );
            is(
                "a twelfth up to A#6",
                cents(&c, n - 19, 19, (3, 1)),
                -2.0,
                0.3,
            );
        }
        for n in 77..=88 {
            is(
                "an octave from C#7",
                cents(&c, n - 12, 12, (2, 1)),
                -0.1,
                0.1,
            );
        }
    }
}

#[test]
fn an_older_lock_keeps_its_targets_and_gains_this_curve() {
    for piano in pianos().iter().take(20) {
        let basis = Basis::new(piano, &[]);
        let whole = basis.plan(440.0);
        let mut old = whole;
        old.curves[8] = None;
        let plain = piano.lowest_plain;
        let now = Basis::Locked(Box::new(with_newer_curves(old, plain, 440.0)));
        let was = Basis::Locked(Box::new(old));
        for method in CurveMethod::ALL {
            let curve = now.curve(method, Temperament::Equal, 440.0);
            assert_eq!(curve, basis.curve(method, Temperament::Equal, 440.0));
            if method != CurveMethod::ReblitzOctaves {
                assert_eq!(curve, was.curve(method, Temperament::Equal, 440.0));
            }
        }
    }
}
