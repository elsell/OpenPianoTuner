//! Writes every drawing as SVG at three sizes, light and dark, from a made-up session, to look at them.
//! `cargo run --release -p opentuner-app --example look -- <folder>`, or with `graphs` after the folder for Tune's graphs alone,
//! as they are on a phone and on a tablet, whole and zoomed, or with `business` for the piano with its
//! parts and the earnings.

use opentuner_app::generated::{Ink, TypeRole};
use opentuner_app::{Core, Device, Drawing, Picture, Record};
use serde_json::{Value, json};
use std::fmt::Write;
use std::path::Path;

const STRIPS: [Drawing; 7] = [Drawing::Meter, Drawing::Keyboard, Drawing::SweepKeyboard, Drawing::ClientKeyboard, Drawing::CheckGauge, Drawing::Level, Drawing::SelfCheckKeyboard];

struct Shot {
    title: String,
    size: (f32, f32),
    picture: Picture,
}
struct Session {
    core: Core,
    now: f64,
    state: serde_json::Map<String, Value>,
    shots: Vec<Shot>,
}
impl Session {
    fn tick(&mut self, ms: f64) -> Vec<Picture> {
        self.now += ms;
        let t = self.core.tick(self.now);
        if let Some(Ok(Value::Object(o))) = t.state.map(|s| serde_json::from_str(&s)) {
            self.state.extend(o);
        }
        t.pictures
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.tick(1000.0 / 60.0);
        }
    }
    fn act(&mut self, name: &str, mut args: Value) {
        args["do"] = name.into();
        self.core.act(&args.to_string());
        self.tick(1.0);
    }
    fn set(&mut self, name: &str, value: Value) {
        self.act(name, json!({ "value": value }));
    }
    fn strike(&mut self, key: u8, off: f64, spread: f64, strings: u8) {
        self.set("test.setKey", json!(key.to_string()));
        self.set("test.setStrings", json!(strings.to_string()));
        self.set("test.setOff", json!(off));
        self.set("test.setSpread", json!(spread));
        self.act("test.strike", json!({}));
    }
    /// Takes a drawing at each size as it is now.
    fn shoot(&mut self, about: &str, drawings: &[Drawing]) {
        for &d in drawings {
            let sizes = if STRIPS.contains(&d) { [(330.0, 44.0), (560.0, 44.0), (900.0, 56.0)] } else { [(330.0, 110.0), (330.0, 210.0), (900.0, 300.0)] };
            for size in sizes {
                self.core.place(d, size.0, size.1);
                let mut picture = None;
                // the signal graphs come a little less often, and need a few looks for their history
                for _ in 0..4 {
                    picture = self.tick(16.0).into_iter().rfind(|p| p.drawing == d).or(picture);
                }
                self.core.place(d, 0.0, 0.0);
                if let Some(picture) = picture {
                    self.shots.push(Shot { title: format!("{} {about}", d.word()), size, picture });
                }
            }
        }
    }
}

fn session() -> Vec<Shot> {
    let mut core = Core::new(Device { app: "OpenTuner".into(), minutes_from_utc: 0, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
    core.act(r#"{"do":"role.choose","value":"tuner"}"#); // a new app asks first
    let mut s = Session { core, now: 1_798_300_000_000.0, state: serde_json::Map::new(), shots: Vec::new() };
    s.tick(1.0);
    s.act("app.tab", json!({ "tab": "tune" }));
    use Drawing::*;
    s.shoot("empty", &[Meter, Trace, BeatWave, Keyboard, TuneCurve, TimeChart, Inharmonicity, SweepCurve, CheckChart, ClientPlot, Level, Partials, TemperamentCurves, RaiseCurves]);
    s.set("plan.setRaise", json!("matrix"));
    s.shoot("without a sweep", &[RaiseCurves]);
    s.set("plan.setRaise", json!("off"));
    s.act("app.tab", json!({ "tab": "sweep" }));
    let drift = |n: u8| -9.0 + 4.0 * (f64::from(n) * 0.13).sin() + 3.5 * (f64::from(n) * 2.7).sin();
    for i in 1..=88 {
        s.strike(i, drift(i), 2.5, 3);
        if i == 30 {
            s.wait(0.4);
            s.shoot("", &[Level]);
        }
        s.wait(2.3);
        if i == 34 {
            s.shoot("part way", &[SweepKeyboard, Inharmonicity, SweepCurve]);
        }
        // a second go when the first wasn't enough
        while s.state["sweep.key"] != json!("done") && s.state["sweep.message"].as_str().is_some_and(|m| m.starts_with("Strike ")) && i > 1 {
            s.act("test.strike", json!({}));
            s.wait(2.3);
        }
    }
    s.wait(2.0);
    s.shoot("done", &[SweepKeyboard, Inharmonicity, SweepCurve, LastTuning, MethodCurves, TemperamentCurves, RaiseCurves]);
    s.set("plan.setTemperament", json!("vallotti"));
    s.set("plan.setRaise", json!("reyburn"));
    s.shoot("chosen", &[TemperamentCurves, RaiseCurves]);
    s.set("plan.setTemperament", json!("equal"));
    s.set("plan.setRaise", json!("off"));
    s.act("sweep.lockCurve", json!({}));
    s.act("app.tab", json!({ "tab": "tune" }));
    s.strike(49, 1.0, 12.0, 3);
    s.wait(4.0);
    s.shoot("three strings", &[Meter]);
    s.strike(49, 2.8, 0.0, 1);
    s.wait(4.0);
    s.shoot("two of them muted", &[Meter]);
    for i in (1..=88).step_by(3) {
        s.strike(i, 0.9 * (f64::from(i) * 1.7).sin(), 0.4, 3);
        s.wait(3.4);
        if i % 4 == 0 {
            s.strike(i, 0.4, 0.2, 2);
            s.wait(3.4);
        }
    }
    s.shoot("", &[Keyboard, TuneCurve, TimeChart]);
    s.strike(52, 11.0, 2.0, 3);
    s.wait(3.4);
    s.strike(52, 4.0, 4.5, 3);
    s.wait(1.9);
    s.shoot("ringing", &[Meter, Trace, BeatWave, TuneCurve, Waveform, Filtered, Spectrum, Onsets]);
    s.wait(2.0);
    s.strike(52, 0.6, 0.5, 3);
    s.core.place(Spectrogram, 330.0, 100.0);
    s.wait(3.0);
    s.shoot("in tune", &[Meter, Trace, BeatWave, Partials, Spectrogram]);
    s.strike(64, 34.0, 0.5, 1);
    s.wait(1.4);
    s.shoot("far off", &[Meter, Trace, TuneCurve]);
    s.wait(2.0);
    s.act("app.tab", json!({ "tab": "check" }));
    s.shoot("", &[CheckGauge]);
    for (key, off) in [(49u8, 2.5), (52, 0.0), (56, -2.0), (49, 1.0)] {
        s.act("check.step", json!({ "by": i64::from(key) - s.key_of("check.key") }));
        s.set("check.setOffBy", json!(off));
        s.act("check.strike", json!({}));
        s.wait(3.3);
    }
    s.shoot("heard", &[CheckGauge, CheckChart, CheckWave, Keyboard]);
    s.act("app.tab", json!({ "tab": "octave" }));
    s.set("octave.setTestWidth", json!(1.0));
    s.act("octave.strike", json!({}));
    s.wait(3.2);
    s.shoot("", &[OctaveScale, OctaveWave]);
    s.act("app.tab", json!({ "tab": "sweep" }));
    s.set("sweep.setPass", json!("after"));
    for i in 1..=88 {
        s.strike(i, 0.8 * (f64::from(i) * 2.1).sin() + if i % 17 == 0 { 2.4 } else { 0.0 }, 0.3, 3);
        s.wait(2.3);
    }
    s.act("app.tab", json!({ "tab": "client" }));
    s.act("client.pickKey", json!({ "x": 0.55, "y": 0.9 }));
    s.shoot("both", &[ClientPlot, ClientKeyboard]);
    s.act("client.startSelfCheck", json!({}));
    for _ in 0..3 {
        s.set("test.setOff", json!(1.0));
        s.act("test.strike", json!({}));
        s.wait(3.6);
    }
    s.shoot("", &[SelfCheckKeyboard]);
    // tall enough for the key's name
    s.core.place(SelfCheckKeyboard, 330.0, 96.0);
    let tall = s.tick(1.0).into_iter().map(|picture| Shot { title: "selfCheckKeyboard tall".into(), size: (330.0, 96.0), picture });
    s.shots.extend(tall);
    s.shots
}
/// The graphs of Tune with the made-up piano of the review pictures.
fn graphs() -> Vec<Shot> {
    let mut core = Core::new(Device { app: "OpenTuner".into(), minutes_from_utc: 0, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: String::new(), seed: [7; 32] });
    let sample: Vec<Value> = serde_json::from_str(include_str!("../../../../review/sample-piano.json")).expect("the sample piano");
    let word = |r: &Value, k: &str| r[k].as_str().unwrap_or_default().to_owned();
    core.restore(sample.iter().map(|r| Record { key: word(r, "key"), text: word(r, "text"), blob: Vec::new() }).collect());
    core.act(r#"{"do":"role.choose","value":"tuner"}"#); // a new app asks first
    let mut s = Session { core, now: 1_798_300_000_000.0, state: serde_json::Map::new(), shots: Vec::new() };
    s.tick(1.0);
    s.act("app.tab", json!({ "tab": "tune" }));
    s.act("app.tab", json!({ "tab": "tune" }));
    use Drawing::*;
    let all = [("curve", TuneCurve), ("time", TimeChart), ("spectrum", Spectrum), ("spectrogram", Spectrogram), ("partials", Partials), ("stiffness", Stiffness), ("sound", Waveform), ("filtered", Filtered), ("rises", Onsets), ("trace", TraceBig), ("beats", BeatWaveBig)];
    s.core.place(Spectrogram, 356.0, 100.0);
    for (key, off) in [(37, 1.8), (49, 6.0)] {
        s.strike(key, off, 3.0, 3);
        s.wait(2.6);
    }
    for (name, d) in all {
        for (size, by) in [((356.0, 104.0), 1.0), ((500.0, 190.0), 1.0), ((356.0, 400.0), 1.0), ((356.0, 400.0), 3.0)] {
            s.core.place(d, size.0, size.1);
            let mut picture = s.tick(1.0).into_iter().rfind(|p| p.drawing == d);
            if by > 1.0 {
                s.core.act(&json!({ "do": "tune.zoomGraph", "graph": name, "by": by, "x": 0.55, "y": 0.5, "dx": 0.0, "dy": 0.0 }).to_string());
            }
            for _ in 0..5 {
                picture = s.tick(16.0).into_iter().rfind(|p| p.drawing == d).or(picture);
            }
            s.act("tune.wholeGraph", json!({}));
            if let Some(picture) = picture {
                s.shots.push(Shot { title: format!("{name}{}", if by > 1.0 { " zoomed" } else { "" }), size, picture });
            }
        }
        s.core.place(d, if d == Spectrogram { 356.0 } else { 0.0 }, if d == Spectrogram { 100.0 } else { 0.0 });
    }
    println!("{}", serde_json::to_string_pretty(&s.state.iter().filter(|(k, _)| k.starts_with("tune.") && (k.ends_with("Detail") || k.contains("graph") || k.contains("decisions"))).collect::<Vec<_>>()).unwrap_or_default());
    s.shots
}
/// The piano with its parts, a grand and an upright, with what was found, and the earnings.
fn business() -> Vec<Shot> {
    let mut shots = Vec::new();
    for kind in ["grand", "upright"] {
        let mut core = Core::new(Device { app: "OpenTuner".into(), minutes_from_utc: 0, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: String::new(), seed: [7; 32] });
        let sample: Vec<Value> = serde_json::from_str(include_str!("../../../../review/sample-piano.json")).expect("the sample piano");
        let word = |r: &Value, k: &str| r[k].as_str().unwrap_or_default().replace("\"kind\":\"grand\"", &format!("\"kind\":\"{kind}\""));
        core.restore(sample.iter().map(|r| Record { key: word(r, "key"), text: word(r, "text"), blob: Vec::new() }).collect());
        core.act(r#"{"do":"role.choose","value":"tuner"}"#); // a new app asks first
        let mut s = Session { core, now: 1_798_300_000_000.0, state: serde_json::Map::new(), shots: Vec::new() };
        s.tick(1.0);
    s.act("app.tab", json!({ "tab": "tune" }));
        s.act("app.open", json!({ "screen": "visit" }));
        for size in [(328.0, 270.0), (328.0, 220.0), (560.0, 300.0)] {
            s.core.place(Drawing::PianoParts, size.0, size.1);
            let picture = s.tick(1.0).into_iter().rfind(|p| p.drawing == Drawing::PianoParts);
            shots.extend(picture.map(|picture| Shot { title: kind.into(), size, picture }));
        }
        if kind == "grand" {
            for size in [(328.0, 180.0), (600.0, 220.0)] {
                s.core.place(Drawing::Earnings, size.0, size.1);
                let picture = s.tick(1.0).into_iter().rfind(|p| p.drawing == Drawing::Earnings);
                shots.extend(picture.map(|picture| Shot { title: "earnings".into(), size, picture }));
            }
        }
    }
    shots
}
impl Session {
    fn key_of(&self, name: &str) -> i64 {
        let want = self.state[name].as_str().unwrap_or("A4").to_owned();
        (1..=88).find(|n| opentuner_dsp::Key::new(*n as i32).is_some_and(|k| k.name() == want)).unwrap_or(49)
    }
}

/// The colours, light or dark, from the design's own file.
fn colors(dark: bool) -> Vec<String> {
    let tokens = include_str!("../../../../design/tokens.yaml");
    Ink::ALL
        .iter()
        .map(|i| {
            let line = tokens.lines().find(|l| l.trim_start().starts_with(&format!("{}: [\"", i.word()))).expect("a colour");
            line.split('"').nth(if dark { 3 } else { 1 }).expect("two colours").to_owned()
        })
        .collect()
}
fn svg(p: &Picture, colors: &[String]) -> String {
    let mut out = String::new();
    let s = &p.strokes;
    let mut i = 0;
    let points = |from: usize, n: usize| s[from..from + 2 * n].chunks(2).map(|c| format!("{:.2},{:.2}", c[0], c[1])).collect::<Vec<_>>().join(" ");
    while i < s.len() {
        let color = |k: usize| &colors[s[i + k] as usize];
        i += match s[i] as u8 {
            1 => {
                let n = s[i + 5] as usize;
                let dash = if s[i + 4] > 0.0 { format!(" stroke-dasharray=\"{0} {0}\"", s[i + 4]) } else { String::new() };
                let _ = write!(out, "<polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"{dash}/>", points(i + 6, n), color(1), s[i + 2], s[i + 3]);
                6 + 2 * n
            }
            2 => {
                let _ = write!(out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>", s[i + 3], s[i + 4], s[i + 5].max(0.0), s[i + 6].max(0.0), s[i + 7], color(1), s[i + 2]);
                8
            }
            3 => {
                let _ = write!(out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>", s[i + 4], s[i + 5], s[i + 6].max(0.0), s[i + 7].max(0.0), s[i + 8], color(1), s[i + 2], s[i + 3]);
                9
            }
            4 => {
                let _ = write!(out, "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>", s[i + 3], s[i + 4], s[i + 5], color(1), s[i + 2]);
                6
            }
            5 => {
                let _ = write!(out, "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"{}\"/>", s[i + 4], s[i + 5], s[i + 6], color(1), s[i + 2], s[i + 3]);
                7
            }
            6 => {
                let role = TypeRole::ALL[s[i + 3] as usize];
                let size = s[i + 4];
                let anchor = ["start", "middle", "end"][(s[i + 7] * 2.0) as usize];
                let y = s[i + 6] + size * (0.95 - 1.2 * s[i + 8]);
                let weight = if role == TypeRole::Chart { 500 } else { 600 };
                let word = p.words[s[i + 9] as usize].replace('&', "&amp;").replace('<', "&lt;");
                let _ = write!(out, "<text x=\"{:.2}\" y=\"{y:.2}\" font-family=\"Inter\" font-size=\"{size}\" font-weight=\"{weight}\" text-anchor=\"{anchor}\" fill=\"{}\" fill-opacity=\"{}\">{word}</text>", s[i + 5], color(1), s[i + 2]);
                10
            }
            7 => {
                let n = s[i + 3] as usize;
                let _ = write!(out, "<polygon points=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>", points(i + 4, n), color(1), s[i + 2]);
                4 + 2 * n
            }
            8 => {
                let (x, y, w, h, columns, rows) = (s[i + 1], s[i + 2], s[i + 3], s[i + 4], s[i + 5] as usize, s[i + 6] as usize);
                let (cw, rh) = (w / columns as f32, h / rows as f32);
                for c in 0..columns {
                    for r in 0..rows {
                        let v = (s[i + 7 + c * rows + r].clamp(0.0, 1.0) * 3.999) as usize;
                        let mix = s[i + 7 + c * rows + r].clamp(0.0, 1.0) * 4.0 - v as f32;
                        for (heat, solid) in [(v, 1.0), (v + 1, mix)] {
                            let _ = write!(out, "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\" fill-opacity=\"{solid:.2}\"/>", x + c as f32 * cw, y + h - (r + 1) as f32 * rh, cw + 0.3, rh + 0.3, colors[Ink::Heat0 as usize + heat]);
                        }
                    }
                }
                7 + columns * rows
            }
            9 => {
                let _ = write!(out, "<svg x=\"{0}\" y=\"{1}\" width=\"{2}\" height=\"{3}\" viewBox=\"{0} {1} {2} {3}\">", s[i + 1], s[i + 2], s[i + 3], s[i + 4]);
                5
            }
            10 => {
                out.push_str("</svg>");
                1
            }
            other => panic!("no stroke {other}"),
        };
    }
    out
}

fn main() {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "target/look".into());
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).expect("a folder to write to");
    let shots = match std::env::args().nth(2).as_deref() {
        Some("graphs") => graphs(),
        Some("business") => business(),
        _ => session(),
    };
    for dark in [false, true] {
        let colors = colors(dark);
        let theme = if dark { "dark" } else { "light" };
        let (surface, text) = (&colors[Ink::Surface as usize], &colors[Ink::TextSecondary as usize]);
        // one picture each, and sheets with many of them together
        let mut sheet = String::new();
        let (mut y, mut x, mut row, mut number) = (12.0f32, 12.0f32, 0f32, 1);
        let mut close = |sheet: &mut String, y: f32| {
            let whole = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1640\" height=\"{y}\"><rect width=\"100%\" height=\"100%\" fill=\"{}\"/>{sheet}</svg>", colors[Ink::Background as usize]);
            std::fs::write(folder.join(format!("sheet-{theme}-{number:02}.svg")), whole).expect("written");
            sheet.clear();
            number += 1;
        };
        for (i, shot) in shots.iter().enumerate() {
            let (w, h) = shot.size;
            let drawing = svg(&shot.picture, &colors);
            let one = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"{surface}\"/>{drawing}</svg>");
            std::fs::write(folder.join(format!("{:03}-{}-{w}-{theme}.svg", i, shot.title.replace(' ', "-"))), one).expect("written");
            let _ = write!(sheet, "<text x=\"{x}\" y=\"{}\" font-family=\"Inter\" font-size=\"11\" fill=\"{text}\">{} {w}×{h}</text>", y + 10.0, shot.title);
            let _ = write!(sheet, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{surface}\"/><svg x=\"{x}\" y=\"{}\" width=\"{w}\" height=\"{h}\" overflow=\"visible\">{drawing}</svg>", x - 6.0, y + 14.0, w + 12.0, h + 12.0, y + 20.0);
            row = row.max(h + 40.0);
            x += w + 20.0;
            if i % 3 == 2 {
                (x, y, row) = (12.0, y + row, 0.0);
                if y > 1100.0 {
                    close(&mut sheet, y);
                    y = 12.0;
                }
            }
        }
        if !sheet.is_empty() {
            close(&mut sheet, y + row);
        }
    }
    println!("{} drawings", shots.len());
}
