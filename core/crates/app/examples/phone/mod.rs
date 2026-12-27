//! A device with a real core and no app around it, for the examples that talk to the running backend. The clock is made up and runs
//! fast; the network and the server are real.
#![allow(dead_code)] // each example uses a part of it

use opentuner_app::{Contact, Core, Device, Effect, Record, Request};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const BACK: &str = "opentuner://signed-in";
pub const HOUR: f64 = 3_600_000.0;

/// One question, asked by curl, which follows no redirects, just as the apps do.
pub fn ask(r: &Request) -> Option<(u16, Vec<u8>)> {
    let mut curl = Command::new("curl");
    curl.args(["-sS", "--max-time", "60", "-X", &r.method, "--data-binary", "@-", "-w", "%{stderr}%{http_code}", &r.url]);
    if let Ok(trusted) = std::env::var("SSL_CERT_FILE") {
        curl.args(["--cacert", &trusted]);
    }
    for (name, value) in &r.headers {
        curl.args(["-H", &format!("{name}: {value}")]);
    }
    let mut curl = curl.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()?;
    curl.stdin.take()?.write_all(&r.body).ok()?;
    let answer = curl.wait_with_output().ok()?;
    Some((String::from_utf8(answer.stderr).ok()?.parse().ok()?, answer.stdout))
}

pub struct Phone {
    pub name: &'static str,
    pub core: Core,
    pub now: f64,
    pub state: Map<String, Value>,
    /// What the app would have stored, secrets and records alike.
    pub kept: BTreeMap<String, Record>,
    pub secrets: Vec<String>,
    pub online: bool,
    /// Every request that went out, as method and path.
    pub sent: Vec<String>,
    /// The next change goes out, but its answer never comes.
    pub lose_next_answer: bool,
    /// The next request carries a token the server refuses.
    pub spoil_next_token: bool,
    pub page: Option<String>,
    /// The tab the core turned to by itself, the message it handed over last, and the files.
    pub tab: String,
    pub message: String,
    pub files: Vec<(String, Vec<u8>)>,
}
impl Phone {
    /// A tuner's device, new or with what was stored on it.
    pub fn new(name: &'static str, records: BTreeMap<String, Record>, now: f64) -> Phone {
        let is_new = records.is_empty();
        let mut p = Phone::start(name, records, now);
        if is_new {
            p.set("role.choose", "tuner");
        }
        p.act("app.tab", json!({ "tab": "tune" })); // a technician's app opens on their day, an owner's stays where it is
        p
    }
    pub fn start(name: &'static str, records: BTreeMap<String, Record>, now: f64) -> Phone {
        // a real device takes this from its own source of chance; here it only has to differ at each start
        let mut seed = [0; 32];
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut seed)).expect("random bytes");
        let mut core = Core::new(Device { app: "OpenTuner 0.1.0".into(), minutes_from_utc: 0, clock_24_hours: true, languages: Vec::new(), camera: true, reminds: true, back: BACK.into(), seed });
        core.restore(records.values().filter(|r| !r.key.starts_with("image/") && !r.key.starts_with("sound/")).cloned().collect());
        let mut p = Phone { name, core, now, state: Map::new(), kept: records, secrets: Vec::new(), online: true, sent: Vec::new(), lose_next_answer: false, spoil_next_token: false, page: None, tab: String::new(), message: String::new(), files: Vec::new() };
        p.tick(16.0);
        p
    }
    /// The app is closed and opened again: only what was stored is left.
    pub fn restart(&mut self) {
        let (kept, secrets, online) = (std::mem::take(&mut self.kept), std::mem::take(&mut self.secrets), self.online);
        *self = Phone { secrets, online, ..Phone::new(self.name, kept, self.now) };
    }
    pub fn tick(&mut self, ms: f64) {
        self.now += ms;
        let t = self.core.tick(self.now);
        if let Some(Ok(Value::Object(changes))) = t.state.map(|s| serde_json::from_str(&s)) {
            self.state.extend(changes);
        }
        for e in t.effects {
            match e {
                Effect::Save(r) => drop(self.kept.insert(r.key.clone(), r)),
                Effect::SaveSecret { key, text } => {
                    self.secrets.push(key.clone());
                    self.kept.insert(key.clone(), Record { key, text, blob: Vec::new() });
                }
                Effect::Delete { key } | Effect::DeleteSecret { key } => drop(self.kept.remove(&key)),
                Effect::Fetch(r) => self.fetch(r),
                Effect::SignIn { page, .. } => self.page = Some(page),
                Effect::Load { key } => self.core.loaded(&key, self.kept.get(&key).map(|r| r.blob.clone())),
                Effect::ShowTab(tab) => {
                    // an app says which tab it shows, as when a person taps it
                    self.tab = tab.word().into();
                    self.core.act(&json!({ "do": "app.tab", "tab": self.tab }).to_string());
                }
                Effect::Reach(Contact::Web { to }) => self.message = to,
                Effect::Reach(Contact::Text { text, .. } | Contact::Email { text, .. }) => self.message = text,
                Effect::Share { files, .. } => self.files.extend(files.into_iter().map(|f| (f.name, f.data))),
                _ => {}
            }
        }
    }
    pub fn fetch(&mut self, mut r: Request) {
        let path = r.url.splitn(4, '/').nth(3).unwrap_or("").split('?').next().unwrap_or("");
        let is_file = path.split('/').any(|p| p == "files"); // they go beside the log, in their own time
        if !is_file {
            self.sent.push(format!("{} {}", r.method, path.split('/').map(|p| if p.len() < 30 { p } else { "*" }).collect::<Vec<_>>().join("/")));
        }
        if !is_file && std::mem::take(&mut self.spoil_next_token) {
            r.headers.iter_mut().filter(|h| h.0 == "Authorization").for_each(|h| h.1.push('x'));
        }
        let answer = if self.online { ask(&r) } else { None };
        if r.method == "PUT" && r.url.ends_with("/changes") && std::mem::take(&mut self.lose_next_answer) {
            return;
        }
        let (status, body) = answer.map_or((None, Vec::new()), |(s, b)| (Some(s), b));
        self.core.answered(r.id, status, &body);
    }
    pub fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.tick(1000.0 / 60.0);
        }
    }
    pub fn act(&mut self, name: &str, args: Value) {
        let mut action = args;
        action["do"] = name.into();
        self.core.act(&action.to_string());
        self.tick(16.0);
    }
    pub fn set(&mut self, name: &str, value: impl Into<Value>) {
        self.act(name, json!({ "value": value.into() }));
    }
    pub fn go(&mut self, name: &str) {
        self.act(name, json!({}));
    }
    pub fn text(&self, key: &str) -> &str {
        self.state[key].as_str().unwrap_or("?")
    }
    pub fn line(&self) -> &str {
        self.text("settings.accountText")
    }
    pub fn strike(&mut self, key: u8) {
        self.set("test.setKey", key.to_string());
        self.go("test.strike");
        self.wait(4.0);
    }
    /// Asks for a round and lets time pass until it is over. The server's own work, telling SpiceDB, takes real time.
    pub fn sync(&mut self) {
        self.go("settings.sync");
        for _ in 0..600 {
            self.tick(100.0);
            if self.state["settings.canSync"] == true {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("{} never gets in step: {}", self.name, self.line());
    }
    /// Syncs until something shows, because a change is readable a moment after it was sent.
    pub fn sync_until(&mut self, what: &str, right: impl Fn(&Phone) -> bool) {
        for _ in 0..40 {
            self.sync();
            if right(self) {
                return check(what, true);
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        println!("{}: {}\n{:#}", self.name, self.line(), Value::from(self.pianos()));
        check(what, false);
    }
    pub fn sign_in(&mut self, server: &str, person: &str) {
        self.set("settings.setServer", server);
        self.go("settings.signIn");
        self.fill_in(person);
    }
    /// What the app does with a sign-in page, with a script in place of the person.
    pub fn fill_in(&mut self, person: &str) {
        self.tick(16.0);
        let page = self.page.take().expect("a page to sign in on");
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../backend/trial/browser.py");
        let back = Command::new("python3").args([script, &page, BACK, person]).output().expect("python3").stdout;
        // on a phone that is short of memory, or in a browser, the app starts afresh meanwhile
        self.restart();
        self.core.came_back(String::from_utf8_lossy(&back).trim());
        self.tick(16.0);
    }

    // ---- what is stored ----

    /// The shared records as they are stored, without the marks of deleted ones.
    pub fn records(&self) -> BTreeMap<String, String> {
        let shared = |k: &str| ["piano/", "visit/", "strike/", "lock/", "times/"].iter().any(|s| k.starts_with(s));
        self.kept.iter().filter(|(k, r)| shared(k) && !r.text.contains("\"deleted\":true")).map(|(k, r)| (k.clone(), r.text.clone())).collect()
    }
    /// The pianos, each as the app's list words it, the open one too, which the list leaves out.
    pub fn pianos(&self) -> Vec<Value> {
        let kept: Vec<(String, Value)> = self.records().into_iter().map(|(k, text)| (k, serde_json::from_str(&text).expect("JSON"))).collect();
        let of = |kind: &'static str| kept.iter().filter(move |r| r.0.starts_with(kind)).map(|r| &r.1);
        let mut all = self.state["piano.list"].as_array().cloned().unwrap_or_default();
        for piano in of("piano/").filter(|p| !all.iter().any(|a| a["id"] == p["id"])).cloned().collect::<Vec<_>>() {
            let visits: Vec<&Value> = of("visit/").filter(|v| v["piano"] == piano["id"]).map(|v| &v["id"]).collect();
            let strikes = of("strike/").filter(|s| visits.contains(&&s["visit"])).count();
            let locked = if of("lock/").any(|l| l["piano"] == piano["id"]) { ", curve locked" } else { "" };
            let s = |n| if n == 1 { "" } else { "s" };
            all.push(json!({ "id": piano["id"], "title": piano["name"], "detail": format!("{} visit{}, {strikes} strike{}{locked}", visits.len(), s(visits.len()), s(strikes)) }));
        }
        all
    }
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.pianos().iter().map(|p| p["title"].as_str().unwrap_or("?").to_owned()).collect();
        names.sort();
        names
    }
    /// Records that wait to be sent. Files wait too as long as a server doesn't keep any.
    pub fn unsent(&self) -> usize {
        self.kept.keys().filter(|k| k.starts_with("unsent/") && !k.starts_with("unsent/sound/") && !k.starts_with("unsent/image/")).count()
    }
    pub fn count(&self, kind: &str) -> usize {
        self.records().keys().filter(|k| k.starts_with(kind)).count()
    }
}
pub fn check(what: &str, right: bool) {
    println!("{} {what}", if right { "ok   " } else { "WRONG" });
    if !right {
        std::process::exit(1);
    }
}
