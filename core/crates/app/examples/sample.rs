//! Writes the made-up piano that the review pictures show: swept before and after tuning, with its curve locked.
//! `cargo run --release -p opentuner-app --example sample > ../review/sample-piano.json`. No sound is kept.

use opentuner_app::{Core, Device, Effect, Record};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

struct Session {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    /// What the app would have stored.
    kept: BTreeMap<String, Record>,
}
impl Session {
    fn new(records: Vec<Record>, now: f64) -> Session {
        let mut core = Core::new(Device { app: "OpenTuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), back: "opentuner://signed-in".into(), seed: [7; 32] });
        core.restore(records.clone());
        let kept = records.into_iter().map(|r| (r.key.clone(), r)).collect();
        let mut s = Session { core, now, state: Map::new(), kept };
        s.tick();
        s
    }
    fn tick(&mut self) {
        self.now += 1000.0 / 60.0;
        let t = self.core.tick(self.now);
        if let Some(text) = t.state {
            let Ok(Value::Object(changes)) = serde_json::from_str(&text) else { panic!("not an object") };
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Save(r) => drop(self.kept.insert(r.key.clone(), r)),
                Effect::Delete { key } => drop(self.kept.remove(&key)),
                _ => {}
            }
        }
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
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
}

/// Milliseconds between the two visits.
const AGO: f64 = 300.0 * 86_400_000.0;

/// The other pianos of a busy tuner, the longest ago first: a list has to be looked at with many in it.
const OTHERS: [&str; 15] = [
    "Library, reading room", "School gym, upright", "Mill Street 4, spinet", "Theatre, rehearsal room", "Chapel, small grand", "Dance studio", "Café on the square",
    "Hotel lobby, white grand", "Museum, square piano", "Music school, room 1", "Music school, room 2", "Music school, room 3, with a name too long for a line", "Town hall, concert grand", "Harbour club", "Church hall, upright",
];

/// A piano a year after its last tuning: the middle a little flat, the treble more so, each string its own way.
fn drift(key: i32, seed: u32) -> f64 {
    let own = f64::from((key as u32 * 7919 + seed) % 101) / 50.0 - 1.0;
    -3.0 - 4.0 * ((f64::from(key) - 30.0) / 58.0).max(0.0) + 5.0 * own
}

fn pass(s: &mut Session, off: impl Fn(i32) -> f64, spread: impl Fn(i32) -> f64) {
    let mut strikes = 0;
    while !s.text("sweep.message").starts_with("Done") {
        let key = s.state["test.key"].as_str().and_then(|k| k.parse().ok()).unwrap_or(1);
        s.set("test.setOff", json!(off(key)));
        s.set("test.setSpread", json!(spread(key)));
        s.go("test.strike");
        s.wait(2.6);
        strikes += 1;
        assert!(strikes < 260, "the sweep doesn't end: {}", s.text("sweep.message"));
    }
}

fn tune(s: &mut Session, key: i32, off: f64, seconds: f64) {
    s.set("test.setKey", json!(key.to_string()));
    s.set("test.setOff", json!(off));
    s.set("test.setSpread", json!(0.2));
    s.go("test.strike");
    s.wait(seconds);
}

fn main() {
    let mut s = Session::new(Vec::new(), 1_798_290_000_000.0 - AGO);
    s.set("piano.setName", json!("Practice piano"));
    for name in OTHERS {
        s.wait(1.0);
        s.set("piano.setNewName", json!(name));
        s.go("piano.add");
    }
    let first = s.state["piano.list"].as_array().and_then(|l| l.last()).map(|r| r["id"].clone());
    s.act("piano.open", json!({ "id": first }));
    // a visit most of a year ago, in which C5 took long
    s.act("app.tab", json!({ "tab": "tune" }));
    s.go("tune.skipSweep");
    for key in [45, 47, 49, 50, 52, 54] {
        for off in if key == 52 { vec![9.0, 7.5, 6.0, 5.0, 3.5, 2.0, 0.3] } else { vec![5.0, 0.2] } {
            tune(&mut s, key, off, 6.0);
        }
    }
    s.wait(5.0);
    s.now += AGO;
    s.tick();
    s.go("piano.startVisit");
    pass(&mut s, |k| drift(k, 3), |k| 0.6 + f64::from(k % 5) * 0.7);
    s.go("sweep.lockCurve");
    s.set("sweep.setPass", json!("after"));
    pass(&mut s, |k| drift(k, 3) / 12.0, |k| 0.1 + f64::from(k % 4) * 0.12);
    s.act("app.tab", json!({ "tab": "tune" }));
    for (key, off) in [(45, 0.4), (47, -0.9), (49, 1.2)] {
        tune(&mut s, key, off, 3.5);
    }
    s.act("app.tab", json!({ "tab": "check" }));
    for (key, off) in [(45, 0.2), (47, 1.5), (49, 0.0)] {
        let place = (f64::from(key) - 1.0) / 87.0;
        s.act("check.pickKey", json!({ "x": place, "y": 0.9 }));
        s.set("check.setOffBy", json!(off));
        s.go("check.strike");
        s.wait(3.5);
    }
    s.act("app.tab", json!({ "tab": "tune" }));
    s.wait(5.0);
    let records: Vec<Value> = s.kept.values().filter(|r| r.blob.is_empty()).map(|r| json!({ "key": r.key, "text": r.text })).collect();
    println!("{}", Value::from(records));
}
