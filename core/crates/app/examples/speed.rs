//! How long curves, ticks and blocks of sound take, with a swept piano and the pictures each screen shows.
//! `cargo run --release -p openpianotuner-app --example speed`

use openpianotuner_app::{Core, Device, Drawing, Mic};
use serde_json::json;
use std::time::Instant;

const RATE: f64 = 48_000.0;
const CURVES: [(&str, &str); 8] = [
    ("octave blend", "blend"),
    ("many intervals at once", "iw"),
    ("pure twelfths", "p12"),
    ("a mix for each register", "verituner"),
    ("six A's", "reyburn"),
    ("two intervals", "two"),
    ("least roughness", "dissonance"),
    ("tightest partials", "entropy"),
];

fn act(core: &mut Core, name: &str, mut args: serde_json::Value) {
    args["do"] = name.into();
    core.act(&args.to_string());
}
fn report(name: &str, mut ms: Vec<f64>) {
    ms.sort_by(f64::total_cmp);
    let at = |share: usize| ms[(ms.len() * share / 100).min(ms.len() - 1)];
    println!("{name:<34} median {:.3} ms, 95% under {:.3}, longest {:.1}", at(50), at(95), ms[ms.len() - 1]);
}

fn main() {
    let mut core = Core::new(Device { app: "Open Piano Tuner".into(), minutes_from_utc: 0, clock_24_hours: true, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
    let mut now = 1_798_300_000_000.0;
    core.tick(now);
    act(&mut core, "app.tab", json!({ "tab": "sweep" }));
    for key in 1..=88 {
        act(&mut core, "test.setKey", json!({ "value": key.to_string() }));
        act(&mut core, "test.strike", json!({}));
        for _ in 0..150 {
            now += 1000.0 / 60.0;
            core.tick(now);
        }
    }
    println!("working out the targets from all 88 keys");
    let mut timed = |what: &str, name: &str, args: serde_json::Value| {
        let from = Instant::now();
        act(&mut core, name, args);
        println!("  {what:<32} {:.1} ms", from.elapsed().as_secs_f64() * 1000.0);
    };
    timed("asking about a new visit", "piano.startVisit", json!({}));
    // a new visit counts every strike so far
    timed("a new visit, Reblitz's octaves", "app.answer", json!({ "yes": true }));
    for (what, id) in CURVES {
        timed(what, "methods.setCurve", json!({ "value": id }));
    }
    timed("locking, which finishes all nine", "sweep.lockCurve", json!({}));
    timed("another curve once locked", "methods.setCurve", json!({ "value": "blend" }));
    let strings = |hz: f64, at: usize| (1..=6).map(|p| (at as f64 * hz * f64::from(p) * std::f64::consts::TAU / RATE).sin() * 0.1 / f64::from(p) * (-(at as f64) / RATE).exp()).sum::<f64>() as f32;
    let screens = [
        ("tune", vec![Drawing::Meter, Drawing::Trace, Drawing::BeatWave, Drawing::Keyboard, Drawing::TuneCurve]),
        ("sweep", vec![Drawing::SweepKeyboard, Drawing::SweepCurve, Drawing::Inharmonicity]),
        ("check", vec![Drawing::CheckGauge, Drawing::CheckChart, Drawing::CheckWave, Drawing::Keyboard]),
        ("client", vec![Drawing::ClientPlot, Drawing::ClientKeyboard]),
    ];
    core.mic(Mic::On);
    now += 3000.0;
    for (tab, drawings) in screens {
        act(&mut core, "app.tab", json!({ "tab": tab }));
        for d in Drawing::ALL {
            let shown = drawings.contains(&d);
            core.place(d, if shown { 360.0 } else { 0.0 }, 150.0);
        }
        let (mut ticks, mut quiet, mut blocks) = (Vec::new(), Vec::new(), Vec::new());
        let mut sample = 0;
        // four strikes of A4, then nothing but a little noise
        for frame in 0..60 * 16 {
            let sound: Vec<f32> = (0..800)
                .map(|i| {
                    let at = sample + i;
                    let noise = ((at * 7919 % 1009) as f32 / 1009.0 - 0.5) * 2e-4;
                    if at < RATE as usize * 12 { strings(440.8, at % (RATE as usize * 3)) + noise } else { noise }
                })
                .collect();
            sample += 800;
            now += 1000.0 / 60.0;
            let from = Instant::now();
            core.hear(&sound, RATE);
            blocks.push(from.elapsed().as_secs_f64() * 1000.0);
            let from = Instant::now();
            core.tick(now);
            let took = from.elapsed().as_secs_f64() * 1000.0;
            if frame > 60 * 14 { quiet.push(took) } else { ticks.push(took) }
        }
        println!("{tab}");
        report("  tick while keys are played", ticks);
        report("  tick when nothing sounds", quiet);
        report("  800 samples heard", blocks);
    }
}
