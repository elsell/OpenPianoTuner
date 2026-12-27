//! Types addresses into a new client's form with real lists, and prints what is suggested and how long that took.
//! `cargo run --release -p openpianotuner-app --example addresses -- <folder of tools/addresses/pack.py> NY,NJ "12 main st, roch" ...`

use openpianotuner_app::{Core, Device, Effect, Record};
use serde_json::{Map, Value, json};
use std::time::Instant;

struct Session {
    core: Core,
    folder: String,
    now: f64,
    state: Map<String, Value>,
    kept: Vec<Record>,
}
impl Session {
    fn new(folder: String, kept: Vec<Record>, now: f64) -> Session {
        let device = Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), camera: false, reminds: false, back: String::new(), seed: [7; 32] };
        let mut s = Session { core: Core::new(device), folder, now, state: Map::new(), kept: Vec::new() };
        s.core.restore(kept);
        s.wait();
        s
    }
    fn act(&mut self, action: Value) {
        self.core.act(&action.to_string());
        self.wait();
    }
    fn wait(&mut self) {
        self.now += 20.0;
        let t = self.core.tick(self.now);
        if let Some(Ok(Value::Object(changes))) = t.state.map(|s| serde_json::from_str(&s)) {
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Fetch(r) if r.url.contains("/addresses/") => {
                    println!("  → {}", r.url);
                    let file = std::fs::read(format!("{}/{}", self.folder, r.url.rsplit('/').next().unwrap())).ok();
                    self.core.answered(r.id, file.as_ref().map(|_| 200), file.as_deref().unwrap_or_default());
                    self.wait();
                }
                Effect::Save(r) if r.key.starts_with("addresses/") => {
                    println!("  → keeps {} ({} bytes)", r.key, r.blob.len());
                    self.kept.push(r);
                }
                Effect::Open(s) => println!("  → opens {s:?}"),
                _ => {}
            }
        }
    }
    fn show(&self, key: &str, most: usize) {
        for r in self.state[key].as_array().unwrap().iter().take(most) {
            println!("    {} | {} | {}{}", r["title"].as_str().unwrap(), r["detail"].as_str().unwrap(), r["trailing"].as_str().unwrap(), if r["selected"] == true { " ✓" } else { "" });
        }
    }
    fn type_in(&mut self, text: &str) {
        let start = Instant::now();
        self.core.act(&json!({ "do": "clients.setAddress", "value": text }).to_string());
        println!("{text:?} ({:.1} ms)", start.elapsed().as_secs_f64() * 1000.0);
        self.wait();
        self.show("clients.addressRows", 9);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (folder, states) = (args.next().expect("the folder with the lists"), args.next().expect("states, like NY,NJ"));
    let mut s = Session::new(folder, Vec::new(), 1.8e12);
    s.act(json!({ "do": "clients.new" }));
    s.type_in("12");
    s.act(json!({ "do": "clients.pickAddress", "id": "lists" }));
    for id in states.split(',') {
        s.act(json!({ "do": "areas.toggle", "id": id }));
    }
    s.show("areas.list", 4);
    for text in args {
        s.type_in(&text);
    }
    s.act(json!({ "do": "clients.pickAddress", "id": "0" }));
    println!("picked: {}", s.state["clients.address"]);

    println!("\nafter a restart half a year later:");
    let mut s = Session::new(s.folder, s.kept, s.now + 200.0 * 86_400_000.0);
    s.act(json!({ "do": "clients.new" }));
    s.type_in("12 main");
    s.act(json!({ "do": "areas.toggle", "id": states.split(',').next() }));
    s.type_in("12 main st");
}
