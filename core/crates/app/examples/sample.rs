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
        let mut core = Core::new(Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
        core.restore(records.clone());
        let kept = records.into_iter().map(|r| (r.key.clone(), r)).collect();
        let mut s = Session { core, now, state: Map::new(), kept };
        s.tick();
        s.act("app.tab", json!({ "tab": "tune" }));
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

/// Clients that nobody has: name, phone, email, address, note, and their pianos with the day each was last tuned.
type Client = (&'static str, &'static str, &'static str, &'static str, &'static str, &'static [(&'static str, &'static str)]);
const CLIENTS: [Client; 8] = [
    ("Ruth Hale", "555 0134", "ruth@example.com", "4 Mill Street\nSpringfield", "Side door. The dog is friendly.", &[("Practice piano", "2025-12-12")]),
    ("Town hall", "555 0177", "office@example.org", "1 Main Square\nSpringfield", "Ask for the key at the front desk.", &[("Town hall, concert grand", "2025-12-01"), ("Theatre, rehearsal room", "2026-06-20")]),
    ("Lakeside music school", "555 0142", "", "22 Lake Road", "", &[("Music school, room 1", "2026-01-20"), ("Music school, room 2", "2026-01-20"), ("Music school, room 3, with a name too long for a line", "2025-10-05")]),
    ("Samuel Ortiz", "", "samuel@example.com", "", "", &[("Mill Street 4, spinet", "2026-02-11")]),
    ("Harbour club", "555 0119", "", "", "", &[("Harbour club", "2026-09-02")]),
    ("Parish of Saint Anne", "555 0156", "", "9 Church Lane", "", &[("Church hall, upright", "2026-04-18"), ("Chapel, small grand", "2026-04-18")]),
    ("Ingrid Solheim-Vandenberghe, dance studio", "555 0163", "", "", "", &[("Dance studio", "2025-11-30")]),
    ("Noor Haddad", "555 0101", "", "", "", &[]),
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

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let four = |b: &[u8]| {
        let bits = b.iter().chain([&0, &0]).take(3).fold(0usize, |all, b| all << 8 | usize::from(*b));
        (0..4).map(|i| if i > b.len() { '=' } else { char::from(LETTERS[bits >> (18 - 6 * i) & 63]) }).collect::<String>()
    };
    bytes.chunks(3).map(four).collect()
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
    let list = |s: &Session, key: &str| s.state[key].as_array().cloned().unwrap_or_default();
    let ids: BTreeMap<String, Value> = list(&s, "pianos.list").iter().map(|r| (r["title"].as_str().unwrap_or("").to_owned(), r["id"].clone())).collect();
    for (name, phone, email, address, note, pianos) in CLIENTS {
        s.wait(1.0);
        s.go("clients.new");
        for (field, value) in [("Name", name), ("Phone", phone), ("Email", email), ("Address", address), ("Note", note)] {
            s.set(&format!("clients.set{field}"), json!(value));
        }
        s.go("clients.add");
        let title = |r: &Value| r["title"] == name;
        let client = list(&s, "card.clientOptions").into_iter().find(title).map(|r| r["id"].clone()).expect("just added");
        for (piano, tuned) in pianos {
            s.act("card.open", json!({ "id": ids[*piano] }));
            s.set("card.setClient", client.clone());
            s.set("card.setTunedBefore", json!(tuned));
        }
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
    s.act("app.open", json!({ "screen": "card" }));
    s.set("card.setMaker", json!("Yamaha G2"));
    s.set("card.setYear", json!("1974"));
    s.set("card.setPlace", json!("Living room"));
    s.act("app.open", json!({ "screen": "visit" }));
    s.set("service.setNote", json!("New hammer shank at F5. Eased two keys.\nThe damper of C♯4 rings on a little: look again next time."));
    let photo = |s: &mut Session, whole: bool, jpeg: &[u8]| {
        s.act("photo.choose", json!({ "whole": whole }));
        s.core.photo(jpeg.to_vec());
        s.wait(0.1);
    };
    photo(&mut s, true, include_bytes!("../../../../review/photos/piano.jpg"));
    s.go("inspection.restFine");
    for (part, how, note, jpeg) in [
        ("hammers", "needs", "Grooved in the middle. Reshape them next time.", Some(include_bytes!("../../../../review/photos/hammers.jpg").as_slice())),
        ("strings", "needs", "Rust on the bass strings.", Some(include_bytes!("../../../../review/photos/strings.jpg").as_slice())),
        ("room", "needs", "34% this winter. A humidifier would help.", Some(include_bytes!("../../../../review/photos/room.jpg").as_slice())),
        ("dampers", "done", "Eased the one of C♯4.", None),
    ] {
        s.act("inspection.open", json!({ "id": part }));
        s.set("part.setHow", json!(how));
        s.set("part.setNote", json!(note));
        if let Some(jpeg) = jpeg {
            photo(&mut s, false, jpeg);
        }
    }
    s.act("app.open", json!({ "screen": "shop" }));
    for (field, value) in [("Name", "Anna Berg Piano Service"), ("Address", "12 Hammer Lane\nSpringfield, IL 62701"), ("Phone", "555 0100"), ("Email", "anna@example.com"), ("HowToPay", "By check to Anna Berg, or cash at the visit."), ("Tax", "Sales tax"), ("Venmo", "@your-piano-service"), ("Tips", "15 20 25")] {
        s.set(&format!("shop.set{field}"), json!(value));
    }
    s.set("shop.setTaxRate", json!(6.25));
    for (name, amount) in [("Piano tuning", 165), ("Pitch raise", 60), ("Repair, by the hour", 85)] {
        s.go("shop.addPrice");
        s.set("price.setName", json!(name));
        s.set("price.setAmount", json!(amount));
        s.set("price.setTaxed", json!(name.starts_with("Repair")));
    }
    let prices: Vec<Value> = list(&s, "shop.prices").iter().map(|p| p["id"].clone()).collect();
    // a year of invoices: the client, the day, what for, and how it was paid
    let clients: Vec<(String, Value)> = list(&s, "clients.list").iter().map(|c| (c["title"].as_str().unwrap_or("").to_owned(), c["id"].clone())).collect();
    for (client, day, what, paid) in [
        ("Town hall", "2026-01-12", vec![0, 0], "transfer"), ("Harbour club", "2026-02-03", vec![0], "card"), ("Samuel Ortiz", "2026-02-11", vec![0, 1], "check"), ("Parish of Saint Anne", "2026-04-18", vec![0, 0], "check"),
        ("Lakeside music school", "2026-05-06", vec![0, 0, 0], "transfer"), ("Town hall", "2026-06-20", vec![0, 1], "transfer"), ("Harbour club", "2026-09-02", vec![0, 2], "card"), ("Lakeside music school", "2026-10-15", vec![0, 0, 2, 2], "transfer"),
        ("Samuel Ortiz", "2026-11-21", vec![2], "cash"), ("Harbour club", "2026-12-09", vec![0], "venmo"), ("Town hall", "2026-11-05", vec![0], ""), ("Parish of Saint Anne", "2026-12-18", vec![0, 1], ""),
    ] {
        let id = clients.iter().find(|c| c.0 == client).map(|c| c.1.clone());
        s.act("clients.open", json!({ "id": id }));
        s.go("invoice.ofClient");
        s.set("invoice.setOn", json!(day));
        s.set("invoice.setDue", json!(format!("{}-28", &day[..7])));
        for at in what {
            s.act("invoice.add", json!({ "id": prices[at] }));
        }
        s.go("invoice.share");
        if !paid.is_empty() {
            s.go("pay.open");
            s.set("pay.setHow", json!(paid));
            if day.starts_with("2026-05") || paid == "venmo" {
                s.set("pay.setTip", json!("15"));
            }
            s.go("pay.done");
            let payment = list(&s, "invoice.payments")[0]["id"].clone();
            s.act("invoice.openPayment", json!({ "id": payment }));
            s.set("payment.setOn", json!(day));
        }
    }
    // estimates: one that waits, one that was accepted, one that wasn't; and a school that is tuned every month
    for (client, day, what, answer) in [("Harbour club", "2026-10-02", vec![0, 1, 2, 2, 2, 2], "decline"), ("Parish of Saint Anne", "2026-12-14", vec![0, 0, 1], "accept"), ("Samuel Ortiz", "2026-12-20", vec![0, 1, 2, 2, 2], "")] {
        let id = clients.iter().find(|c| c.0 == client).map(|c| c.1.clone());
        s.act("clients.open", json!({ "id": id }));
        s.go("estimate.ofClient");
        s.set("invoice.setOn", json!(day));
        for at in what {
            s.act("invoice.add", json!({ "id": prices[at] }));
        }
        s.set("payPlan.setKind", json!("deposit"));
        s.go("estimate.share");
        if !answer.is_empty() {
            s.go(&format!("estimate.{answer}"));
        }
    }
    s.go("repeat.new");
    let school = clients.iter().find(|c| c.0 == "Lakeside music school").map(|c| c.1.clone());
    s.set("invoice.setClient", school.unwrap_or_default());
    for at in [0, 0, 0] {
        s.act("invoice.add", json!({ "id": prices[at] }));
    }
    s.set("repeat.setNext", json!("2026-12-15"));
    s.act("app.open", json!({ "screen": "visit" }));
    s.go("invoice.ofVisit");
    s.act("invoice.add", json!({ "id": prices[2] }));
    s.act("invoice.openLine", json!({ "id": "1" }));
    s.set("line.setCount", json!(1.5));
    s.set("payPlan.setKind", json!("deposit"));
    s.go("invoice.share");
    s.go("pay.open");
    s.set("pay.setHow", json!("check"));
    s.set("pay.setNote", json!("Check 204"));
    s.go("pay.done");
    s.act("app.tab", json!({ "tab": "tune" }));
    s.wait(5.0);
    let records: Vec<Value> = s
        .kept
        .values()
        .filter_map(|r| match r.key.starts_with("image/") {
            true => Some(json!({ "key": r.key, "jpeg": base64(&r.blob) })),
            // nor what says that there is a sound
            false => (r.blob.is_empty() && !r.key.starts_with("clip/")).then(|| json!({ "key": r.key, "text": r.text })),
        })
        .collect();
    println!("{}", Value::from(records));
}
