//! Two of a tuner's devices and a server that is only made up, to try what a real one rarely shows: answers that get lost, a full server,
//! one that keeps no files, mobile data, a restart at any moment. In the end everything has to be on the server, once, and on both.
//! `cargo run --release -p openpianotuner-app --example storage`, with another CHANCE=<number> for another run of bad luck. The real server is tried by sync.rs.

use openpianotuner_app::{Core, Device, Effect, Mic, Record, Request};
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const SERVER: &str = "https://tuning.example.com";
const MINUTE: f64 = 60_000.0;

/// What the service answers, as far as the app can tell.
struct Service {
    /// Row, id of the change, and the change.
    changes: Vec<(String, String, Value)>,
    /// By name: the row, and the file with its kind.
    files: BTreeMap<String, (String, Option<(String, Vec<u8>)>)>,
    keeps_files: bool,
    room: usize,
    rows: u32,
    /// One of so many answers gets lost, and one request never arrives or meets a fault. 0 for a good line.
    trouble: u32,
    chance: u32,
    uploads: usize,
}
impl Service {
    fn roll(&mut self, of: u32) -> bool {
        self.chance = self.chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        of > 0 && (self.chance >> 8).is_multiple_of(of)
    }
    fn row(&mut self) -> String {
        self.rows += 1;
        format!("00000000-0000-4000-8000-{:012}", self.rows)
    }
    fn answer(&mut self, r: &Request) -> (Option<u16>, Vec<u8>) {
        if self.roll(self.trouble) {
            return if self.roll(2) { (Some(503), Vec::new()) } else { (None, Vec::new()) };
        }
        let answer = self.serve(r);
        if self.roll(self.trouble) { (None, Vec::new()) } else { answer }
    }
    fn serve(&mut self, r: &Request) -> (Option<u16>, Vec<u8>) {
        let path = r.url.strip_prefix(SERVER).expect("only this server is asked");
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let json = |status: u16, v: Value| (Some(status), v.to_string().into_bytes());
        let body = || serde_json::from_slice::<Value>(&r.body).expect("JSON");
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        match (r.method.as_str(), parts.as_slice()) {
            ("GET", [".well-known", "openid-configuration"]) => json(200, json!({ "authorization_endpoint": format!("{SERVER}/ui/oauth2"), "token_endpoint": format!("{SERVER}/oauth2/token") })),
            ("POST", ["oauth2", "token"]) => json(200, json!({ "access_token": "token", "refresh_token": "refresh", "expires_in": 900 })),
            ("PUT", ["api", "v1", "libraries"]) => json(200, json!({ "id": "library" })),
            ("PUT", [.., "changes"]) => {
                let change = body();
                let id = change["change_id"].as_str().expect("an id").to_owned();
                if let Some(known) = self.changes.iter().find(|c| c.1 == id) {
                    assert_eq!(known.2["body"], change["body"], "a change is never sent again with other words");
                    return json(200, json!({}));
                }
                assert!(!change["record"].as_str().is_some_and(|r| r.starts_with("image/") || r.starts_with("sound/")), "no file is in the log");
                let row = self.row();
                self.changes.push((row, id, change));
                json(201, json!({}))
            }
            ("GET", [.., "changes"]) => {
                let from: usize = query.split('&').find_map(|q| q.strip_prefix("cursor=")).map_or(0, |c| c.parse().expect("ours"));
                let at = |i: usize| format!("2026-12-27T{:02}:{:02}:{:02}.000Z", i / 3600, i / 60 % 60, i % 60);
                let items: Vec<Value> = self.changes.iter().enumerate().skip(from).take(200).filter(|(_, c)| !c.0.is_empty()).map(|(i, c)| json!({ "id": c.0, "change_id": c.1, "received_at": at(i), "record": c.2["record"], "deleted": c.2["deleted"], "changed_at": c.2["changed_at"] })).collect();
                let next = (from + 200 < self.changes.len()).then(|| (from + 200).to_string());
                json(200, json!({ "items": items, "next": next }))
            }
            ("GET", [.., "changes", row]) => self.changes.iter().find(|c| c.0 == *row).map_or((Some(404), Vec::new()), |c| json(200, c.2.clone())),
            // its place in the order stays empty
            ("DELETE", [.., "changes", row]) => {
                self.changes.iter_mut().filter(|c| c.0 == *row).for_each(|c| c.0.clear());
                (Some(204), Vec::new())
            }
            (_, [_, _, _, _, "files", ..]) if !self.keeps_files => (Some(404), Vec::new()),
            ("GET", [.., "files"]) => json(200, json!({ "items": [] })),
            ("PUT", [.., "files"]) => {
                let name = body()["name"].as_str().expect("a name").to_owned();
                let row = self.row();
                let known = self.files.entry(name).or_insert((row, None));
                json(200, json!({ "id": known.0, "content": { "state": if known.1.is_some() { "ready" } else { "empty" } } }))
            }
            ("PUT", [.., "files", row, "content"]) => {
                let used: usize = self.files.values().filter_map(|f| f.1.as_ref()).map(|f| f.1.len()).sum();
                let kind = r.headers.iter().find(|h| h.0 == "Content-Type").expect("a kind").1.clone();
                let Some(file) = self.files.values_mut().find(|f| f.0 == *row) else { return (Some(404), Vec::new()) };
                if used + r.body.len() > self.room {
                    return (Some(413), Vec::new());
                }
                assert!(file.1.as_ref().is_none_or(|f| f.1 == r.body), "a file never changes");
                assert!(r.body.starts_with(if kind == "audio/flac" { b"fLaC" } else { &[0xff, 0xd8] }));
                file.1 = Some((kind, r.body.clone()));
                self.uploads += 1;
                (Some(200), Vec::new())
            }
            ("GET", [.., "files", row, "content"]) => self.files.values().find(|f| f.0 == *row).and_then(|f| f.1.clone()).map_or((Some(404), Vec::new()), |f| (Some(200), f.1)),
            ("DELETE", [.., "files", row]) => {
                let before = self.files.len();
                self.files.retain(|_, f| f.0 != *row);
                (Some(if self.files.len() < before { 204 } else { 404 }), Vec::new())
            }
            _ => panic!("what is {} {path}?", r.method),
        }
    }
    fn full(&self) -> BTreeMap<String, Vec<u8>> {
        self.files.iter().filter_map(|(k, f)| Some((k.clone(), f.1.as_ref()?.1.clone()))).collect()
    }
}

struct Phone {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    kept: BTreeMap<String, Record>,
    service: Rc<RefCell<Service>>,
    online: bool,
    metered: Option<bool>,
    page: String,
    played: Vec<Vec<f32>>,
    shared: Vec<Value>,
    asked: usize,
    /// Answers come some ticks later.
    coming: Vec<(u32, u64, Option<u16>, Vec<u8>)>,
}
impl Phone {
    fn new(kept: BTreeMap<String, Record>, now: f64, service: &Rc<RefCell<Service>>, seed: u8) -> Phone {
        let mut core = Core::new(Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: 0, clock_24_hours: true, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [seed; 32] });
        // files stay with the device
        core.restore(kept.values().filter(|r| !r.key.starts_with("image/") && !r.key.starts_with("sound/")).cloned().collect());
        let mut p = Phone { core, now, state: Map::new(), kept, service: service.clone(), online: true, metered: None, page: String::new(), played: Vec::new(), shared: Vec::new(), asked: 0, coming: Vec::new() };
        p.tick(16.0);
        p.act("app.tab", json!({ "tab": "tune" }));
        p
    }
    fn restart(&mut self, seed: u8) {
        let (online, metered) = (self.online, self.metered);
        *self = Phone { online, ..Phone::new(std::mem::take(&mut self.kept), self.now, &self.service, seed) };
        if let Some(m) = metered {
            self.metered(m);
        }
    }
    fn metered(&mut self, on: bool) {
        self.metered = Some(on);
        self.core.metered(on);
    }
    fn tick(&mut self, ms: f64) {
        self.now += ms;
        for c in &mut self.coming {
            c.0 = c.0.saturating_sub(1);
        }
        for (_, id, status, body) in self.coming.extract_if(.., |c| c.0 == 0).collect::<Vec<_>>() {
            self.core.answered(id, status, &body);
        }
        let t = self.core.tick(self.now);
        if let Some(Ok(Value::Object(changes))) = t.state.map(|s| serde_json::from_str(&s)) {
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Save(r) => drop(self.kept.insert(r.key.clone(), r)),
                Effect::SaveSecret { key, text } => drop(self.kept.insert(key.clone(), Record { key, text, blob: Vec::new() })),
                Effect::Delete { key } | Effect::DeleteSecret { key } => drop(self.kept.remove(&key)),
                Effect::Load { key } => {
                    let file = self.kept.get(&key).map(|r| r.blob.clone());
                    self.core.loaded(&key, file);
                }
                Effect::Fetch(r) => {
                    self.asked += 1;
                    let (status, body) = if self.online { self.service.borrow_mut().answer(&r) } else { (None, Vec::new()) };
                    self.coming.push((3, r.id, status, body));
                }
                Effect::SignIn { page, .. } => self.page = page,
                Effect::Play { samples, .. } => self.played.push(samples),
                Effect::Share { files, .. } => self.shared = files.iter().map(|f| serde_json::from_slice(&f.data).expect("JSON")).collect(),
                _ => {}
            }
        }
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 20.0) as usize {
            self.tick(50.0);
        }
    }
    fn act(&mut self, name: &str, mut args: Value) {
        args["do"] = name.into();
        self.core.act(&args.to_string());
        self.tick(16.0);
    }
    fn set(&mut self, name: &str, value: impl Into<Value>) {
        self.act(name, json!({ "value": value.into() }));
    }
    fn go(&mut self, name: &str) {
        self.act(name, json!({}));
    }
    fn text(&self, key: &str) -> &str {
        self.state[key].as_str().unwrap_or("?")
    }
    fn strike(&mut self, key: u8) {
        self.set("test.setKey", key.to_string());
        self.go("test.strike");
        for _ in 0..400 {
            self.tick(16.0);
        }
    }
    fn sign_in(&mut self) {
        self.set("settings.setServer", "tuning.example.com");
        self.go("settings.signIn");
        self.wait(1.0);
        let state = self.page.split(['?', '&']).find_map(|p| p.strip_prefix("state=")).expect("a state").to_owned();
        self.core.came_back(&format!("opentuner://signed-in?code=abc&state={state}"));
        self.wait(5.0);
    }
    fn sync(&mut self) {
        self.go("settings.sync");
        self.wait(20.0);
    }
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        self.kept.iter().filter(|(k, _)| k.starts_with("sound/") || k.starts_with("image/")).map(|(k, r)| (k.clone(), r.blob.clone())).collect()
    }
    /// The files that should be there, by the strikes, photos and recordings.
    fn wanted(&self) -> BTreeSet<String> {
        let live = |kind: &str, file: &str| self.kept.iter().filter_map(|(k, r)| Some(format!("{file}/{}", k.strip_prefix(kind).filter(|_| !r.text.contains("\"deleted\":true"))?))).collect::<Vec<_>>();
        let sessions = self.kept.iter().filter(|(k, _)| k.starts_with("session/")).flat_map(|(_, r)| {
            let v: Value = serde_json::from_str(&r.text).expect("JSON");
            let parts = v["parts"].as_object().cloned().unwrap_or_default();
            parts.values().flat_map(|p| p["sounds"].as_array().cloned().unwrap_or_default()).map(|s| format!("sound/{}", s[0].as_str().expect("an id"))).collect::<Vec<_>>()
        });
        live("strike/", "sound").into_iter().chain(live("photo/", "image")).chain(sessions).collect()
    }
    fn shared_records(&self) -> BTreeMap<String, String> {
        let kinds = ["piano/", "visit/", "strike/", "photo/", "setting/", "session/", "client/"];
        self.kept.iter().filter(|(k, _)| kinds.iter().any(|s| k.starts_with(s))).map(|(k, r)| (k.clone(), if r.text.contains("\"deleted\":true") { "deleted".into() } else { r.text.clone() })).collect()
    }
    fn unsent(&self) -> usize {
        self.kept.keys().filter(|k| k.starts_with("unsent/") || k.starts_with("drop/") || k.starts_with("fetch/")).count()
    }
}
fn check(what: &str, right: bool) {
    println!("{} {what}", if right { "ok   " } else { "WRONG" });
    if !right {
        std::process::exit(1);
    }
}

/// Records another version of the app wrote, one a line, for a start with those.
fn read_records(path: &str) -> BTreeMap<String, Record> {
    let hex = |t: &str| t.as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).expect("hex"), 16).expect("hex")).collect();
    let lines = std::fs::read_to_string(path).expect("the records");
    lines.lines().map(|l| serde_json::from_str::<Value>(l).expect("JSON")).map(|v| Record { key: v["key"].as_str().expect("a key").into(), text: v["text"].as_str().expect("a text").into(), blob: hex(v["blob"].as_str().expect("a blob")) }).map(|r| (r.key.clone(), r)).collect()
}

fn main() {
    let start = 1_798_365_600_000.0;
    let service = Rc::new(RefCell::new(Service { changes: Vec::new(), files: BTreeMap::new(), keeps_files: true, room: usize::MAX, rows: 0, trouble: 0, chance: 7, uploads: 0 }));

    println!("-- without an account --");
    let old = std::env::args().nth(1).map(|path| read_records(&path)).unwrap_or_default();
    let raw: BTreeMap<String, Vec<u8>> = old.values().filter(|r| r.key.starts_with("clip/") || r.key.starts_with("piece/")).map(|r| (r.key.split_once('/').expect("a slash").1.replace('/', "."), r.blob.clone())).collect();
    let mut phone = Phone::new(old, start, &service, 1);
    phone.set("piano.setName", "Church");
    phone.go("tune.skipSweep");
    phone.wait(5.0);
    for key in [40, 44, 49] {
        phone.strike(key);
    }
    phone.wait(15.0);
    let (wanted, files) = (phone.wanted(), phone.files());
    check(&format!("Every sound is a file of its own ({} of them)", files.len()), wanted == files.keys().cloned().collect() && files.len() >= 3);
    check("No record holds sound any more", phone.kept.iter().all(|(k, r)| r.blob.is_empty() || k.starts_with("sound/")));
    if !raw.is_empty() {
        let (before, after) = (raw.values().map(Vec::len).sum::<usize>(), files.iter().filter(|(k, _)| raw.contains_key(&k[6..])).map(|f| f.1.len()).sum::<usize>());
        check(&format!("The sounds of the earlier version are all there, {} KB in place of {}", after / 1000, before / 1000), raw.keys().all(|id| files.contains_key(&format!("sound/{id}"))));
    }
    phone.restart(2);
    phone.wait(1.0);
    let strike = phone.kept.keys().rfind(|k| k.starts_with("strike/")).expect("a strike")["strike/".len()..].to_owned();
    phone.act("tune.playStrike", json!({ "id": strike }));
    phone.wait(0.5);
    check("After a restart a strike still plays, with no connection needed", phone.played.len() == 1 && phone.played[0].len() > 10_000 && phone.asked == 0);

    println!("-- signing in --");
    phone.set("settings.setTheme", "dark");
    phone.act("photo.take", json!({ "whole": true }));
    phone.core.photo([&[0xff, 0xd8][..], &[7; 5000]].concat());
    phone.sign_in();
    phone.wait(60.0);
    check("The server has every file, letter by letter", service.borrow().full() == phone.files() && phone.unsent() == 0);
    println!("      {} | {}", phone.text("settings.accountText"), phone.text("settings.files"));
    let mut tablet = Phone::new(BTreeMap::new(), start + 3.0 * MINUTE, &service, 3);
    tablet.set("settings.setKeyNames", "solfege");
    tablet.sign_in();
    tablet.wait(60.0);
    check("Another device gets the theme, and keeps what was picked there", tablet.text("settings.theme") == "dark" && tablet.text("settings.keyNames") == "solfege");
    check("The photo and the sounds of the newest visits are there without asking", phone.files().keys().any(|k| k.starts_with("image/")) && phone.files().iter().all(|(k, f)| !k.starts_with("image/") || tablet.files().get(k) == Some(f)) && tablet.files().contains_key(&format!("sound/{strike}")));
    tablet.online = false;
    tablet.act("tune.playStrike", json!({ "id": strike }));
    tablet.wait(1.0);
    check("It plays the same there, without a connection", tablet.played.last() == phone.played.last());
    tablet.online = true;

    println!("-- settings on both while offline --");
    phone.sync();
    tablet.sync();
    phone.sync();
    (phone.online, tablet.online) = (false, false);
    phone.set("settings.setA4", 442);
    tablet.set("settings.setTheme", "light");
    tablet.wait(30.0);
    phone.wait(30.0);
    (phone.online, tablet.online) = (true, true);
    for _ in 0..2 {
        phone.sync();
        tablet.sync();
    }
    check("Both changes count on both", [&phone, &tablet].iter().all(|p| p.text("settings.theme") == "light" && p.state["settings.a4"] == 442.0 && p.text("settings.keyNames") == "solfege"));

    println!("-- a sound that is only on the server --");
    let sound = format!("sound/{strike}");
    let kept = tablet.kept.remove(&sound).expect("it was there");
    tablet.kept.remove(&format!("clip/{strike}"));
    tablet.online = false;
    tablet.restart(4);
    tablet.act("tune.playStrike", json!({ "id": strike }));
    tablet.wait(20.0);
    println!("      {}", tablet.text("app.notice"));
    check("Without a connection it says so", tablet.played.is_empty() && tablet.state["app.hasNotice"] == true);
    tablet.go("app.clearNotice");
    tablet.online = true;
    tablet.wait(120.0);
    check("With one it comes back by itself", tablet.kept.get(&sound).is_some_and(|r| r.blob == kept.blob));

    println!("-- mobile data --");
    phone.metered(true);
    let before = service.borrow().uploads;
    phone.strike(52);
    phone.wait(120.0);
    println!("      {}", phone.text("settings.files"));
    check("On mobile data the strike is sent and its sound waits", service.borrow().uploads == before && phone.kept.keys().any(|k| k.starts_with("unsent/sound/")) && !phone.kept.keys().any(|k| k.starts_with("unsent/strike/")));
    phone.restart(5);
    phone.wait(30.0);
    phone.set("settings.setMobileData", true);
    phone.wait(30.0);
    check("Unless the person lets it, also after a restart", service.borrow().uploads == before + 1 && phone.unsent() == 0);
    phone.set("settings.setMobileData", false);
    phone.metered(false);

    println!("-- a full server --");
    service.borrow_mut().room = 0;
    phone.strike(53);
    phone.wait(120.0);
    println!("      {}", phone.text("settings.files"));
    check("It says so and keeps the sound", phone.text("settings.files").contains("no room") && phone.wanted().iter().all(|k| phone.files().contains_key(k)));
    service.borrow_mut().room = usize::MAX;
    phone.sync();
    phone.wait(30.0);
    check("Once there is room, it goes", service.borrow().full().keys().cloned().collect::<BTreeSet<_>>() == phone.wanted() && phone.unsent() == 0);

    println!("-- deleting --");
    for off in [0.0, 9.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 0.5] {
        phone.set("test.setOff", off);
        phone.strike(57);
    }
    phone.sync();
    phone.wait(60.0);
    tablet.sync();
    check("A ninth strike lets go of the worst, and its sound is gone everywhere", service.borrow().full().keys().cloned().collect::<BTreeSet<_>>() == phone.wanted() && phone.files().keys().cloned().collect::<BTreeSet<_>>() == phone.wanted());
    let photo = phone.kept.keys().find(|k| k.starts_with("photo/")).expect("a photo")["photo/".len()..].to_owned();
    phone.act("photo.open", json!({ "id": photo }));
    phone.go("photo.delete");
    phone.sync();
    phone.wait(30.0);
    tablet.sync();
    tablet.wait(30.0);
    check("So is a deleted photo", ![&phone.files(), &tablet.files(), &service.borrow().full()].iter().any(|f| f.contains_key(&format!("image/{photo}"))));

    println!("-- a recording for training --");
    phone.act("app.open", json!({ "screen": "recording" }));
    phone.core.mic(Mic::On);
    phone.act("recording.start", json!({ "id": "room" }));
    let mut chance = 1u32;
    for _ in 0..450 {
        let noise: Vec<f32> = (0..2400).map(|_| { chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (chance >> 16) as f32 / 65_536.0 * 0.01 - 0.005 }).collect();
        phone.core.hear(&noise, 48_000.0);
        phone.tick(50.0);
    }
    phone.go("recording.pause");
    phone.core.mic(Mic::Off);
    phone.go("app.close");
    phone.go("recording.export");
    phone.wait(2.0);
    let here = std::mem::take(&mut phone.shared);
    phone.sync();
    phone.wait(60.0);
    tablet.sync();
    tablet.wait(5.0);
    println!("      {}", tablet.text("recording.total"));
    tablet.go("recording.export");
    tablet.wait(30.0);
    let samples = |files: &[Value]| files.iter().flat_map(|f| f["pieces"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>();
    check("Another device exports the same recording, sound and all", !samples(&here).is_empty() && samples(&here).iter().all(|p| p["samples"].as_str().is_some_and(|s| s.len() > 1000)) && samples(&here) == samples(&tablet.shared));
    phone.go("piano.export");
    phone.wait(3.0);
    tablet.go("piano.export");
    tablet.wait(60.0);
    let strikes = |files: &[Value]| files.iter().flat_map(|f| f["strikes"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>();
    check("And the same piano", !strikes(&phone.shared).is_empty() && strikes(&phone.shared).iter().all(|s| s["sound"].is_string()) && strikes(&phone.shared) == strikes(&tablet.shared));

    println!("-- a server that keeps no files --");
    service.borrow_mut().keeps_files = false;
    phone.restart(6);
    phone.wait(20.0);
    phone.strike(60);
    phone.wait(60.0);
    println!("      {} | {}", phone.text("settings.accountText"), phone.text("settings.files"));
    check("The strikes go there, the sounds stay here", phone.text("settings.files").contains("doesn't keep") && !phone.kept.keys().any(|k| k.starts_with("unsent/strike/")));
    let asked = phone.asked;
    phone.wait(600.0);
    check("It doesn't ask again and again", phone.asked - asked < 12);
    service.borrow_mut().keeps_files = true;
    phone.sync();
    phone.wait(30.0);
    check("Once it does, they go there", service.borrow().full().keys().cloned().collect::<BTreeSet<_>>() == phone.wanted());

    println!("-- a bad line, restarts at any moment, and work on both --");
    service.borrow_mut().trouble = 5;
    let mut chance = std::env::var("CHANCE").map_or(11u32, |c| c.parse().expect("a number"));
    let mut roll = move |of: u32| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 8) % of
    };
    for turn in 0..60u8 {
        for (which, p) in [&mut phone, &mut tablet].into_iter().enumerate() {
            p.now = p.now.max(start + 60.0 * MINUTE + f64::from(turn) * 10.0 * MINUTE);
            match roll(7) {
                0 => p.restart(20 + 2 * turn + which as u8), // no two starts have the same chance
                1 => p.online = !p.online,
                2 => p.set("settings.setA4", 435 + roll(10)),
                3 => {
                    p.act("app.open", json!({ "screen": "visit" }));
                    p.act("photo.take", json!({ "whole": true }));
                    p.core.photo([&[0xff, 0xd8][..], &[turn; 900]].concat());
                    p.tick(16.0);
                }
                4 => {
                    if let Some(id) = p.kept.iter().find(|(k, r)| k.starts_with("photo/") && !r.text.contains("\"deleted\":true")).map(|k| k.0["photo/".len()..].to_owned()) {
                        p.act("photo.open", json!({ "id": id }));
                        p.go("photo.delete");
                    }
                }
                _ => p.strike(57),
            }
            p.wait(f64::from(roll(20)));
        }
    }
    service.borrow_mut().trouble = 0;
    (phone.online, tablet.online) = (true, true);
    for _ in 0..6 {
        for p in [&mut phone, &mut tablet] {
            p.sync();
            p.wait(60.0);
        }
        // a picture that wasn't there yet is asked for again ten minutes later
        phone.now += 11.0 * MINUTE;
        tablet.now += 11.0 * MINUTE;
    }
    let (a, b) = (phone.shared_records(), tablet.shared_records());
    for (k, v) in a.iter().filter(|(k, v)| b.get(*k) != Some(v)) {
        println!("  {k}\n    {v}\n    {:?}", b.get(k));
    }
    check("Both hold the same", a.len() == b.len() && a == b);
    check("Nothing waits any more", phone.unsent() == 0 && tablet.unsent() == 0);
    let there = service.borrow().full();
    let extra: Vec<_> = there.keys().filter(|k| !phone.wanted().contains(*k)).collect();
    let missing: Vec<_> = phone.wanted().into_iter().filter(|k| !there.contains_key(k)).collect();
    println!("      {} files, {} rows without one, too many {extra:?}, missing {missing:?}", there.len(), service.borrow().files.values().filter(|f| f.1.is_none()).count());
    check("The server has every file and none that was deleted", extra.is_empty() && missing.is_empty());
    for p in [&phone, &tablet] {
        for k in p.files().iter().filter(|(k, f)| there.get(*k) != Some(f)).map(|f| f.0) {
            println!("      {k}: {:?}", p.kept.iter().filter(|r| r.0.contains(&k[6..])).map(|(k, r)| (k, &r.text, r.blob.len())).collect::<Vec<_>>());
        }
    }
    check("What each device has is what the server has", [&phone, &tablet].iter().all(|p| p.files().iter().all(|(k, f)| there.get(k) == Some(f))));

    println!("-- a list of earlier work, added on two devices before either has an account --");
    service.replace(Service { changes: Vec::new(), files: BTreeMap::new(), keeps_files: true, room: usize::MAX, rows: 0, trouble: 0, chance: 7, uploads: 0 });
    let list = "Date,Client,Charge,Notes\n2025-02-23,Ada Bell,75,Tuning\n2025-04-03,Ada Bell,95,Tuning\n2026-04-04,Cora Dunn,0,Tuning";
    let mut two = [4, 5].map(|seed| Phone::new(BTreeMap::new(), start + f64::from(seed) * MINUTE, &service, seed));
    for p in &mut two {
        p.act("app.open", json!({ "screen": "pastWork" }));
        p.set("past.setText", list);
        p.go("past.add");
    }
    let alive = |p: &Phone| {
        let is = |kind: &str| p.kept.iter().filter(|(k, r)| k.starts_with(kind) && k.contains("/past") && !r.text.contains("\"deleted\":true")).count();
        ["client/", "piano/", "visit/", "service/", "invoice/", "payment/"].map(is)
    };
    for p in &mut two {
        p.sign_in();
        p.wait(60.0);
    }
    two.iter_mut().for_each(|p| p.sync());
    check("Both have each client, visit and payment once", two.iter().all(|p| alive(p) == [2, 2, 3, 3, 2, 2] && p.unsent() == 0) && two[0].shared_records() == two[1].shared_records());
    two[0].set("report.setPeriod", "all");
    check("What came in counts once", two[0].text("report.taken") == "$170.00");
    let listed = two[0].state["past.before"].as_array().cloned().unwrap_or_default();
    check("It is listed once", listed.len() == 1);
    two[0].act("past.askUndo", json!({ "id": listed[0]["id"] }));
    two[0].go("past.undo");
    two.iter_mut().for_each(|p| p.sync());
    two.iter_mut().for_each(|p| p.wait(60.0));
    println!("      {}", two[0].text("past.done"));
    check("Taken out on one, it is gone on the other", two.iter().all(|p| alive(p) == [0; 6]));
}
