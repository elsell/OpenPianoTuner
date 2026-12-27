//! What a phone does with packs of newer screens, good and bad ones, with a real core and a made-up clock.
//! `tools/try-screens.sh` makes a key and a pack for it and runs it.

use ed25519_dalek::{Signer, SigningKey};
use opentuner_app::generated::{FITS, HASH};
use opentuner_app::{Core, Device, Effect, Mic, Record};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const HOUR: f64 = 3_600_000.0;

struct Phone {
    app: &'static str,
    core: Core,
    now: f64,
    kept: BTreeMap<String, Record>,
    state: Map<String, Value>,
    texts: Value,
    /// The newer screens the core told last, `[]` when the app's own count.
    screens: Value,
    asked: Vec<String>,
    /// Milliseconds the core was busy at most, since taking a pack in must not be felt.
    longest: f64,
    /// None without a connection.
    server: Option<BTreeMap<String, Vec<u8>>>,
}
impl Phone {
    fn new(app: &'static str, server: Option<BTreeMap<String, Vec<u8>>>, mut kept: BTreeMap<String, Record>, now: f64) -> Phone {
        // a tuner's, who has answered the first question before
        let role = Record { key: "role".into(), text: json!({ "v": 1, "role": "tuner" }).to_string(), blob: Vec::new() };
        kept.entry(role.key.clone()).or_insert(role);
        let mut core = Core::new(Device { app: app.into(), minutes_from_utc: 0, clock_24_hours: true, languages: Vec::new(), camera: true, reminds: true, back: String::new(), seed: [7; 32] });
        core.restore(kept.values().cloned().collect());
        let mut p = Phone { app, core, now, kept, state: Map::new(), texts: Value::Null, screens: json!([]), asked: Vec::new(), longest: 0.0, server };
        p.wait(1.0);
        p
    }
    /// Closed and opened again, by itself or by the person: only what was stored is left.
    fn restart(&mut self) {
        *self = Phone::new(self.app, self.server.take(), std::mem::take(&mut self.kept), self.now + 1000.0);
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 10.0) as usize {
            self.tick(100.0);
        }
    }
    fn tick(&mut self, ms: f64) {
        self.now += ms;
        let began = std::time::Instant::now();
        let t = self.core.tick(self.now);
        self.longest = self.longest.max(began.elapsed().as_secs_f64() * 1000.0);
        if let Some(words) = t.words {
            self.texts = serde_json::from_str(&words).expect("words");
        }
        if let Some(screens) = t.screens {
            self.screens = serde_json::from_str(&screens).expect("screens");
        }
        if let Some(Ok(Value::Object(changes))) = t.state.map(|s| serde_json::from_str(&s)) {
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Save(r) => drop(self.kept.insert(r.key.clone(), r)),
                Effect::Delete { key } => drop(self.kept.remove(&key)),
                Effect::Fetch(r) => {
                    let name = r.url.split_once(FITS).map_or(r.url.as_str(), |u| u.1).trim_start_matches('/').to_owned();
                    let answer = self.server.as_ref().map(|s| s.get(&name).map_or((404, Vec::new()), |f| (200, f.clone())));
                    self.asked.push(name);
                    match answer {
                        Some((status, body)) => self.core.answered(r.id, Some(status), &body),
                        None => self.core.answered(r.id, None, &[]),
                    }
                }
                _ => {}
            }
        }
    }
    fn act(&mut self, action: Value) {
        self.core.act(&action.to_string());
        self.tick(16.0);
    }
    /// Opens Settings, looks at it for a while and closes it.
    fn use_settings(&mut self) {
        self.act(json!({ "do": "app.open", "screen": "settings" }));
        self.wait(8.0);
        self.act(json!({ "do": "app.close" }));
    }
    fn is_new(&self) -> bool {
        self.screens.as_array().is_some_and(|s| !s.is_empty())
    }
}

fn check(what: &str, right: bool) {
    println!("{} {what}", if right { "ok   " } else { "WRONG" });
    if !right {
        std::process::exit(1);
    }
}
fn server(number: u64, hash: &str, file: Vec<u8>) -> Option<BTreeMap<String, Vec<u8>>> {
    Some(BTreeMap::from([("newest".to_owned(), format!("{number} {hash}\n").into_bytes()), (format!("{number}.json"), file)]))
}

fn main() {
    let folder = std::env::args().nth(1).expect("the folder with packs");
    let seed = std::env::var("TRIAL_SEED").expect("the trial key");
    let seed: Vec<u8> = (0..32).map(|i| u8::from_str_radix(&seed[2 * i..2 * i + 2], 16).expect("hex")).collect();
    let key = SigningKey::from_bytes(seed.as_slice().try_into().expect("32 bytes"));
    let read = |name: &str| std::fs::read(format!("{folder}/{FITS}/{name}")).unwrap_or_else(|e| panic!("{name}: {e}. Does the pack fit this core?"));
    let newest = String::from_utf8(read("newest")).expect("text");
    let (number, hash) = newest.trim().split_once(' ').expect("a number and a hash");
    let number: u64 = number.parse().expect("a number");
    let good = read(&format!("{number}.json"));
    check("the changed design makes another pack than the app came with", hash != HASH);
    let body: Value = serde_json::from_slice(good.splitn(2, |b| *b == b'\n').nth(1).expect("a body")).expect("JSON");
    // the same pack with something changed, and signed by whom?
    let signed = |by: &SigningKey, change: &dyn Fn(&mut Value)| {
        let mut b = body.clone();
        change(&mut b);
        let text = b.to_string();
        let signature: String = by.sign(text.as_bytes()).to_bytes().iter().map(|b| format!("{b:02x}")).collect();
        format!("{signature}\n{text}").into_bytes()
    };
    let all_well = || server(number, hash, good.clone());
    let start = number as f64 * 1000.0;
    let phone = |server| Phone::new("OpenTuner 0.1.0", server, BTreeMap::new(), start);

    let mut p = phone(all_well());
    p.wait(5.0);
    println!("      the longest tick with it took {:.1} ms", p.longest);
    check("a new pack is there moments after the start", p.is_new() && p.asked == ["newest", &format!("{number}.json")]);
    check("with its words", p.texts["texts"].as_object().is_some_and(|t| t.values().any(|w| w == "Changed without a new version")));
    check("Settings says so", p.state["settings.screens"].as_str().is_some_and(|s| s.starts_with("Newer screens, from")));
    check("What's new says so", p.state["news.list"][1]["title"] == "A trial of newer screens");
    p.use_settings();
    p.server = None;
    p.restart();
    check("it is there at once after a restart without a connection", p.is_new());
    p.wait(1300.0);
    check("without a connection it looks again after a while, and nothing changes", p.asked.len() >= 2 && p.is_new());
    p.app = "OpenTuner 0.2.0";
    p.restart();
    check("a newer app shows its own screens", !p.is_new() && !p.kept.contains_key("screens/file"));

    let mut p = phone(None);
    p.wait(5.0);
    check("without any connection the app's own screens are there", !p.is_new() && !p.texts["texts"].is_null());
    p.act(json!({ "do": "app.tab", "tab": "tune" }));
    p.act(json!({ "do": "test.strike" }));
    p.wait(6.0);
    p.server = all_well();
    p.wait(700.0);
    check("a pack that comes during a tuning waits", !p.is_new() && p.kept.contains_key("screens/next"));
    p.restart();
    p.wait(5.0);
    check("also when the app is opened again on the way", !p.is_new());
    p.now += 2.0 * HOUR;
    p.restart();
    check("and takes over once the job is over", p.is_new());

    let mut p = phone(None);
    p.core.mic(Mic::On);
    p.server = all_well();
    p.wait(700.0);
    check("nothing is asked for while it listens", p.asked.len() == 1);

    let mut p = phone(None);
    p.act(json!({ "do": "app.open", "screen": "settings" }));
    p.server = all_well();
    p.wait(3000.0);
    check("nothing changes under an open sheet", !p.is_new());

    p.restart();
    check("the next start takes it, whatever is touched first", p.is_new());

    let stranger = SigningKey::from_bytes(&[9; 32]);
    let mut torn = good.clone();
    let last = torn.len() - 200;
    torn[last] ^= 1;
    for (what, file) in [
        ("signed by someone else", signed(&stranger, &|_| {})),
        ("changed on the way", torn),
        ("cut short", good[..good.len() / 2].to_vec()),
        ("made for another app", signed(&key, &|b| b["fits"] = "0000000000000000".into())),
        ("made for the version before", signed(&key, &|b| b["from"] = "0.0.9".into())),
        ("with a live screen", signed(&key, &|b| b["screens"][0]["id"] = "tune".into())),
        ("with a screen there isn't", signed(&key, &|b| b["screens"][0]["id"] = "market".into())),
        ("with a control the app hasn't got", signed(&key, &|b| b["screens"][0]["body"][0]["type"] = "carousel".into())),
        ("with an action it hasn't got", signed(&key, &|b| b["screens"][0]["titleOpens"] = json!({ "do": "app.sell" }))),
        ("without English", signed(&key, &|b| b["languages"][0]["tag"] = "fr".into())),
        ("with a text missing", signed(&key, &|b| b["languages"][0]["texts"] = "language-name = English\n".into())),
        ("that isn't a pack", b"<html>Sign in to this network</html>".to_vec()),
    ] {
        let mut p = phone(server(number, hash, file));
        p.wait(20.0);
        check(&format!("a pack {what} changes nothing"), !p.is_new() && !p.kept.contains_key("screens/next"));
        p.server = all_well();
        p.restart();
        p.wait(5.0);
        check("  and a good one still comes through", p.is_new());
    }

    let mut p = phone(all_well());
    p.wait(5.0);
    p.core.refuse_screens();
    p.wait(1.0);
    check("a pack the app can't draw gives way to its own screens", !p.is_new() && !p.kept.contains_key("screens/file"));
    p.restart();
    p.wait(5.0);
    check("  for good", !p.is_new());
    let next = signed(&key, &|b| b["number"] = (number + 1).into());
    p.server = server(number + 1, "another", next);
    p.restart();
    p.wait(5.0);
    check("  until a newer one", p.is_new());

    let mut p = phone(all_well());
    p.wait(8.0);
    p.act(json!({ "do": "app.open", "screen": "settings" }));
    p.restart();
    check("the app closing once on a new screen may have been anything", { p.wait(1.0); p.is_new() });
    p.act(json!({ "do": "app.open", "screen": "settings" }));
    p.restart();
    p.wait(5.0);
    check("the second time its own screens are back", !p.is_new());

    let mut p = phone(all_well());
    p.wait(5.0);
    p.use_settings();
    for _ in 0..3 {
        p.act(json!({ "do": "app.open", "screen": "settings" }));
        p.restart();
    }
    check("a pack that has proven itself stays", p.is_new());
    p.server = server(number - 5, "older", signed(&key, &|b| b["number"] = (number - 5).into()));
    p.now += 7.0 * HOUR;
    p.restart();
    p.wait(5.0);
    check("no older one replaces it", p.is_new() && p.asked == ["newest"]);
    println!("All as it should be.");
}
