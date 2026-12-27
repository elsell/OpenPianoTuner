//! Runs a session without an app: the test piano plays, the clock is made up, and what the screens would say is printed.
//! `cargo run --release -p opentuner-app --example drive`

use opentuner_app::{Core, Device, Drawing, Effect, Mic, Record};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

struct Session {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    /// What the app would have stored.
    kept: BTreeMap<String, Record>,
    effects: Vec<String>,
    slowest: Duration,
    ticks: u32,
    busy: Duration,
}
impl Session {
    fn new(records: Vec<Record>, now: f64) -> Session {
        let mut core = Core::new(Device { app: "OpenTuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
        core.restore(records.clone());
        core.act(r#"{"do":"role.choose","value":"tuner"}"#); // a new app asks first
        let kept = records.into_iter().map(|r| (r.key.clone(), r)).collect();
        let mut s = Session { core, now, state: Map::new(), kept, effects: Vec::new(), slowest: Duration::ZERO, ticks: 0, busy: Duration::ZERO };
        for d in Drawing::ALL {
            s.core.place(d, 360.0, 120.0);
        }
        s.tick();
        s.act("app.tab", json!({ "tab": "tune" }));
        s
    }
    fn tick(&mut self) {
        self.now += 1000.0 / 60.0;
        let from = Instant::now();
        let t = self.core.tick(self.now);
        let took = from.elapsed();
        self.slowest = self.slowest.max(took);
        self.busy += took;
        self.ticks += 1;
        if let Some(text) = t.state {
            let Ok(Value::Object(changes)) = serde_json::from_str(&text) else { panic!("not an object") };
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Save(r) => drop(self.kept.insert(r.key.clone(), r)),
                Effect::Delete { key } => drop(self.kept.remove(&key)),
                Effect::Load { key } => {
                    let file = self.kept.get(&key).map(|r| r.blob.clone());
                    self.core.loaded(&key, file);
                }
                Effect::Play { samples, rate } => self.effects.push(format!("play {:.1} s", samples.len() as f64 / rate)),
                Effect::Share { files, .. } => self.effects.extend(files.iter().map(|f| format!("share {}, {} bytes", f.name, f.data.len()))),
                e => self.effects.push(format!("{e:?}")),
            }
        }
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.tick();
        }
    }
    fn hear(&mut self, sound: &[f32]) {
        for block in sound.chunks(735) {
            self.core.hear(block, 44_100.0);
            self.tick();
        }
    }
    fn act(&mut self, name: &str, args: Value) {
        let mut action = args;
        action["do"] = name.into();
        self.core.act(&action.to_string());
        self.tick();
    }
    fn go(&mut self, name: &str) {
        self.act(name, json!({}));
    }
    fn set(&mut self, name: &str, value: Value) {
        self.act(name, json!({ "value": value }));
    }
    fn text(&self, key: &str) -> &str {
        self.state[key].as_str().unwrap_or("?")
    }
    fn number(&self, key: &str) -> f64 {
        self.text(key).replace('\u{2212}', "-").split(' ').next().and_then(|v| v.parse().ok()).unwrap_or(f64::NAN)
    }
    fn say(&self, title: &str, keys: &[&str]) {
        let all: Vec<String> = keys.iter().map(|k| self.state[*k].to_string()).collect();
        println!("{title:<14} {}", all.join("  "));
    }
}
/// Three seconds of a string that isn't the test piano's, as a microphone at 44,100 Hz would hear it.
fn other_string(key: f64, cents: f64, stiffness: f64) -> Vec<f32> {
    let first = 440.0 * ((key - 49.0) / 12.0 + cents / 1200.0).exp2();
    let above = |p: f64| p * (1.0 + stiffness * p * p).sqrt();
    let partials: Vec<(f64, f64)> = (1..=16).map(|p| (first * above(f64::from(p)) / above(1.0), 0.2 * 0.75f64.powi(p))).filter(|p| p.0 < 16_000.0).collect();
    let mut noise = 1u32;
    (0..3 * 44_100)
        .map(|i| {
            let t = f64::from(i) / 44_100.0;
            noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let hiss = (f64::from(noise) / f64::from(u32::MAX) - 0.5) * (2e-4 + 0.1 * (-t * 150.0).exp());
            let rise = (t / 0.002).min(1.0);
            let tone: f64 = partials.iter().enumerate().map(|(i, (f, a))| a * (std::f64::consts::TAU * f * t + i as f64).sin() * (-t * (0.5 + 0.12 * i as f64)).exp()).sum();
            (rise * tone + hiss) as f32
        })
        .collect()
}
fn near(got: f64, want: f64, by: f64, what: &str) {
    assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
}

fn main() {
    let start = 1_798_300_000_000.0;
    let mut s = Session::new(Vec::new(), start);
    s.say("start", &["piano.name", "piano.visit", "tune.word", "tune.why", "tune.banner"]);
    s.go("tune.skipSweep");

    println!("\n-- tune: strings 8 cents off --");
    for (key, off) in [(49, 8.0), (28, -6.0), (64, 3.0), (16, 8.0), (76, -8.0)] {
        s.set("test.setKey", json!(key.to_string()));
        s.set("test.setStrings", json!("1"));
        s.set("test.setOff", json!(off));
        s.go("test.strike");
        for _ in 0..4 {
            s.wait(0.4);
            s.say("", &["tune.word", "tune.why", "tune.letter", "tune.octave", "tune.cents", "tune.centsDetail", "tune.unison", "tune.waveDetail"]);
        }
        s.wait(2.5);
        if s.text("tune.word") == "Strike again" {
            s.go("test.strike");
            s.wait(4.0);
        }
        s.say("settled", &["tune.word", "tune.why", "tune.cents", "tune.unison", "tune.target", "tune.partialsDetail", "tune.ring", "tune.keysSummary"]);
        near(s.number("tune.cents"), off, 0.3, "a string made off");
    }
    s.say("history", &["tune.history", "tune.decisions"]);

    println!("\n-- noises --");
    for kind in ["hum", "whistle", "knock", "voice"] {
        let before = s.state["tune.keysSummary"].clone();
        s.act("test.noise", json!({ "kind": kind }));
        s.wait(8.0);
        s.say(kind, &["tune.word", "tune.why", "tune.cents"]);
        assert_eq!(before, s.state["tune.keysSummary"], "{kind} was taken for a strike");
    }

    println!("\n-- sweep --");
    s.go("piano.askNewVisit");
    s.go("piano.startVisit");
    s.act("app.tab", json!({ "tab": "sweep" }));
    s.say("", &["sweep.message", "sweep.key", "sweep.curveTitle"]);
    let mut strikes = 0;
    while !s.text("sweep.message").starts_with("Done") {
        let key = s.text("sweep.key").to_owned();
        s.set("test.setOff", json!(-6.0 + 5.0 * f64::from(strikes % 7) / 3.0));
        s.go("test.strike");
        s.wait(2.3);
        strikes += 1;
        if strikes % 11 == 1 {
            s.say(&key, &["sweep.message", "sweep.partials", "sweep.stiffness", "sweep.fit", "sweep.time", "sweep.curveTitle"]);
        }
        assert!(strikes < 200, "the sweep doesn't end: {}", s.text("sweep.message"));
    }
    s.wait(2.0);
    s.say("done", &["sweep.message", "sweep.count", "sweep.perKey", "sweep.stiffnessTitle", "sweep.curveTitle", "sweep.curveState"]);
    assert_eq!(s.text("sweep.count"), "88 of 88");
    s.act("app.open", json!({ "screen": "lastTuning" }));
    s.say("last tuning", &["last.headline", "last.summary", "last.methods"]);
    s.go("sweep.lockCurve");
    s.say("locked", &["sweep.message", "sweep.curveState", "piano.strings"]);
    s.act("app.open", json!({ "screen": "methods" }));
    s.say("methods", &["methods.curveText", "plan.raiseText", "methods.curveName"]);

    println!("\n-- tune on the locked curve, with the pin turned closer --");
    s.act("app.tab", json!({ "tab": "tune" }));
    for key in [40, 49, 52, 61] {
        s.set("test.setKey", json!(key.to_string()));
        s.set("test.setStrings", json!("3"));
        s.set("test.setOff", json!(7.0));
        s.set("test.setSpread", json!(3.0));
        s.go("test.strike");
        s.wait(4.0);
        s.say("first", &["tune.word", "tune.why", "tune.cents", "tune.unison"]);
        for _ in 0..3 {
            s.go("test.closer");
            s.wait(4.0);
        }
        s.say("after", &["tune.word", "tune.why", "tune.cents", "tune.unison"]);
        assert!(s.number("tune.cents").abs() < 1.5, "never got in tune: {}", s.text("tune.cents"));
    }

    println!("\n-- tune: mutes going in and out, with nothing tapped --");
    s.go("piano.askNewVisit");
    s.go("piano.startVisit");
    s.act("app.tab", json!({ "tab": "tune" }));
    s.go("app.toggleMic");
    s.core.mic(Mic::On);
    s.tick();
    let open = |cents: &[f64]| {
        let all: Vec<Vec<f32>> = cents.iter().map(|c| other_string(49.0, *c, 6e-4)).collect();
        (0..all[0].len()).map(|i| all.iter().map(|x| x[i]).sum::<f32>() / all.len() as f32).collect::<Vec<f32>>()
    };
    for (cents, says) in [
        (&[-12.0, -3.0, 5.0][..], "cents"),
        (&[-3.0], "1 of 3"),
        (&[5.0], "1 of 3"),
        (&[0.0], "1 of 3"),
        (&[-12.0, 0.0], "2 of 3"),
        (&[-4.0, 0.0], "2 of 3"),
        (&[0.0, 0.0], "2 of 3"),
        (&[0.0, 0.0, 5.0], "cents"),
        (&[0.0, 0.0, 0.0], ""),
    ] {
        s.hear(&vec![0.0; 22_050]);
        s.hear(&open(cents));
        s.say(&format!("{cents:?}"), &["tune.word", "tune.cents", "tune.unison", "tune.unisonTone", "tune.keysSummary"]);
        assert!(s.text("tune.unison").contains(says), "{cents:?}: {}", s.text("tune.unison"));
    }
    s.core.mic(Mic::Off);
    s.tick();

    println!("\n-- check --");
    s.act("app.tab", json!({ "tab": "check" }));
    s.set("check.setOffBy", json!(2.0));
    s.go("check.strike");
    s.wait(4.0);
    s.say("off by 2", &["check.title", "check.expected", "check.heard", "check.verdict"]);
    s.set("check.setOffBy", json!(0.0));
    s.go("check.strike");
    s.wait(4.0);
    s.say("on target", &["check.title", "check.expected", "check.heard", "check.verdict", "check.intervals"]);
    assert_eq!(s.text("check.verdictTone"), "good");

    println!("\n-- octave --");
    s.act("app.tab", json!({ "tab": "tune" }));
    s.set("octave.setTestWidth", json!(1.0));
    s.go("octave.strike");
    s.wait(4.5);
    s.say("", &["octave.name", "octave.width", "octave.widthDetail", "octave.stage", "octave.verdict", "octave.pairs"]);
    assert_eq!(s.text("octave.name"), "A3 to A4");
    s.go("test.strike");
    s.wait(4.0);
    assert!(s.effects.iter().any(|e| e == "ShowTab(Octave)") && s.effects.iter().any(|e| e == "ShowTab(Tune)"), "the octave screen opens and closes by itself");

    println!("\n-- after pass and client --");
    s.act("app.tab", json!({ "tab": "sweep" }));
    s.set("sweep.setPass", json!("after"));
    s.set("test.setStrings", json!("1"));
    for _ in 0..12 {
        s.set("test.setOff", json!(0.5));
        s.go("test.strike");
        s.wait(2.3);
    }
    s.say("after", &["sweep.message", "sweep.count"]);
    s.act("app.tab", json!({ "tab": "client" }));
    s.say("", &["client.title", "client.subtitle", "client.average", "client.averageDetail", "client.within", "client.withinDetail", "client.clean", "client.cleanDetail"]);
    s.effects.clear();
    s.go("client.playAll");
    for _ in 0..4 {
        s.wait(2.6);
        s.core.sound_ended();
        s.wait(1.0);
        s.say("playing", &["client.playing", "client.playTitle"]);
    }
    s.go("client.playAll");
    assert!(s.effects.iter().filter(|e| e.starts_with("play")).count() >= 3);

    println!("\n-- self-check --");
    s.go("client.startSelfCheck");
    s.set("test.setOff", json!(3.0));
    for _ in 0..12 {
        if s.state["client.selfDone"] == json!(true) {
            break;
        }
        s.go("test.strike");
        s.wait(3.6);
        s.say("", &["client.selfProgress", "client.selfKey", "client.selfWhere", "client.selfMessage"]);
    }
    s.say("results", &["client.selfMessage", "client.selfResults"]);
    s.go("client.stopSelfCheck");
    s.say("visits", &["client.visits", "client.visit"]);

    println!("\n-- microphone --");
    s.act("app.tab", json!({ "tab": "tune" }));
    s.go("app.toggleMic");
    s.core.mic(Mic::On);
    s.tick();
    s.say("on", &["app.micTitle", "tune.word", "tune.why"]);
    s.core.mic(Mic::Refused);
    s.tick();
    s.say("refused", &["app.hasNotice", "app.notice"]);
    s.go("app.clearNotice");

    println!("\n-- pitch raise and order --");
    s.set("plan.setRaise", json!("reyburn"));
    s.set("plan.setOrder", json!("up"));
    s.act("app.tab", json!({ "tab": "tune" }));
    s.go("tune.nextStep");
    s.say("", &["tune.banner", "tune.step", "plan.raiseText", "plan.orderText"]);
    s.go("plan.reset");

    println!("\n-- guided recordings --");
    s.act("recording.start", json!({ "id": "sweep" }));
    for i in 0..5 {
        s.go("test.strike");
        s.wait(3.6);
        s.say("", &["recording.big", "recording.how", "recording.progress", "recording.message"]);
        assert_eq!(s.text("recording.big"), ["A♯0", "B0", "C1", "C♯1", "D1"][i]);
    }
    s.core.mic(Mic::On);
    for wrong in ["30", "11"] {
        s.set("test.setKey", json!(wrong));
        s.go("test.strike");
        s.wait(3.6);
        s.say("wrong key", &["recording.big", "recording.message"]);
        assert_eq!(s.text("recording.big"), "D1", "a wrong key was taken");
    }
    s.core.mic(Mic::Off);
    s.go("recording.pause");
    s.act("recording.start", json!({ "id": "sweep" }));
    s.say("goes on", &["recording.big", "recording.progress"]);
    assert_eq!(s.text("recording.big"), "D1", "it goes on where it stopped");
    s.act("recording.start", json!({ "id": "checks" }));
    s.go("recording.skip");
    s.act("recording.start", json!({ "id": "room" }));
    s.core.mic(Mic::On);
    s.wait(1.0);
    s.say("room", &["recording.big", "recording.how", "recording.message"]);
    for _ in 0..21 {
        s.hear(&vec![1e-4; 44_100]);
    }
    assert_eq!(s.state["recording.running"], json!(false), "the room's part ends by itself");
    s.act("recording.start", json!({ "id": "pins" }));
    s.say("pins", &["recording.how", "recording.needsReady", "recording.needsDone"]);
    s.go("recording.ready");
    s.hear(&other_string(28.0, -5.0, 1.5e-4));
    s.say("", &["recording.how", "recording.needsReady", "recording.needsDone", "recording.message"]);
    s.go("recording.done");
    s.go("recording.pause");
    s.act("recording.start", json!({ "id": "release" }));
    let mut held = other_string(4.0, 0.0, 3.5e-4);
    held.extend(vec![0.0; 1000]);
    let long: Vec<f32> = other_string(4.0, 0.0, 3.5e-4).into_iter().chain((0..44_100 * 2).map(|i| 0.03 * (std::f32::consts::TAU * 65.4 * i as f32 / 44_100.0).sin())).collect();
    s.hear(&long[..(4.2 * 44_100.0) as usize]);
    s.say("release", &["recording.big", "recording.how", "recording.message"]);
    s.hear(&vec![1e-4; 3 * 44_100]);
    s.say("", &["recording.big", "recording.how", "recording.message"]);
    s.go("recording.pause");
    s.say("", &["recording.session", "recording.total", "recording.parts"]);
    s.effects.clear();
    s.go("recording.export");
    s.wait(1.0);
    println!("{:?}", s.effects);
    assert!(s.effects.iter().any(|e| e.starts_with("share")));

    println!("\n-- another piano at the microphone --");
    s.act("app.tab", json!({ "tab": "tune" }));
    s.core.sound_ended();
    s.wait(2.0);
    s.now += 3.0 * 3_600_000.0;
    s.tick();
    for key in [28u8, 31, 35, 38, 40, 43, 47, 50, 52] {
        let typical = opentuner_dsp::typical_inharmonicity(f64::from(key));
        for _ in 0..3 {
            s.hear(&other_string(f64::from(key), 4.0, 1.4 * typical));
        }
        s.say("", &["tune.letter", "tune.octave", "tune.cents", "tune.word", "tune.why", "piano.hasWrongPiano"]);
    }
    s.wait(4.0);
    s.say("", &["piano.wrongPiano", "piano.moveIntro", "piano.moveGroups", "piano.moveTo", "piano.canMove"]);
    assert_eq!(s.state["piano.hasWrongPiano"], json!(true), "other strings weren't noticed");
    s.act("app.open", json!({ "screen": "moveStrikes" }));
    s.say("", &["piano.moveIntro", "piano.moveGroups", "piano.moveTo", "piano.canMove"]);
    s.go("piano.move");
    s.wait(4.0);
    s.say("moved", &["piano.moveIntro", "piano.name", "piano.visit", "piano.list", "tune.keysSummary", "piano.hasWrongPiano"]);
    assert_eq!(s.text("piano.name"), "Piano 2");
    assert_eq!(s.state["piano.hasWrongPiano"], json!(false));

    println!("\n-- the other engine choices --");
    s.set("settings.setNewDetector", json!(false));
    s.hear(&other_string(40.0, 6.0, opentuner_dsp::typical_inharmonicity(40.0)));
    s.say("old detector", &["tune.letter", "tune.octave", "tune.cents", "tune.why"]);
    s.set("piano.setA4", json!(442.0));
    s.set("methods.setCurve", json!("none"));
    s.hear(&other_string(49.0, 0.0, 1e-6));
    s.say("442 Hz", &["tune.letter", "tune.octave", "tune.cents", "tune.target", "piano.a4", "methods.curve"]);
    near(s.number("tune.cents"), -1200.0 * (442.0f64 / 440.0).log2(), 0.3, "A440 against 442");
    s.set("piano.setA4", json!(440.0));
    s.set("settings.setNewDetector", json!(true));

    let first = s.state["piano.list"][1]["id"].clone();
    s.act("piano.open", json!({ "id": first }));
    s.set("methods.setCurve", json!("blend"));
    s.say("back", &["piano.name", "piano.visit", "tune.keysSummary", "sweep.curveTitle", "sweep.curveState"]);
    println!("\n-- export and saved records --");
    s.effects.clear();
    s.go("piano.export");
    println!("{:?}  {}", s.effects, s.text("settings.storage"));
    let visit = s.state["client.visits"][1]["id"].clone();
    s.set("client.setVisit", visit);
    s.wait(3.0);
    let bytes: usize = s.kept.values().map(|r| r.text.len() + r.blob.len()).sum();
    println!("{} records, {:.1} MB", s.kept.len(), bytes as f64 / 1e6);
    s.set("sweep.setPass", json!("before"));
    let mut again = Session::new(s.kept.values().cloned().collect(), s.now);
    again.wait(3.0);
    // what is only on screen for the moment, or depends on it, may differ after a start
    let passing = |k: &str| {
        k.starts_with("check.") || k.starts_with("octave.") || k.starts_with("test.") || k.starts_with("app.") || (k.starts_with("client.") && (k.contains("self") || k == "client.visit" || k == "client.playing" || k == "client.playTitle" || k == "client.playIcon"))
            || (k.starts_with("tune.") && !matches!(k, "tune.keysSummary" | "tune.banner" | "tune.graph" | "tune.wave" | "tune.hasBanner"))
            || matches!(k, "sweep.partials" | "sweep.stiffness" | "sweep.fit" | "sweep.message" | "sweep.messageTone" | "sweep.keyState" | "sweep.keyTone" | "sweep.pass" | "sweep.curveTone" | "sweep.curveTitle" | "methods.curveText" | "methods.keyboardFitText")
            || k.starts_with("last.")
            || k == "piano.moveIntro"
    };
    let mut differ = 0;
    for (k, v) in &s.state {
        if !passing(k) && again.state.get(k) != Some(v) {
            println!("{k}: {v} became {}", again.state[k]);
            differ += 1;
        }
    }
    assert_eq!(differ, 0, "restoring gave another state");
    println!("restored to the same state");

    println!("\n{} ticks, {:.2} ms on average, {:.1} ms at most, over {:.1} minutes", s.ticks, s.busy.as_secs_f64() * 1000.0 / f64::from(s.ticks), s.slowest.as_secs_f64() * 1000.0, (s.now - start) / 60_000.0);
}
