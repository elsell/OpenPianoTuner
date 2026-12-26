//! Compares the engine with the JavaScript prototype it was ported from.
//!
//! `tests/fixture.txt` holds the prototype's answers to a fixed set of sounds, written by `tools/make_reference.mjs`. The
//! sounds are recipes, rebuilt here with the engine's own test piano. To compare everything on the prototype's own
//! samples instead, write a full set (see the script) and run
//! `OPENTUNER_REFERENCE=/tmp/dir cargo test --release -- --nocapture`.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use opentuner_dsp::*;

/// Keys less likely than this are far from any bar.
const IMPROBABLE: f64 = 0.01;

/// Largest difference seen per quantity, and what went over its tolerance.
#[derive(Default)]
struct Report {
    worst: BTreeMap<&'static str, (f64, f64, String)>,
    compared: usize,
    /// Probabilities that differ by a tie, see [`Report::probability`].
    ties: usize,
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

    fn near(&mut self, what: &'static str, place: &str, got: f64, want: &str, tolerance: f64) {
        self.compared += 1;
        let want: f64 = want.parse().unwrap_or(f64::NAN);
        let error = (got - want).abs();
        let worst = self
            .worst
            .entry(what)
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

    fn near_if(
        &mut self,
        what: &'static str,
        place: &str,
        got: Option<f64>,
        want: &str,
        tolerance: f64,
    ) {
        match got {
            Some(got) => self.near(what, place, got, want, tolerance),
            None => self.same(what, place, "-", want),
        }
    }

    /// Probabilities agree to one part in a million, except for ties.
    ///
    /// Saliences move in steps of 0.1, some trees split exactly on such a step, and the four most salient keys are picked
    /// from many equal ones. A rounding error of 1e-16 in the prototype's FFT can then send a key down another branch, or
    /// have another hopeless key judged beside the right one. The effect is under 2 % of a probability, or on a key that
    /// has none to speak of. These are counted and must stay rare; the decisions themselves are always compared exactly.
    fn probability(&mut self, place: &str, got: f64, want: &str) {
        let want: f64 = want.parse().unwrap_or(f64::NAN);
        let error = (got / want - 1.0).abs();
        if error > 1e-6 && (error < 0.02 || got.max(want) < IMPROBABLE) {
            self.compared += 1;
            self.ties += 1;
        } else {
            self.near("probability (relative)", place, got / want, "1", 1e-6);
        }
    }

    fn merge(&mut self, other: Report) {
        self.compared += other.compared;
        self.ties += other.ties;
        self.failures.extend(other.failures);
        for (what, seen) in other.worst {
            let worst = self.worst.entry(what).or_insert_with(|| seen.clone());
            if seen.0 > worst.0 {
                *worst = seen;
            }
        }
    }
}

fn num<T: std::str::FromStr>(word: &str) -> T {
    word.parse()
        .unwrap_or_else(|_| panic!("not a number: {word}"))
}

fn key(number: i32) -> Key {
    Key::new(number).unwrap_or_else(|| panic!("no key {number}"))
}

/// The same tunings as in the script.
fn tuning(name: &str) -> Tuning {
    let mut t = Tuning::equal(440.0);
    match name {
        "equal" => {}
        "stretched" => {
            t.a4 = 441.5;
            for k in Key::all() {
                let d = (f64::from(k.number()) - 49.0) / 39.0;
                t.stretch_cents[k.index()] = if d > 0.0 { 24.0 * d * d } else { -16.0 * d * d };
            }
        }
        "measured" => {
            t.reference = CentsReference::NominalFundamental;
            for k in Key::all() {
                let (n, d) = (f64::from(k.number()), f64::from(k.number()) - 49.0);
                t.stretch_cents[k.index()] = if d == 0.0 {
                    0.0
                } else {
                    0.004 * d * d * d.signum()
                };
                t.inharmonicity[k.index()] = Some(typical_inharmonicity(n) * (1.0 + 0.1 * n.sin()));
            }
        }
        _ => panic!("unknown tuning {name}"),
    }
    t
}

fn mix(x: &mut [f32], at: usize, sound: impl IntoIterator<Item = f64>) {
    for (sample, v) in x.iter_mut().skip(at).zip(sound) {
        *sample = (f64::from(*sample) + v) as f32;
    }
}

/// Adds one recipe to a sound; the script has the same ones.
fn play(x: &mut [f32], sr: f64, recipe: &[&str]) {
    let v = |i: usize| num::<f64>(recipe[i]);
    let start = |i: usize| (v(i) * sr + 0.5).floor() as usize;
    match recipe[0] {
        "room" => {
            let (mut seed, amplitude) = (num::<u64>(recipe[1]), v(2));
            let hiss = std::iter::repeat_with(|| {
                seed = seed * 16807 % 2_147_483_647;
                (seed as f64 / 2_147_483_647.0 - 0.5) * amplitude
            });
            mix(x, 0, hiss.take(x.len()).collect::<Vec<_>>());
        }
        "piano" => {
            let frequency = 440.0 * ((v(2) - 49.0) / 12.0).exp2();
            let note = SynthNote {
                frequency,
                strings: recipe[5..].iter().map(|s| num(s)).collect(),
                amplitude: v(3),
            };
            mix(
                x,
                start(1),
                synthesize(&[note], sr, v(4)).into_iter().map(f64::from),
            );
        }
        "noise" => {
            let kind = match recipe[2] {
                "hum" => DemoNoise::Hum,
                "whistle" => DemoNoise::Whistle,
                "knock" => DemoNoise::Knock,
                "voice" => DemoNoise::Voice,
                other => panic!("unknown noise {other}"),
            };
            let gain = v(4);
            mix(
                x,
                start(1),
                synthesize_noise(kind, sr, num(recipe[3]))
                    .into_iter()
                    .map(|s| f64::from(s) * gain),
            );
        }
        "turn" => {
            use std::f64::consts::PI;
            let [number, cents, from, rate, off, seconds] = [2, 3, 4, 5, 6, 7].map(v);
            let f = 440.0 * ((number - 49.0 + cents / 100.0) / 12.0).exp2();
            let b = typical_inharmonicity(number);
            for k in (1..=8).map(f64::from) {
                let fk = f * k * (1.0 + b * k * k).sqrt();
                if fk > 8000.0 {
                    break;
                }
                let mut phase = k;
                let sound = (0..(seconds * sr + 0.5).floor() as usize).map(|i| {
                    let t = i as f64 / sr;
                    let turned = (t - from).max(0.0) * rate;
                    phase += 2.0 * PI * fk * (turned / 1200.0).exp2() / sr;
                    let damper = if t > off {
                        (-(t - off) / 0.03).exp()
                    } else {
                        1.0
                    };
                    0.2 / k
                        * (-t * (0.4 + 0.1 * k)).exp()
                        * (1.0 - (-t / 0.001).exp())
                        * damper
                        * phase.sin()
                });
                mix(x, start(1), sound);
            }
        }
        other => panic!("unknown recipe {other}"),
    }
}

struct Case<'a> {
    name: &'a str,
    sample_rate: f64,
    len: usize,
    lines: Vec<Vec<&'a str>>,
}

/// Rebuilds or loads the sound of a case, checking the test piano against the prototype's samples when they are there.
fn sound_of(case: &Case, folder: Option<&PathBuf>, report: &mut Report) -> Vec<f32> {
    let recipes: Vec<&[&str]> = case
        .lines
        .iter()
        .filter(|l| l[0] == "sound")
        .map(|l| &l[1..])
        .collect();
    let mut x = vec![0f32; case.len];
    for recipe in &recipes {
        play(&mut x, case.sample_rate, recipe);
    }
    let Some(folder) = folder else { return x };
    let bytes = std::fs::read(folder.join(format!("{}.f32", case.name)))
        .expect("the sound was written with the answers");
    let theirs: Vec<f32> = bytes
        .as_chunks()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    if !recipes.is_empty() {
        let error = x
            .iter()
            .zip(&theirs)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        report.near("test piano sample", case.name, f64::from(error), "0", 1e-6);
    }
    theirs
}

fn check_case(case: &Case, folder: Option<&PathBuf>) -> Report {
    let mut report = Report::default();
    let r = &mut report;
    let x = sound_of(case, folder, r);
    let s = case
        .lines
        .iter()
        .find(|l| l[0] == "settings")
        .expect("settings");
    let mut settings = DetectorSettings::new(tuning(s[1]));
    settings.model = if s[2] == "net" {
        StrikeModel::Net
    } else {
        StrikeModel::Trees
    };
    settings.lock = Key::new(num(s[3]));
    settings.follow = s[5] == "1";
    settings.test_piano = s[6] == "1";
    settings.strike_seconds = num(s[7]);
    let mut detector = Detector::new(case.sample_rate, settings);
    detector.set_recent(Key::new(num(s[4])));
    // chunks of an awkward size: the answers must not depend on it
    let mut events = Vec::new();
    for chunk in x.chunks(777) {
        detector.push(chunk, &mut events);
    }
    detector.flush(&mut events);

    let (mut frames, mut onsets, mut sustained, mut strikes, mut follows, mut needles) =
        (vec![], vec![], vec![], vec![], vec![], vec![]);
    for event in events {
        match event {
            Event::Frame { flux, threshold } => frames.push((flux, threshold)),
            Event::Onset(o) => onsets.push(o),
            Event::Sustained { onset } => sustained.push(onset),
            Event::Strike(s) => strikes.push(*s),
            Event::Follow(f) => follows.push(f),
            Event::Needle(n) => needles.push(n),
        }
    }
    for l in &case.lines {
        let place = || format!("{} {} {}", case.name, l[0], l.get(1).unwrap_or(&""));
        let index = || num::<usize>(l[1]);
        match l[0] {
            "count" => {
                let counts = [
                    frames.len(),
                    onsets.len(),
                    sustained.len(),
                    strikes.len(),
                    follows.len(),
                    needles.len(),
                ]
                .map(|c| c.to_string());
                r.same(
                    "number of frames, onsets, sustained, strikes, follow events, needles",
                    &place(),
                    counts.join(" "),
                    l[1..].join(" "),
                );
            }
            "frame" => {
                let Some(f) = frames.get(index()) else {
                    continue;
                };
                r.near("flux (dB)", &place(), f.0, l[2], 1e-4);
                r.near("flux (dB)", &place(), f.1, l[3], 1e-4);
            }
            "onset" => {
                let Some(o) = onsets.get(index()) else {
                    continue;
                };
                r.same("onset", &place(), o.at, num(l[2]));
                r.near("flux (dB)", &place(), o.flux, l[3], 1e-4);
            }
            "sustained" => r.same(
                "sustained onset",
                &place(),
                sustained.get(index()).copied(),
                Some(num(l[2])),
            ),
            "strike" | "reasons" | "judged" | "candidates" | "features" | "read" => {
                if let Some(strike) = strikes.get(index()) {
                    check_strike(strike, l, &place(), r);
                }
            }
            "follow" => {
                if let Some(event) = follows.get(index()) {
                    check_follow(event, l, &place(), r);
                }
            }
            "needle" => {
                let Some(f) = needles.get(index()) else {
                    continue;
                };
                r.same("needle time", &place(), f.at, num(l[2]));
                r.near(
                    "needle frequency (relative)",
                    &place(),
                    f.pitch.frequency / num::<f64>(l[3]),
                    "1",
                    1e-7,
                );
                r.near("needle quality", &place(), f.pitch.quality, l[4], 1e-7);
                r.near("needle level", &place(), f.rms, l[5], 1e-7);
                r.same("needle key", &place(), f.key.number(), num(l[6]));
                r.near_if("needle cents", &place(), f.cents, l[7], 0.01);
            }
            _ => {}
        }
    }
    report
}

fn check_strike(strike: &Strike, l: &[&str], place: &str, r: &mut Report) {
    let (info, analysis) = (&strike.segment.info, &strike.analysis);
    let option = |v: Option<usize>| v.map_or("-".to_owned(), |v| v.to_string());
    match l[0] {
        "strike" => {
            let stage = if info.stage == Stage::Early {
                "early"
            } else {
                "final"
            };
            let got = [
                stage.to_owned(),
                info.onset.to_string(),
                strike.segment.audio.len().to_string(),
                option(info.next_onset),
                option(info.beat_end),
            ];
            r.same("segment", place, got.join(" "), l[2..7].join(" "));
            r.near("flux (dB)", place, info.flux, l[7], 1e-4);
            r.same("busy", place, info.busy, num(l[8]));
        }
        "reasons" => {
            let got: Vec<String> = analysis
                .reasons
                .iter()
                .map(|r| r.to_string().replace(' ', "_"))
                .collect();
            r.same(
                "reasons",
                place,
                if got.is_empty() {
                    "-".to_owned()
                } else {
                    got.join(";")
                },
                l[2].to_owned(),
            );
        }
        "read" => {
            let Some(read) = &analysis.reading else {
                return r.same("reading", place, "none", "one");
            };
            let (partial, beating) = (num::<usize>(l[3]), num::<usize>(l[10]));
            r.same(
                "partial read, and partial beating",
                place,
                (read.partial, read.unison.partial),
                (partial, beating),
            );
            r.near(
                "frequency (relative)",
                place,
                read.frequency / num::<f64>(l[2]),
                "1",
                1e-7,
            );
            r.near(
                "frequency (relative)",
                place,
                read.partial_frequency / num::<f64>(l[4]),
                "1",
                1e-7,
            );
            r.near("strike cents", place, read.cents, l[5], 0.01);
            r.near_if("strike sigma (cents)", place, read.sigma, l[6], 0.01);
            r.near(
                "frequency (relative)",
                place,
                read.target / num::<f64>(l[7]),
                "1",
                1e-7,
            );
            r.near("beat depth (dB)", place, read.unison.depth, l[8], 1e-4);
            r.near("beat rate", place, read.unison.rate, l[9], 1e-6);
            r.near("beat share", place, read.unison.share, l[11], 1e-5);
            r.near(
                "beat spread (cents)",
                place,
                read.unison.spread_cents,
                l[12],
                1e-4,
            );
            r.near("seconds", place, read.unison.seconds, l[13], 1e-6);
            r.near("seconds", place, read.seconds, l[14], 1e-6);
            r.near("strike cents", place, read.score(), l[15], 0.01);
        }
        _ => {
            let Some(j) = &analysis.judgement else {
                return r.same("judgement", place, "none", "one");
            };
            match l[0] {
                "judged" => {
                    r.same("key", place, j.key.name().as_str(), l[2]);
                    r.probability(place, j.probability, l[3]);
                    r.near("bar", place, j.bar, l[4], 0.0);
                    r.same("model", place, j.model == StrikeModel::Net, l[5] == "net");
                    r.near("salience", place, j.salience, l[6], 1e-6);
                    r.near("level differences (dB)", place, j.evidence.rise, l[7], 1e-5);
                    r.near(
                        "level differences (dB)",
                        place,
                        j.evidence.late_rise.clamp(-20.0, 40.0),
                        l[8],
                        1e-5,
                    );
                    r.same(
                        "partials early and late",
                        place,
                        (j.evidence.early, j.evidence.late),
                        (num(l[9]), num(l[10])),
                    );
                    r.near_if(
                        "level differences (dB)",
                        place,
                        j.evidence.decay,
                        l[11],
                        1e-5,
                    );
                    r.near("drift (cents)", place, j.evidence.drift, l[12], 1e-4);
                    r.same(
                        "rule key and partials",
                        place,
                        (j.rule_key.number(), j.partials.len()),
                        (num(l[13]), num(l[14])),
                    );
                    if j.probability >= IMPROBABLE {
                        r.same(
                            "number of candidates",
                            place,
                            j.candidates.len(),
                            num(l[15]),
                        );
                    }
                }
                "candidates" => {
                    for want in &l[2..] {
                        let want: Vec<&str> = want.split(':').collect();
                        let Some(c) = j.candidates.iter().find(|c| c.key.number() == num(want[0]))
                        else {
                            r.ties += 1;
                            r.same(
                                "missing candidate is improbable",
                                place,
                                num::<f64>(want[1]) < IMPROBABLE,
                                true,
                            );
                            continue;
                        };
                        r.probability(place, c.probability, want[1]);
                        r.near("salience", place, c.salience, want[2], 1e-6);
                        if want[3] != "-" {
                            r.same("failed rules", place, c.gates.len(), num(want[3]));
                        }
                    }
                }
                _ => {
                    // the last five only compare the candidates with each other, so a tie moves them
                    for (got, want) in j.features.iter().zip(&l[2..]).take(FEATURE_COUNT - 5) {
                        r.near("features", place, *got, want, 1e-4);
                    }
                }
            }
        }
    }
}

fn check_follow(event: &FollowEvent, l: &[&str], place: &str, r: &mut Report) {
    let (kind, strike) = match event {
        FollowEvent::Fast(s) => ("fast", Some(s)),
        FollowEvent::Refined(s) => ("refine", Some(s)),
        FollowEvent::Rough(s) => ("rough", Some(s)),
        FollowEvent::Live(_) => ("live", None),
        FollowEvent::Back { .. } => ("back", None),
        FollowEvent::Skipped { .. } => ("skip", None),
    };
    if kind != l[2] {
        return r.same("follow event", place, kind, l[2]);
    }
    if let Some(s) = strike {
        r.same("onset followed", place, s.onset, num(l[3]));
        r.near("follow cents", place, s.cents, l[4], 0.01);
        r.near("follow sigma (cents)", place, s.sigma, l[5], 0.01);
        r.near("follow wobble (cents)", place, s.wobble, l[6], 0.01);
        r.near("seconds", place, s.latency, l[7], 1e-6);
    }
    match event {
        FollowEvent::Live(live) => {
            r.same("time", place, live.at, num(l[3]));
            for (got, want) in [live.cents, live.window_cents].into_iter().zip(&l[4..]) {
                r.near("follow cents", place, got, want, 0.01);
            }
            r.near("follow sigma (cents)", place, live.sigma, l[6], 0.01);
            r.near("follow wobble (cents)", place, live.wobble, l[7], 0.01);
            r.near("follow SNR (dB)", place, live.snr, l[8], 1e-4);
            r.near(
                "frequency (relative)",
                place,
                live.frequency / num::<f64>(l[9]),
                "1",
                1e-7,
            );
            r.near("seconds", place, live.window, l[10], 1e-6);
        }
        FollowEvent::Back { cents, cause } => {
            r.near("follow cents", place, *cents, l[3], 0.01);
            r.same(
                "cause",
                place,
                *cause == StepBack::Released,
                l[4] == "release",
            );
        }
        FollowEvent::Skipped { onset, why } => {
            r.same("onset skipped", place, *onset, num(l[3]));
            let why = match why {
                NotFollowed::WeakPartial(_) => "partial",
                NotFollowed::NotRising(_) => "partials",
                NotFollowed::OddPartialsMissing => "odd",
                NotFollowed::NoSecondPartial => "no",
                NotFollowed::LowerNote(_) => "a",
            };
            r.same("why skipped", place, why, l[4]);
        }
        _ => {}
    }
}

/// The parts used on their own: beat wave, interval checks and piano recognition.
fn check_parts(lines: &[Vec<&str>], wave_sound: Option<(f64, Vec<f32>)>, r: &mut Report) {
    if let Some((sr, x)) = wave_sound {
        let mut wave = BeatWave::new(sr, 262.0);
        x.chunks(1000).for_each(|c| wave.push(c));
        let first: Vec<WaveColumn> = wave.columns().collect();
        wave.set_frequency(1311.5);
        let second: Vec<WaveColumn> = wave.columns().collect();
        for l in lines.iter().filter(|l| l[0] == "wave") {
            let column = if l[1] == "262" { &first } else { &second }[num::<usize>(l[2])];
            r.near("beat wave", "wave", f64::from(column.min), l[3], 1e-7);
            r.near("beat wave", "wave", f64::from(column.max), l[4], 1e-7);
        }
    }
    let t = tuning("stretched");
    for l in lines.iter().filter(|l| l[0] == "check") {
        let place = l[..3].join(" ");
        let (lower, upper) = (key(num(l[1])), key(num(l[2])));
        let checks = interval_checks(upper, &t, &[None; KEY_COUNT]);
        let check = checks
            .iter()
            .find(|c| c.lower == lower)
            .expect("the interval is offered");
        r.near("expected beats", &place, check.expected, l[3], 1e-6);
        r.same("wide", &place, check.is_wide, l[4] == "1");
        r.near(
            "frequency (relative)",
            &place,
            check.frequency / num::<f64>(l[5]),
            "1",
            1e-7,
        );
        let sr = 44100.0;
        let mut x = vec![0f32; 3 * 44100];
        for (key, cents) in [(l[1], l[6]), (l[2], l[7])] {
            play(&mut x, sr, &["piano", "0.3", key, "0.2", "2.8", cents]);
        }
        let info = SegmentInfo {
            stage: Stage::Final,
            onset: 0,
            pre_roll: 15435,
            next_onset: None,
            beat_end: None,
            flux: 0.0,
            busy: 0,
        };
        let reading = read_interval(&Segment { info, audio: x }, sr, check).expect("long enough");
        r.near("interval beats", &place, reading.rate, l[8], 1e-6);
        r.near("beat depth (dB)", &place, reading.depth, l[9], 1e-4);
        r.near("beat share", &place, reading.share, l[10], 1e-5);
        let (verdict, sharp) = match reading.verdict {
            IntervalVerdict::Right => ("right", false),
            IntervalVerdict::NotHeard => ("unheard", false),
            IntervalVerdict::TooSlowToTime => ("slow", false),
            IntervalVerdict::Off {
                faster,
                upper_sharp,
            } => (if faster { "faster" } else { "slower" }, upper_sharp),
        };
        r.same(
            "interval verdict",
            &place,
            (verdict, sharp, reading.is_slow),
            (l[11], l[12] == "1", l[13] == "1"),
        );
        r.near("seconds", &place, reading.seconds, l[14], 1e-6);
    }

    let mut sets: HashMap<&str, Vec<(u32, StringReading)>> = HashMap::new();
    for l in lines.iter().filter(|l| l[0] == "string") {
        let ln_sigma = Some(num::<f64>(l[7])).filter(|s| *s > 0.0);
        let reading = StringReading {
            key: key(num(l[3])),
            inharmonicity: num(l[4]),
            frequency: num(l[5]),
            partials: num(l[6]),
            ln_sigma,
        };
        sets.entry(l[1]).or_default().push((num(l[2]), reading));
    }
    let strikes = |name: &str| -> Vec<StringReading> { sets[name].iter().map(|s| s.1).collect() };
    for l in lines {
        let place = l.join(" ");
        if l[0] == "piano" {
            let (verdict, all) = check_loaded_piano(&strikes(l[1]), &sets[l[2]]);
            let (kind, odd) = match verdict {
                LoadedPiano::Fits => ("fits", "-".to_owned()),
                LoadedPiano::Other => ("other", "-".to_owned()),
                LoadedPiano::Mixed(visits) => (
                    "mixed",
                    visits
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                ),
            };
            r.same(
                "which piano",
                &place,
                (kind, odd.as_str(), all.keys.len(), all.odd),
                (l[3], l[7], num(l[5]), num(l[6])),
            );
            r.near("which piano evidence", &place, all.evidence, l[4], 1e-6);
        } else if l[0] == "named" {
            let others = ["A", "B", "C"].map(|name| (name, strikes(name)));
            r.same(
                "piano named",
                &place,
                recognise_piano(&strikes(l[1]), &others).unwrap_or("-"),
                l[2],
            );
        }
    }
}

#[test]
fn matches_the_prototype() {
    let folder = std::env::var_os("OPENTUNER_REFERENCE").map(PathBuf::from);
    let text = match &folder {
        Some(folder) => std::fs::read_to_string(folder.join("cases.txt")).expect("cases.txt"),
        None => include_str!("fixture.txt").to_owned(),
    };
    let (mut cases, mut parts): (Vec<Case>, Vec<Vec<&str>>) = Default::default();
    let mut open = false;
    for words in text.lines().map(|l| l.split(' ').collect::<Vec<_>>()) {
        match words[0] {
            "case" => {
                cases.push(Case {
                    name: words[1],
                    sample_rate: num(words[2]),
                    len: num(words[3]),
                    lines: vec![],
                });
                open = true;
            }
            "end" => open = false,
            _ if open => cases.last_mut().expect("a case is open").lines.push(words),
            _ => parts.push(words),
        }
    }

    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut report = Report::default();
    std::thread::scope(|scope| {
        let work = || {
            let mut report = Report::default();
            while let Some(case) =
                cases.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
            {
                report.merge(check_case(case, folder.as_ref()));
            }
            report
        };
        let workers: Vec<_> = (0..std::thread::available_parallelism().map_or(2, usize::from))
            .map(|_| scope.spawn(work))
            .collect();
        workers
            .into_iter()
            .for_each(|w| report.merge(w.join().expect("no panic")));
    });
    let wave = cases
        .iter()
        .find(|c| c.name == "wave")
        .map(|c| (c.sample_rate, sound_of(c, folder.as_ref(), &mut report)));
    check_parts(&parts, wave, &mut report);

    println!(
        "{} streams, {} values compared, {} ties; largest differences:",
        cases.len(),
        report.compared,
        report.ties
    );
    for (what, (error, tolerance, place)) in &report.worst {
        println!("  {what:<30} {error:9.2e} (allowed {tolerance:.0e})  {place}");
    }
    report
        .failures
        .iter()
        .take(60)
        .for_each(|f| println!("{f}"));
    assert!(
        report.failures.is_empty(),
        "{} of {} values differ from the prototype",
        report.failures.len(),
        report.compared
    );
    assert!(report.ties * 500 < report.compared, "too many ties");
}
