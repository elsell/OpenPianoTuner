//! Compares the tuning methods with the JavaScript prototype they were ported from.
//!
//! `tests/fixture.txt` holds the prototype's answers for made-up pianos, written by `tools/make_reference.mjs`. To compare many
//! more, write a full set (see the script) and run `OPENTUNER_REFERENCE=/tmp/full.txt cargo test --release -- --nocapture`.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use opentuner_tuning::octave::{self, OctaveType, Sound, Verdict};
use opentuner_tuning::*;

/// Largest difference seen per quantity, and what went over its tolerance.
#[derive(Default)]
struct Report {
    worst: BTreeMap<String, (f64, f64, String)>,
    compared: usize,
    failures: Vec<String>,
}

impl Report {
    fn same<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, place: &str, got: T, want: T) {
        self.compared += 1;
        if got != want {
            self.failures
                .push(format!("{place}: {what} is {got:?}, should be {want:?}"));
        }
    }

    fn near(&mut self, what: &str, place: &str, got: f64, want: f64, tolerance: f64) {
        self.compared += 1;
        let error = (got - want).abs();
        let worst = self
            .worst
            .entry(what.to_owned())
            .or_insert((0.0, tolerance, String::new()));
        if error > worst.0 {
            (worst.0, worst.2) = (error, place.to_owned());
        }
        // `!(<=)` so that NaN on either side counts
        if !(error <= tolerance) {
            self.failures
                .push(format!("{place}: {what} is {got}, should be {want}"));
        }
    }

    /// Relative difference.
    fn close(&mut self, what: &str, place: &str, got: f64, want: f64, tolerance: f64) {
        self.near(what, place, got / want, 1.0, tolerance);
    }
}

fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|v| v.parse().expect(v))
        .collect()
}

fn key(n: f64) -> Key {
    Key::new(n as i32).expect("a key")
}

fn some_key(n: f64) -> Option<Key> {
    Key::new(n as i32)
}

/// Strings given by key, cents, B, loudness and the second they are struck, over a little noise. The script makes the same.
fn sound(seconds: f64, rate: f64, strings: &[f64]) -> Vec<f32> {
    let mut noise = 11u64;
    let mut x: Vec<f32> = (0..(seconds * rate).round() as usize)
        .map(|_| {
            noise = noise * 16807 % 2147483647;
            ((noise as f64 / 2147483647.0 - 0.5) * 0.0004) as f32
        })
        .collect();
    for string in strings.chunks(5) {
        let [n, cents, b, loudness, at] = string.try_into().expect("five numbers");
        let f0 = 440.0 * ((n - 49.0 + cents / 100.0) / 12.0).exp2();
        let tau = 4.0 * (-(n - 1.0) / 24.0).exp2();
        for k in (1..=30).map(f64::from) {
            let f = k * f0 * (1.0 + b * k * k).sqrt();
            if f > (0.45 * rate).min(12000.0) {
                break;
            }
            let (a, w) = (loudness / k.powf(0.9), TAU * f / rate);
            let d = 1.0 / (rate * tau / (1.0 + 0.12 * k));
            for (j, x) in x[(at * rate).round() as usize..].iter_mut().enumerate() {
                let j = j as f64;
                let rise = (j / (0.001 * rate)).min(1.0);
                *x = (f64::from(*x) + a * (-j * d).exp() * rise * (w * j + k).sin()) as f32;
            }
        }
    }
    x
}

#[derive(Default)]
struct Piano {
    name: String,
    lowest_plain: Option<Key>,
    readings: Vec<Reading>,
    /// Models made so far, by string and keyboard fit.
    models: BTreeMap<(String, String), KeyboardModel>,
    /// The last curve compared.
    curve: Option<Curve>,
}

fn strike(p: &[&str]) -> Reading {
    let r = numbers(p[1]);
    let partials = numbers(p[2])
        .chunks(3)
        .map(|v| Partial {
            number: v[0] as u32,
            frequency: v[1],
            level: v[2],
            used: true,
        })
        .collect();
    Reading {
        key: key(r[0]),
        fundamental: 0.0,
        inharmonicity: r[1],
        ln_sigma: r[2],
        used: r[3] as usize,
        partials,
        top: (r[4] > 0.0).then_some(TopReading {
            inharmonicity: r[4],
            partials: r[5] as usize,
        }),
    }
}

fn compare_measure(report: &mut Report, piano: &Piano, p: &[&str]) {
    let place = format!("{} {}", piano.name, p[1]);
    let fit = StringFit::from_id(p[1]).expect("a string fit");
    let got = measure(&piano.readings, fit);
    let want = numbers(p[2]);
    report.same("keys measured", &place, got.len(), want.len() / 6);
    for (got, want) in got.iter().zip(want.chunks(6)) {
        report.same("key", &place, f64::from(got.key.number()), want[0]);
        report.close(
            "B of a string (relative)",
            &place,
            got.inharmonicity,
            want[1],
            1e-9,
        );
        report.close(
            "its ln sigma (relative)",
            &place,
            got.ln_sigma,
            want[2],
            1e-7,
        );
        report.close("its sigma (relative)", &place, got.sigma, want[3], 1e-7);
        report.close("its error (relative)", &place, got.error, want[4], 1e-7);
        report.same("strikes", &place, got.strikes as f64, want[5]);
    }
}

fn compare_model(report: &mut Report, piano: &mut Piano, p: &[&str]) {
    let place = format!("{} {} {}", piano.name, p[1], p[2]);
    let fit = StringFit::from_id(p[1]).expect("a string fit");
    let keyboard = KeyboardFit::from_id(p[2]).expect("a keyboard fit");
    let model = keyboard.fit(&measure(&piano.readings, fit), piano.lowest_plain);
    let want = numbers(p[3]);
    report.same("break", &place, model.lowest_plain, some_key(want[0]));
    report.near("step at the break", &place, model.break_step, want[1], 1e-6);
    report.same("keys fitted", &place, model.measured as f64, want[2]);
    let want = numbers(p[4]);
    // the fixture gives only every sixth key of some models
    let every = if want.len() == KEY_COUNT { 1 } else { 6 };
    for (got, want) in model.all().iter().step_by(every).zip(want) {
        report.close("B of the keyboard (relative)", &place, *got, want, 1e-7);
    }
    piano
        .models
        .insert((p[1].to_owned(), p[2].to_owned()), model);
}

fn compare_curve(report: &mut Report, piano: &mut Piano, p: &[&str]) {
    let method = CurveMethod::from_id(p[2]).expect("a curve");
    let place = format!("{} {} {}", piano.name, p[1], p[2]);
    let model = &piano.models[&("robust".to_owned(), p[1].to_owned())];
    let a4 = p[3].parse().expect("a pitch");
    let got = curve(method, model, &CurveContext::new(a4, &piano.readings));
    report.near("evening", &place, got.evened, numbers(p[4])[0], 1e-6);
    let what = format!("curve {}, cents", method.id());
    for (n, want) in numbers(p[5]).iter().enumerate() {
        report.near(&what, &place, got.cents[n], *want, 1e-6);
    }
    piano.curve = Some(got);
}

fn compare_order(report: &mut Report, curve: &Curve, p: &[&str]) {
    let order = Order::from_id(p[1]).expect("an order");
    let steps = order.steps(some_key(numbers(p[2])[0]));
    let want: Vec<&str> = p[3].split(',').collect();
    report.same("steps", p[1], steps.len(), want.len());
    for (i, (step, want)) in steps.iter().zip(want).enumerate() {
        let place = format!("{} step {}", p[1], i + 1);
        let fields: Vec<&str> = want.split_whitespace().collect();
        // the prototype tunes D4 to E4 here from keys that aren't tuned yet; the proven order has them from others
        if fields[0].parse() != Ok(step.key.number()) {
            report.same("order that differs", &place, order, Order::Thirds);
        }
        report.same(
            "checks",
            &place,
            step.checks.len(),
            fields[1].parse().expect("a count"),
        );
        let want: Vec<f64> = fields[2..].iter().filter_map(|v| v.parse().ok()).collect();
        let mut got = Vec::new();
        for check in &step.checks {
            match check.window {
                Some((slower, faster)) => got.extend([slower, check.interval, faster]),
                None => got.push(check.interval),
            }
        }
        for (pair, want) in got.iter().zip(want.chunks(5)) {
            let (a, b) = pair.partials;
            let ours =
                [pair.lower.number(), pair.upper.number(), a as i32, b as i32].map(f64::from);
            report.same("interval", &place, &ours[..], &want[..4]);
            report.near("beats a second", &place, curve.beats(*pair), want[4], 1e-6);
        }
    }
}

fn compare_raise(report: &mut Report, p: &[&str]) {
    let rule = RaiseRule::from_id(p[1]).expect("a rule");
    let place = format!("raise {} {}", p[1], p[2]);
    let settings: Vec<&str> = p[2].split(' ').collect();
    let offsets: Vec<Option<f64>> = p[3].split(' ').map(|v| v.parse().ok()).collect();
    let flags = |text: &str| -> PerKey<bool> {
        let flags: Vec<bool> = text.chars().map(|c| c == '1').collect();
        flags.try_into().expect("88 flags")
    };
    let options = RaiseOptions {
        lowest_plain: some_key(numbers(settings[0])[0]),
        piano: if settings[1] == "upright" {
            PianoKind::Upright
        } else {
            PianoKind::Grand
        },
        cap: RaiseCap::from_id(settings[2]).expect("a cap"),
        tuned: flags(p[4]),
    };
    let plan = raise(rule, &offsets.try_into().expect("88 offsets"), &options).expect("a plan");
    report.near("raise, median", &place, plan.median, numbers(p[5])[0], 1e-6);
    report.same("capped", &place, plan.capped, flags(p[6]));
    for (got, want) in plan.over.iter().zip(numbers(p[7])) {
        report.near("raise, cents past the target", &place, *got, want, 1e-6);
    }
}

fn compare_partials(report: &mut Report, p: &[&str]) {
    let s = numbers(p[1]);
    let place = format!("strike of key {}", s[3]);
    let x = sound(s[0], s[1], &numbers(p[2]));
    let k = key(s[3]);
    let got = read_partials(&x, s[1], s[2] as usize, k, Some(s[4]), None).expect("a reading");
    let want = numbers(p[3]);
    // cents of partial 1, and cents of partial 8
    let cents = 1200.0 * (got.fundamental / want[0]).log2();
    report.near("fundamental read, cents", &place, cents, 0.0, 1e-6);
    report.close(
        "B read (relative)",
        &place,
        got.inharmonicity,
        want[1],
        1e-6,
    );
    report.close(
        "its ln sigma read (relative)",
        &place,
        got.ln_sigma,
        want[2],
        1e-6,
    );
    report.same("partials used", &place, got.used as f64, want[3]);
    report.same("partials", &place, got.partials.len(), (want.len() - 4) / 4);
    for (got, want) in got.partials.iter().zip(want[4..].chunks(4)) {
        report.same("partial", &place, f64::from(got.number), want[0]);
        let cents = 1200.0 * (got.frequency / want[1]).log2();
        report.near("partials read, cents", &place, cents, 0.0, 1e-6);
        report.near("their level, dB", &place, got.level, want[2], 1e-5);
        report.same("used", &place, got.used, want[3] == 1.0);
    }
    let top = read_top(&x, s[1], s[2] as usize, k, s[4], None);
    report.same("longer look", &place, top.is_some(), p[4] != "none");
    if let Some(top) = top {
        let want = numbers(p[4]);
        report.close(
            "B of the longer look (relative)",
            &place,
            top.inharmonicity,
            want[0],
            1e-6,
        );
        report.same("its partials", &place, top.partials as f64, want[1]);
    }
}

fn compare_octave(report: &mut Report, p: &[&str]) {
    let s = numbers(p[1]);
    let place = format!("octave {} {}", p[1], p[2]);
    let x = sound(s[0], s[1], &numbers(p[2]));
    let heard = octave::hear(
        &Sound {
            audio: &x,
            sample_rate: s[1],
            onset: s[2] as usize,
            end: (s[5] > 0.0).then_some(s[5] as usize),
            heard: key(s[3]),
            frequency: s[4],
        },
        None,
    );
    report.same("octave", &place, heard.is_some(), p[3] != "none");
    let Some(got) = heard else { return };
    let all: Vec<&str> = p[3].split(' ').collect();
    let want = numbers(&all[..11].join(" "));
    report.same("lower key", &place, f64::from(got.lower.number()), want[0]);
    report.near("octave probability", &place, got.confidence, want[1], 1e-6);
    report.close(
        "B of the lower note (relative)",
        &place,
        got.lower_inharmonicity,
        want[2],
        1e-6,
    );
    report.close(
        "B of the upper note (relative)",
        &place,
        got.upper_inharmonicity,
        want[3],
        1e-6,
    );
    report.near("octave width, cents", &place, got.width, want[4], 1e-6);
    report.near(
        "its sigma, rounded",
        &place,
        got.width_sigma,
        want[5],
        0.00501,
    );
    report.same("lower partials", &place, got.lower_partials as f64, want[6]);
    report.same("upper partials", &place, got.upper_partials as f64, want[7]);
    for (pair, want) in OctaveType::ALL.into_iter().zip(&want[8..]) {
        report.near(
            "still width, rounded",
            &place,
            got.still_width(pair),
            *want,
            0.00501,
        );
    }
    report.same("pairs", &place, got.pairs.len(), all[11..].len() / 6);
    for (got, want) in got.pairs.iter().zip(all[11..].chunks(6)) {
        let numbers = numbers(&want[1..5].join(" "));
        report.same("pair", &place, got.pair.name(), want[0]);
        report.near(
            "pair, Hz, rounded",
            &place,
            got.lower_frequency,
            numbers[0],
            0.000501,
        );
        report.near(
            "pair, Hz, rounded",
            &place,
            got.upper_frequency,
            numbers[1],
            0.000501,
        );
        report.near(
            "pair, beats, rounded",
            &place,
            got.beats,
            numbers[2],
            0.00501,
        );
        report.near(
            "pair, sigma, rounded",
            &place,
            got.sigma,
            numbers[3],
            0.00501,
        );
        report.same("timed", &place, got.is_timed, want[5] == "envelope");
    }
    // the prototype judges the numbers after rounding them
    let mut got = got;
    let rounded = |v: f64| -> f64 { format!("{v:.2}").parse().expect("a number") };
    // and shows an exact half rounded up
    let shown = |v: f64| {
        if (v * 4.0).fract() == 0.0 {
            v + 0.001
        } else {
            v
        }
    };
    for pair in &mut got.pairs {
        (pair.beats, pair.sigma) = (rounded(pair.beats), rounded(pair.sigma));
    }
    let words = |(pair, verdict): &(OctaveType, Verdict)| match *verdict {
        Verdict::Still => format!("{} pure", pair.name()),
        Verdict::Wide { beats } => format!("{} wide {:.1} bps", pair.name(), shown(beats)),
        Verdict::Narrow { beats } => format!("{} narrow {:.1} bps", pair.name(), shown(beats)),
    };
    let got: Vec<String> = got.verdict().iter().map(words).collect();
    report.same("verdict", &place, got.join(", ").as_str(), p[4]);
}

fn past_id(t: PastTemperament) -> &'static str {
    match t {
        PastTemperament::Known(t) => t.id(),
        PastTemperament::SixthCommaMeantone => "mean6",
        PastTemperament::NoneOfThese => "other",
    }
}

fn compare_past(report: &mut Report, at: usize, p: &[&str]) {
    let place = format!("last tuning, line {at}");
    let sweep: Vec<SweptKey> = numbers(p[1])
        .chunks(3)
        .map(|v| SweptKey {
            key: key(v[0]),
            cents: v[1],
            sigma: Some(v[2]),
        })
        .collect();
    let got = match last_tuning(&sweep, &KeyboardModel::default(), None) {
        Ok(got) => got,
        Err(_) => return report.same("last tuning", &place, "none", p[2]),
    };
    let numbers_got = [
        got.scatter,
        got.level,
        got.a4_now,
        got.a4_then.0,
        got.a4_then.1,
        got.family_probability,
        got.plain_probability,
        got.air_cents,
        got.air_sigma,
    ];
    for (got, want) in numbers_got.iter().zip(numbers(p[2])) {
        report.near("last tuning, numbers", &place, *got, want, 1e-6);
    }
    let family = |f: Option<TemperamentFamily>| f.map_or("-", TemperamentFamily::id);
    let ruled_out: Vec<&str> = got.ruled_out.iter().map(|f| f.id()).collect();
    let ruled_out = if ruled_out.is_empty() {
        "-".to_owned()
    } else {
        ruled_out.join(",")
    };
    let stretch = match got.stretch {
        Some(PastStretch::None) => "none",
        Some(PastStretch::Stretched) => "stretched",
        None => "-",
    };
    let air = match got.air {
        Some(Air::Wetter) => "wetter",
        Some(Air::Drier) => "drier",
        None => "-",
    };
    let says = [
        family(got.family),
        family(got.likely),
        stretch,
        air,
        &ruled_out,
    ]
    .join(" ");
    report.same("what it says", &place, says.as_str(), p[3]);
    let families = got.families.iter().map(|f| f.1).chain([got.none_of_these]);
    for (got, want) in families.zip(numbers(p[4])) {
        report.near("last tuning, probabilities", &place, got, want, 1e-6);
    }
    let best: Vec<&str> = p[5].split(' ').collect();
    for (got, want) in got.temperaments.iter().zip(best.chunks(2)) {
        let chance: f64 = want[1].parse().expect("a probability");
        // below this the order is arbitrary
        if chance > 1e-9 {
            report.same("temperament", &place, past_id(got.0), want[0]);
        }
        report.near("last tuning, probabilities", &place, got.1, chance, 1e-6);
    }
    let moved = numbers(p[6]);
    report.same(
        "strings that moved",
        &place,
        got.moved.len(),
        moved.len() / 3,
    );
    for (got, want) in got.moved.iter().zip(moved.chunks(3)) {
        report.same(
            "string that moved",
            &place,
            f64::from(got.key.number()),
            want[0],
        );
        report.near("how far, cents", &place, got.cents, want[1], 1e-6);
        report.near("how sure", &place, got.score, want[2], 1e-6);
    }
}

#[test]
fn agrees_with_the_prototype() {
    let text = match std::env::var("OPENTUNER_REFERENCE") {
        Ok(path) => std::fs::read_to_string(path).expect("the reference file"),
        Err(_) => include_str!("fixture.txt").to_owned(),
    };
    let mut report = Report::default();
    let mut piano = Piano::default();
    for (i, text) in text.lines().enumerate() {
        let p: Vec<&str> = text.split('|').collect();
        match p[0] {
            "piano" => {
                piano = Piano {
                    name: p[1].to_owned(),
                    lowest_plain: some_key(numbers(p[2])[0]),
                    ..Piano::default()
                }
            }
            "strike" => piano.readings.push(strike(&p)),
            "measure" => compare_measure(&mut report, &piano, &p),
            "model" => compare_model(&mut report, &mut piano, &p),
            "unsure" => {
                let model = &piano.models[&(p[1].to_owned(), "section".to_owned())];
                let got = model.uncertainty.expect("only written when there is one");
                for (got, want) in got.iter().zip(numbers(p[2])) {
                    report.near(
                        "doubt about unstruck keys, cents",
                        &piano.name,
                        *got,
                        want,
                        1e-6,
                    );
                }
            }
            "curve" => compare_curve(&mut report, &mut piano, &p),
            "temper" => {
                let temperament = Temperament::from_id(p[1]).expect("a temperament");
                let curve = piano
                    .curve
                    .as_ref()
                    .expect("a curve")
                    .with_temperament(temperament);
                for (got, want) in curve.cents.iter().zip(numbers(p[2])) {
                    report.near("temperaments, cents", p[1], *got, want, 1e-6);
                }
            }
            "order" => compare_order(&mut report, piano.curve.as_ref().expect("a curve"), &p),
            "raise" => compare_raise(&mut report, &p),
            "partials" => compare_partials(&mut report, &p),
            "octave" => compare_octave(&mut report, &p),
            "past" => compare_past(&mut report, i + 1, &p),
            other => panic!("line {}: {other}", i + 1),
        }
    }
    for (what, (error, tolerance, place)) in &report.worst {
        println!("{what:<40} {error:>9.1e} of {tolerance:.0e}  {place}");
    }
    println!(
        "{} compared, {} differ",
        report.compared,
        report.failures.len()
    );
    let shown = report.failures.len().min(60);
    assert!(
        report.failures.is_empty(),
        "\n{}",
        report.failures[..shown].join("\n")
    );
}
