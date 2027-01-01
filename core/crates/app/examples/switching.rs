//! What a tick costs before and after the app was left and opened again many times.
use openpianotuner_app::{Core, Device, Drawing, Mic, Record};
use serde_json::{Value, json};
use std::time::Instant;
const RATE: f64 = 48_000.0;
struct S { core: Core, now: f64, at: usize }
fn sound(at: usize) -> Vec<f32> {
    (at..at + 800).map(|i| {
        let t = (i % (RATE as usize * 3)) as f64 / RATE;
        let noise = ((i * 7919 % 1009) as f64 / 1009.0 - 0.5) * 2e-4;
        ((1..=6).map(|p| (t * 440.8 * f64::from(p) * std::f64::consts::TAU).sin() * 0.1 / f64::from(p)).sum::<f64>() * (-t).exp() + noise) as f32
    }).collect()
}
impl S {
    fn act(&mut self, name: &str, mut a: Value) { a["do"] = name.into(); self.core.act(&a.to_string()); }
    fn run(&mut self, name: &str, seconds: usize, mic: bool) {
        let (mut ticks, mut hears, mut states, mut bytes, mut pictures, mut effects) = (vec![], vec![], 0, 0, 0, std::collections::BTreeMap::new());
        for _ in 0..seconds * 60 {
            self.now += 1000.0 / 60.0;
            if mic { let s = sound(self.at); self.at += 800; let f = Instant::now(); self.core.hear(&s, RATE); hears.push(f.elapsed().as_secs_f64() * 1e3); }
            let f = Instant::now();
            let t = self.core.tick(self.now);
            ticks.push(f.elapsed().as_secs_f64() * 1e3);
            if let Some(s) = t.state { states += 1; bytes += s.len(); }
            pictures += t.pictures.len();
            for e in t.effects { *effects.entry(format!("{e:?}").split(['(', ' ', '{']).next().unwrap().to_string()).or_insert(0) += 1; }
        }
        let show = |mut v: Vec<f64>| { if v.is_empty() { return "-".into() } v.sort_by(f64::total_cmp); format!("mean {:.3} median {:.3} 95% {:.3} max {:.2}", v.iter().sum::<f64>() / v.len() as f64, v[v.len() / 2], v[v.len() * 95 / 100], v[v.len() - 1]) };
        println!("{name:<34} tick {} | hear {} | states {states} ({bytes} B) pictures {pictures} {effects:?}", show(ticks), show(hears));
    }
}
fn main() {
    let times: usize = std::env::args().nth(2).map_or(1, |n| n.parse().unwrap());
    let all: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let mut records: Vec<Record> = vec![];
    for r in &all {
        let (key, text) = (r["key"].as_str().unwrap().to_owned(), r["text"].as_str().unwrap_or("").to_owned());
        if let Some(id) = key.strip_prefix("strike/") { for i in 1..times { records.push(Record { key: format!("strike/{id}x{i}"), text: text.replace(id, &format!("{id}x{i}")), blob: vec![] }); } }
        records.push(Record { key, text, blob: vec![] });
    }
    println!("{} records", records.len());
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1e3;
    let mut core = Core::new(Device { app: "Open Piano Tuner".into(), minutes_from_utc: 0, clock_24_hours: true, languages: vec![], camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
    core.restore(records);
    let mut s = S { core, now, at: 0 };
    let f = Instant::now(); s.core.tick(now); println!("first tick {:.1} ms", f.elapsed().as_secs_f64() * 1e3);
    s.act("app.tab", json!({ "tab": "tune" }));
    for d in [Drawing::Meter, Drawing::Trace, Drawing::Keyboard, Drawing::TuneCurve] { s.core.place(d, 360.0, 150.0); }
    s.run("tune, silent, mic off", 5, false);
    s.core.mic(Mic::On);
    s.run("mic on, strikes", 15, true);
    for round in 1..=4 {
        for i in 0..10 {
            let gap = [2e3, 30e3, 600e3][i % 3];
            s.core.mic(Mic::Off); s.now += 16.0; s.core.tick(s.now); s.now += gap; s.core.mic(Mic::On);
            s.run(&format!("  back {} after {:.0} s", (round - 1) * 10 + i + 1, gap / 1e3), 1 + i % 4, true);
        }
        s.run(&format!("after {} switches", round * 10), 15, true);
    }
    for d in Drawing::ALL { s.core.place(d, 360.0, 150.0); }
    s.run("every drawing placed", 15, true);
}
