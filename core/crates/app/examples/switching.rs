//! What a tick costs before and after the app was left and opened again many times.
#[allow(unused_imports)]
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
#[allow(dead_code)]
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
    // a visit that fills up: every key from the middle out, tuned as it goes, by the test piano
    let mut order: Vec<i32> = (0..36).flat_map(|i| [49 + i, 48 - i]).filter(|k| (17..=84).contains(k)).collect();
    order.truncate(60);
    let mut firsts = vec![];
    for (i, k) in order.iter().enumerate() {
        s.act("test.setKey", json!({ "value": k.to_string() }));
        s.act("test.setOff", json!({ "value": 0.5 }));
        s.act("test.strike", json!({}));
        let (mut longest, mut over, mut first) = (0f64, 0, None);
        for f in 0..60 * 4 {
            s.now += 1000.0 / 60.0;
            let from = Instant::now();
            let t = s.core.tick(s.now);
            let ms = from.elapsed().as_secs_f64() * 1e3;
            longest = longest.max(ms);
            over += usize::from(ms > 16.0);
            if first.is_none() && t.state.as_ref().is_some_and(|s| s.contains("\"tune.strong\":true")) { first = Some(f as f64 * 1000.0 / 60.0 + ms); }
        }
        firsts.push((longest, over, first.unwrap_or(0.0)));
        if (i + 1) % 12 == 0 {
            let some = &firsts[i - 11..];
            let mean = |f: &dyn Fn(&(f64, usize, f64)) -> f64| some.iter().map(f).sum::<f64>() / 12.0;
            println!("strikes {:>2} to {:>2}: longest stop {:.0} ms on average, {:.0} at most; frames late {:.1}; number settled after {:.0} ms", i - 10, i + 1, mean(&|v| v.0), some.iter().map(|v| v.0).fold(0.0, f64::max), mean(&|v| v.1 as f64), mean(&|v| v.2));
        }
    }
}
