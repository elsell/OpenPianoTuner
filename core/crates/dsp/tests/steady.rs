//! The number on the screen: steady while strings beat, quick when a pin turns. And whether the strings are heard apart.

use std::f64::consts::TAU;

use openpianotuner_dsp::*;

const RATE: f64 = 48000.0;

fn key(number: i32) -> Key {
    Key::new(number).expect("a piano key")
}
/// One strike of the test piano, half a second in.
fn strike(number: i32, strings: &[f64]) -> Vec<f32> {
    let note = SynthNote {
        frequency: Tuning::equal(440.0).target(key(number)),
        strings: strings.to_vec(),
        amplitude: 0.2,
    };
    let mut x = vec![0.0; 24000];
    x.extend(synthesize(&[note], RATE, 3.2));
    room(x)
}
/// One string whose pin is turned by `cents` over 0.3 s, a second after the strike.
fn turned(number: i32, cents: f64) -> Vec<f32> {
    let f = Tuning::equal(440.0).target(key(number));
    let b = typical_inharmonicity(f64::from(number));
    let mut x = vec![0.0; 4 * 48000];
    for k in (1..=10).map(f64::from) {
        let mut phase = k;
        for (i, v) in x[24000..].iter_mut().enumerate() {
            let t = i as f64 / RATE;
            let now = cents * ((t - 1.0) / 0.3).clamp(0.0, 1.0);
            phase += TAU * f * k * (1.0 + b * k * k).sqrt() * (now / 1200.0).exp2() / RATE;
            let loud = 0.2 / k * (-t * (0.4 + 0.1 * k)).exp() * (1.0 - (-t / 0.001).exp());
            *v += (loud * phase.sin()) as f32;
        }
    }
    room(x)
}
fn room(mut x: Vec<f32>) -> Vec<f32> {
    let mut seed = 1u64;
    for v in &mut x {
        seed = seed * 16807 % 2_147_483_647;
        *v += (seed as f32 / 2_147_483_647.0 - 0.5) * 3e-4;
    }
    x
}

/// Every number shown, at its seconds after the strike, and the reading of the whole ring.
fn listen(x: &[f32]) -> (Vec<(f64, f64)>, StrikeReading) {
    let mut settings = DetectorSettings::new(Tuning::equal(440.0));
    settings.test_piano = true;
    let mut detector = Detector::new(RATE, settings);
    let mut events = Vec::new();
    x.chunks(735).for_each(|c| detector.push(c, &mut events));
    detector.flush(&mut events);
    let (mut shown, mut whole) = (Vec::new(), None);
    let seconds = |at: i64| at as f64 / RATE - 0.5;
    for event in events {
        match event {
            Event::Needle(n) => shown.extend(n.cents.map(|c| (seconds(n.at), c))),
            Event::Follow(FollowEvent::Live(l)) => shown.push((seconds(l.at), l.cents)),
            Event::Strike(s) => whole = s.analysis.reading.or(whole),
            _ => {}
        }
    }
    (shown, whole.expect("a strike was read"))
}

#[test]
fn stays_steady_while_strings_beat() {
    for number in [28, 40, 49, 61] {
        let (shown, whole) = listen(&strike(number, &[1.0, 5.0, 2.5]));
        let ring: Vec<f64> = shown.iter().filter(|s| s.0 > 0.4).map(|s| s.1).collect();
        assert!(ring.len() > 20, "key {number}: only {} numbers", ring.len());
        let (low, high) = ring.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        println!("key {number}: {low:.2} to {high:.2}, whole {:.2}", whole.cents);
        assert!(low > 1.0 && high < 5.0, "key {number} shows {low:.2} to {high:.2}, outside its strings");
        assert!(high - low < 2.0, "key {number} swings from {low:.2} to {high:.2}");
    }
}

#[test]
fn follows_a_pin_at_once() {
    for number in [28, 40, 49, 61] {
        for cents in [-4.0, 1.5, 4.0] {
            let (shown, _) = listen(&turned(number, cents));
            let before = shown.iter().rfind(|s| s.0 < 1.0).expect("a number before").1;
            let there = shown.iter().find(|s| s.0 > 1.0 && (s.1 - before - cents).abs() < 0.3 * cents.abs());
            println!("key {number} by {cents}: there after {:.2} s", there.map_or(9.0, |s| s.0 - 1.3));
            assert!(there.is_some_and(|s| s.0 < 1.7), "key {number} is slow to move by {cents} cents");
            let last = shown.last().expect("numbers").1 - before;
            assert!((last - cents).abs() < 0.4, "key {number} moved by {last:.2}, not {cents}");
        }
    }
}

#[test]
fn hears_strings_apart_and_not_one_pitch() {
    for number in [28, 40, 49, 61] {
        for apart in [0.0, 0.5] {
            let one = listen(&strike(number, &[-apart / 2.0, apart / 2.0])).1.strings;
            assert!(one.apart == 0.0, "key {number}, {apart} cents apart: {one:?}");
        }
        for apart in [3.0, 8.0] {
            let two = listen(&strike(number, &[-apart / 2.0, apart / 2.0])).1.strings;
            assert!((two.apart - apart).abs() < 0.5 && two.share > 0.5, "key {number}, {apart} cents apart: {two:?}");
        }
    }
}

/// A voice humming on a key's pitch: ten partials, swelling, wavering by some cents, held for `seconds`.
fn hum(number: i32, cents: f64, seconds: f64) -> Vec<f32> {
    let f = Tuning::equal(440.0).target(key(number)) * (cents / 1200.0).exp2();
    let mut sound = vec![0.0; (seconds * RATE) as usize];
    for k in (1..=10).map(f64::from) {
        let mut phase = k;
        for (i, v) in sound.iter_mut().enumerate() {
            let t = i as f64 / RATE;
            let wavers = 9.0 * (TAU * 1.7 * t).sin() + 5.0 * (TAU * 4.3 * t + 1.0).sin();
            phase += TAU * f * k * (wavers / 1200.0).exp2() / RATE;
            let loud = 0.1 / k.powf(1.3) * (t / 0.08).min(1.0) * ((seconds - t) / 0.1).min(1.0);
            *v += (loud * phase.sin()) as f32;
        }
    }
    sound
}
fn over(mut x: Vec<f32>, at: f64, sound: &[f32]) -> Vec<f32> {
    let from = (at * RATE) as usize;
    x.resize(x.len().max(from + sound.len() + 24000), 0.0);
    x[from..].iter_mut().zip(sound).for_each(|(v, s)| *v += s);
    x
}

#[test]
fn a_hum_shows_and_moves_nothing() {
    let models = [StrikeModel::Net, StrikeModel::Trees];
    for (number, model) in [28, 40, 42, 49, 61].into_iter().flat_map(|n| models.map(|m| (n, m))) {
        let mut detector = Detector::new(RATE, DetectorSettings { model, ..DetectorSettings::new(Tuning::equal(440.0)) });
        let mut events = Vec::new();
        // by itself, then after a strike of that very key: while it still rings, and when it has gone
        let alone = over(room(vec![0.0; 24000]), 0.5, &hum(number, 12.0, 2.5));
        detector.push(&room(alone), &mut events);
        for event in events.drain(..) {
            match event {
                Event::Needle(n) => panic!("key {number}: a hum shows {:?}", n.cents),
                Event::Strike(s) => assert!(!s.analysis.is_accepted(), "key {number}: a hum was taken for a strike"),
                _ => {}
            }
        }
        let struck = over(strike(number, &[2.0]), 2.5, &hum(number, 20.0, 1.5));
        detector.push(&room(over(struck, 6.0, &hum(number, 20.0, 2.0))), &mut events);
        let mut taken = 0;
        for event in events {
            match event {
                Event::Follow(FollowEvent::Live(FollowLive { cents, .. }) | FollowEvent::Fast(FollowStrike { cents, .. })) => {
                    assert!((cents - 2.0).abs() < 1.5, "key {number}: a hum moved the number to {cents:.1}");
                }
                Event::Strike(s) if s.segment.info.stage == Stage::Final => taken += usize::from(s.analysis.is_accepted()),
                _ => {}
            }
        }
        assert_eq!(taken, 1, "key {number}: strikes taken");
    }
}

#[test]
fn hears_each_string() {
    for number in [30, 40, 49, 58] {
        // the test piano is a little less stiff than the key is taken for
        let off = listen(&strike(number, &[0.0])).1.cents;
        for strings in [&[2.0][..], &[-4.0, 3.0], &[-9.0, -3.5, 2.5]] {
            let (_, whole) = listen(&strike(number, strings));
            let heard = &whole.strings.pitches[..whole.strings.count];
            let cents: Vec<f64> = heard.iter().map(|p| whole.cents + p.cents - off).collect();
            assert_eq!(cents.len(), strings.len(), "key {number}: {strings:?} heard as {cents:.1?}");
            assert!(cents.iter().zip(strings).all(|(a, b)| (a - b).abs() < 0.3), "key {number}: {strings:?} heard as {cents:.1?}");
        }
    }
}

/// A pin that is turned while its string rings is one string, not two.
#[test]
fn a_turned_pin_is_one_string() {
    for number in [30, 40, 49] {
        for cents in [-6.0, 5.0] {
            let (_, whole) = listen(&turned(number, cents));
            assert!(whole.strings.count == 1 && whole.strings.turned, "key {number} turned by {cents}: {:?}", whole.strings);
        }
    }
}
