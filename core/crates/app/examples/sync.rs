//! Two of Anna's devices and one of Ben's, each with a real core, against the running backend: signing in, the first sync, edits on
//! both while offline, a deletion against an edit, a restart in the middle of sending, and an expired token.
//! `./dev.sh up && ./dev.sh check` in backend/. The clock is made up and runs fast; the network and the server are real.

use openpianotuner_app::{Core, Device, Effect, Mic, Record, Request};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

const BACK: &str = "opentuner://signed-in";
const HOUR: f64 = 3_600_000.0;

/// One plain HTTP question. The address of the page it went to comes back in place of the body when the answer is a redirect.
fn ask(method: &str, url: &str, headers: &[(String, String)], body: &[u8]) -> Option<(u16, Vec<u8>)> {
    let (host, path) = url.strip_prefix("http://")?.split_once('/')?;
    let mut stream = TcpStream::connect(host).ok()?;
    let headers: String = headers.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
    // HTTP/1.0, so that the answer comes in one piece and ends with the connection
    write!(stream, "{method} /{path} HTTP/1.0\r\nHost: {host}\r\nContent-Length: {}\r\n{headers}\r\n", body.len()).ok()?;
    stream.write_all(body).ok()?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).ok()?;
    let end = answer.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&answer[..end]).into_owned();
    let status = head.split(' ').nth(1)?.parse().ok()?;
    let to = head.lines().find_map(|l| l.split_once(": ").filter(|h| h.0.eq_ignore_ascii_case("location")).map(|h| h.1.as_bytes().to_vec()));
    Some((status, to.filter(|_| (300..400).contains(&status)).unwrap_or_else(|| answer[end + 4..].to_vec())))
}

struct Phone {
    name: &'static str,
    core: Core,
    now: f64,
    state: Map<String, Value>,
    /// What the app would have stored, secrets and records alike.
    kept: BTreeMap<String, Record>,
    secrets: Vec<String>,
    online: bool,
    /// Every request that went out, as method and path.
    sent: Vec<String>,
    /// The next change goes out, but its answer never comes.
    lose_next_answer: bool,
    /// The next request carries a token the server refuses.
    spoil_next_token: bool,
    page: Option<String>,
}
impl Phone {
    fn new(name: &'static str, records: BTreeMap<String, Record>, now: f64) -> Phone {
        // a real device takes this from its own source of chance; here it only has to differ at each start
        let mut seed = [0; 32];
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut seed)).expect("random bytes");
        let mut core = Core::new(Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: 0, clock_24_hours: true, languages: Vec::new(), camera: true, reminds: true, back: BACK.into(), seed });
        core.restore(records.values().cloned().collect());
        let mut p = Phone { name, core, now, state: Map::new(), kept: records, secrets: Vec::new(), online: true, sent: Vec::new(), lose_next_answer: false, spoil_next_token: false, page: None };
        p.tick(16.0);
        p.act("app.tab", json!({ "tab": "tune" }));
        p
    }
    /// The app is closed and opened again: only what was stored is left.
    fn restart(&mut self) {
        let (kept, secrets, online) = (std::mem::take(&mut self.kept), std::mem::take(&mut self.secrets), self.online);
        *self = Phone { secrets, online, ..Phone::new(self.name, kept, self.now) };
    }
    fn tick(&mut self, ms: f64) {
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
                _ => {}
            }
        }
    }
    fn fetch(&mut self, mut r: Request) {
        let path = r.url.splitn(4, '/').nth(3).unwrap_or("").split('?').next().unwrap_or("");
        self.sent.push(format!("{} {}", r.method, path.split('/').map(|p| if p.len() < 30 { p } else { "*" }).collect::<Vec<_>>().join("/")));
        if std::mem::take(&mut self.spoil_next_token) {
            r.headers.iter_mut().filter(|h| h.0 == "Authorization").for_each(|h| h.1.push('x'));
        }
        let answer = if self.online { ask(&r.method, &r.url, &r.headers, &r.body) } else { None };
        if r.method == "PUT" && r.url.ends_with("/changes") && std::mem::take(&mut self.lose_next_answer) {
            return;
        }
        let (status, body) = answer.map_or((None, Vec::new()), |(s, b)| (Some(s), b));
        self.core.answered(r.id, status, &body);
    }
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.tick(1000.0 / 60.0);
        }
    }
    fn act(&mut self, name: &str, args: Value) {
        let mut action = args;
        action["do"] = name.into();
        self.core.act(&action.to_string());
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
    fn line(&self) -> &str {
        self.text("settings.accountText")
    }
    fn strike(&mut self, key: u8) {
        self.set("test.setKey", key.to_string());
        self.go("test.strike");
        self.wait(4.0);
    }
    /// Asks for a round and lets time pass until it is over. The server's own work, telling SpiceDB, takes real time.
    fn sync(&mut self) {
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
    fn sync_until(&mut self, what: &str, right: impl Fn(&Phone) -> bool) {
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
    /// What the app does with a sign-in page, with this program filling in the form in place of the person.
    fn sign_in(&mut self, server: &str, person: &str) {
        self.set("settings.setServer", server);
        self.go("settings.signIn");
        let mut at = self.page.take().expect("a page to sign in on");
        // the sign-in page is at an address of its own, so where a page leads is told from where that page is
        let next = |at: &str, to: &[u8]| {
            let to = String::from_utf8_lossy(to).replace("&amp;", "&");
            let site = at.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
            if to.starts_with('/') { format!("{site}{to}") } else { to }
        };
        let (mut status, mut body) = ask("GET", &at, &[], &[]).expect("Dex answers");
        while (300..400).contains(&status) {
            at = next(&at, &body);
            (status, body) = ask("GET", &at, &[], &[]).expect("Dex answers");
        }
        let html = String::from_utf8_lossy(&body).into_owned();
        let form = html.split("action=\"").nth(1).and_then(|f| f.split('"').next()).expect("a form").to_owned();
        let password = std::env::var(person.to_uppercase()).expect("the password from .dev/secrets.env");
        let kind = [("Content-Type".to_owned(), "application/x-www-form-urlencoded".to_owned())];
        at = next(&at, form.as_bytes());
        (_, body) = ask("POST", &at, &kind, format!("login={person}%40openpianotuner.example&password={password}").as_bytes()).expect("Dex answers");
        while !body.starts_with(BACK.as_bytes()) {
            at = next(&at, &body);
            (status, body) = ask("GET", &at, &[], &[]).expect("Dex answers");
            assert!((300..400).contains(&status), "Dex did not take the sign-in: {status}");
        }
        // on a phone that is short of memory, or in a browser, the app starts afresh meanwhile
        self.restart();
        self.core.came_back(&String::from_utf8_lossy(&body));
        self.tick(16.0);
    }

    // ---- what is stored ----

    /// The shared records as they are stored, without the marks of deleted ones.
    fn records(&self) -> BTreeMap<String, String> {
        let shared = |k: &str| ["piano/", "visit/", "strike/", "lock/", "times/"].iter().any(|s| k.starts_with(s));
        self.kept.iter().filter(|(k, r)| shared(k) && !r.text.contains("\"deleted\":true")).map(|(k, r)| (k.clone(), r.text.clone())).collect()
    }
    fn pianos(&self) -> Vec<Value> {
        self.state["piano.list"].as_array().cloned().unwrap_or_default()
    }
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.pianos().iter().map(|p| p["title"].as_str().unwrap_or("?").to_owned()).collect();
        names.sort();
        names
    }
    fn unsent(&self) -> usize {
        self.kept.keys().filter(|k| k.starts_with("unsent/")).count()
    }
    fn count(&self, kind: &str) -> usize {
        self.records().keys().filter(|k| k.starts_with(kind)).count()
    }
}
fn check(what: &str, right: bool) {
    println!("{} {what}", if right { "ok   " } else { "WRONG" });
    if !right {
        std::process::exit(1);
    }
}
/// Puts devices in step, round after round, until they hold the same.
fn same(what: &str, a: &mut Phone, b: &mut Phone) {
    for _ in 0..40 {
        a.sync();
        b.sync();
        if a.records() == b.records() {
            return check(what, true);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    for (k, v) in a.records() {
        if b.records().get(&k) != Some(&v) {
            println!("{k}\n  {v}\n  {:?}", b.records().get(&k));
        }
    }
    check(what, false);
}

fn main() {
    let server = std::env::var("SERVER").unwrap_or("http://localhost:8000".into());
    let start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_secs_f64() * 1000.0;
    // names of this run, since an earlier one may have left pianos in the account
    let run = format!("{:05}", (start / 1000.0) as u64 % 100_000);
    let (church, hall) = (format!("Church {run}"), format!("Hall {run}"));

    println!("-- without an account --");
    let mut phone = Phone::new("Anna's phone", BTreeMap::new(), start);
    phone.set("piano.setName", church.as_str());
    for key in [40, 44, 49, 52] {
        phone.strike(key);
    }
    phone.go("sweep.lockCurve");
    phone.wait(600.0);
    check("Without an account it all works and nothing goes out", phone.sent.is_empty() && phone.unsent() == 0 && phone.count("strike/") == 4);
    check("Without an address there is nothing to sign in to", phone.state["settings.canSignIn"] == false);
    println!("      {}", phone.line());

    println!("-- signing in and the first sync --");
    phone.sign_in(&server, "anna");
    phone.sync();
    println!("      {}: {}", phone.text("settings.accountTitle"), phone.line());
    check("The phone sent all it had", phone.sent.iter().any(|s| s.starts_with("PUT")) && phone.unsent() == 0 && phone.line().starts_with("In step"));
    let mut tablet = Phone::new("Anna's tablet", BTreeMap::new(), start + 90_000.0);
    tablet.sign_in(&server, "anna");
    tablet.sync_until("The tablet shows the piano, its strikes and its locked curve", |t| {
        t.pianos().iter().any(|p| p["title"] == church.as_str() && p["detail"] == "1 visit, 4 strikes, curve locked")
    });
    check("The untouched piano it started with is gone", !tablet.names().contains(&"Practice piano".to_owned()));
    same("Both store the same, letter by letter", &mut phone, &mut tablet);
    let pass: Value = serde_json::from_str(&phone.kept["sign-in"].text).expect("JSON");
    let pass = pass["pass"].as_str().expect("a pass").to_owned();
    check("The sign-in is only in what is marked secret", phone.secrets.contains(&"sign-in".to_owned()) && !phone.kept.iter().any(|(k, r)| k != "sign-in" && r.text.contains(&pass)));

    println!("-- edits on both while offline --");
    let id = phone.pianos().iter().find(|p| p["title"] == church.as_str()).expect("the piano")["id"].clone();
    tablet.act("piano.open", json!({ "id": id }));
    (phone.online, tablet.online) = (false, false);
    phone.strike(28);
    phone.go("piano.startVisit");
    phone.act("app.answer", json!({ "yes": true }));
    phone.strike(61);
    tablet.set("piano.setName", format!("{church}, the grand"));
    tablet.go("sweep.unlockCurve");
    tablet.strike(64);
    phone.wait(1200.0);
    println!("      phone: {}", phone.line());
    check("The phone says calmly that changes wait", phone.line().ends_with("changes waiting for a connection.") && phone.state["app.hasNotice"] == false);
    check("Trying again gets rarer", phone.sent.iter().rev().take_while(|s| **s == phone.sent[phone.sent.len() - 1]).count() < 20);
    phone.restart();
    check("What waits survives a restart", phone.unsent() > 0);
    (phone.online, tablet.online) = (true, true);
    same("Both get all of it", &mut phone, &mut tablet);
    for p in [&phone, &tablet] {
        let row = p.pianos().iter().find(|p| p["id"] == id).expect("the piano").clone();
        check(&format!("{} has the new name, the new visit, no lock, and seven strikes", p.name), row["title"] == format!("{church}, the grand") && row["detail"] == "2 visits, 7 strikes");
    }

    println!("-- while someone tunes --");
    phone.act("app.tab", json!({ "tab": "tune" }));
    phone.core.mic(Mic::On);
    phone.wait(1.0);
    tablet.go("sweep.lockCurve");
    tablet.set("piano.setNewName", hall.as_str());
    tablet.go("piano.add");
    tablet.sync();
    phone.sync_until("A new piano arrives while the phone listens", |p| p.names().contains(&hall));
    check("The open piano's curve doesn't move under the pin", phone.text("sweep.curveState") == "Not locked");
    println!("      {}", phone.line());
    phone.core.mic(Mic::Off);
    phone.wait(3.0);
    check("Once the microphone is off, the lock is there", phone.text("sweep.curveState").starts_with("Locked"));

    println!("-- a deletion against an edit --");
    // hours later the phone strikes one key eight times. A ninth lets go of the worst of them, while the tablet files all eight
    // under the other piano, a little later still.
    phone.now += 5.0 * HOUR;
    for off in [0.0, 9.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0] {
        phone.set("test.setOff", off);
        phone.strike(57);
    }
    same("Both in step before", &mut phone, &mut tablet);
    (phone.online, tablet.online) = (false, false);
    let before = phone.records();
    phone.set("test.setOff", 0.0);
    phone.strike(57);
    let after = phone.records();
    let gone: Vec<&String> = before.keys().filter(|k| k.starts_with("strike/") && !after.contains_key(*k)).collect();
    tablet.now = phone.now + 60_000.0;
    tablet.act("piano.open", json!({ "id": id }));
    tablet.go("app.showWrongPiano");
    let latest = tablet.state["piano.moveGroups"][0].clone();
    if latest["selected"] == false {
        tablet.act("piano.toggleMoveGroup", json!({ "id": latest["id"] }));
    }
    let to = tablet.pianos().iter().find(|p| p["title"] == hall.as_str()).expect("the other piano")["id"].clone();
    tablet.set("piano.setMoveTo", to);
    tablet.go("piano.move");
    check("The strike deleted on the phone is moved later on the tablet", gone.len() == 1 && tablet.kept[gone[0]].text != before[gone[0]]);
    let gone = gone[0].clone();
    (phone.online, tablet.online) = (true, true);
    same("Both hold the same again", &mut phone, &mut tablet);
    check("What was deleted stays deleted, and the other seven moved", !phone.records().contains_key(&gone) && phone.pianos().iter().any(|p| p["title"] == hall.as_str() && p["detail"] == "2 visits, 7 strikes"));

    println!("-- a restart in the middle of sending --");
    phone.set("piano.setName", format!("{church}, tuned"));
    phone.lose_next_answer = true;
    phone.go("settings.sync");
    for _ in 0..200 {
        phone.tick(100.0);
    }
    check("The change is out and its answer lost", !phone.lose_next_answer && phone.kept.contains_key("sending"));
    phone.restart();
    phone.set("piano.setName", format!("{church}, tuned well"));
    phone.sync();
    tablet.sync_until("The newest name arrives, and nothing is refused", |t| t.names().contains(&format!("{church}, tuned well")));
    check("Nothing waits on the phone", !phone.kept.contains_key("sending") && phone.unsent() == 0 && phone.line().starts_with("In step"));

    println!("-- tokens --");
    phone.sent.clear();
    phone.spoil_next_token = true;
    phone.sync();
    check("A token the server refuses is replaced by itself", phone.sent.starts_with(&["GET api/v1/libraries/*/changes", "POST accounts/token"].map(String::from)) && phone.line().starts_with("In step"));
    phone.sent.clear();
    phone.now += HOUR;
    phone.sync();
    check("So is one that ran out", phone.sent.starts_with(&["POST accounts/token".to_owned()]));

    println!("-- a stranger --");
    let mut ben = Phone::new("Ben's phone", BTreeMap::new(), start);
    ben.sign_in(&server, "ben");
    ben.sync();
    check("Ben sees nothing of Anna's", ben.names() == ["Practice piano"] || !ben.names().iter().any(|n| n.contains(&run)));

    println!("-- signing out --");
    phone.go("settings.signOut");
    phone.act("app.answer", json!({ "yes": true }));
    let names = phone.names();
    phone.sent.clear();
    phone.set("piano.setName", format!("{church}, done"));
    phone.wait(600.0);
    check("Signed out, the pianos stay and nothing goes out", phone.names().len() == names.len() && phone.sent.is_empty() && !phone.kept.contains_key("sign-in"));
    phone.sign_in(&server, "anna");
    phone.sync();
    let changes = phone.sent.iter().filter(|s| *s == "PUT api/v1/libraries/*/changes").count();
    check("Signed in again, only what changed meanwhile is sent", changes == 1);
    phone.sent.clear();
    phone.now += 25.0 * HOUR;
    phone.sync();
    check("A day later it looks at all ids from the start, and reads and sends nothing twice", !phone.sent.iter().any(|s| s.ends_with("/changes/*") || s.starts_with("PUT api/v1/libraries/*/")) && phone.line().starts_with("In step"));
    same("And in the end both hold the same", &mut phone, &mut tablet);
}
