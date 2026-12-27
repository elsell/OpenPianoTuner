//! Adds a list of earlier work, twice, on two devices, and takes it out again. All names are made up.
//! `cargo run --release -p openpianotuner-app --example past`, or with the path of a CSV file to see what the app makes of that one.

use openpianotuner_app::{Core, Device, Effect, Record};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// December 27, 2026, 9 AM in New York.
const NOW: f64 = 1_798_380_000_000.0;
const LIST: &str = "Please add these to my work Date\tCustomer\tCharge\tNotes
2/23/2025\tAda Bell\t$75.00\tTuning
4/3/2025\tada  bell\t$95.00\tTuning
2/7/2026\tCora Dunn\t$150.00\tTuning; A=435. Payment via Venmo, sent on to the bank.
4/4/2026\tCora Dunn\t$0.00\tFollow-up. Ended up tuning all of it again.
11/22/2026\tEli Ford\t$160.00\tTuning; payment with cash; passed on by check 12 from cash management
11/22/2026\tEli Ford\t$60.00\tSecond piano: new strings, check the pedals next time
12/20/2026\tGrace Hill\t$1,200.00\tMoved the grand, paid by check";

struct OneDevice {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    kept: BTreeMap<String, Record>,
}
impl OneDevice {
    fn new(kept: BTreeMap<String, Record>, now: f64, seed: u8, languages: &[&str]) -> OneDevice {
        let mut core = Core::new(Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: languages.iter().map(|l| (*l).to_owned()).collect(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [seed; 32] });
        core.restore(kept.values().cloned().collect());
        let mut d = OneDevice { core, now, state: Map::new(), kept };
        d.wait(20.0);
        d
    }
    fn wait(&mut self, ms: f64) {
        self.now += ms;
        let t = self.core.tick(self.now);
        if let Some(Ok(Value::Object(changes))) = t.state.map(|s| serde_json::from_str(&s)) {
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
    fn act(&mut self, name: &str, args: Value) {
        let mut action = args;
        action["do"] = name.into();
        self.core.act(&action.to_string());
        self.wait(1000.0);
    }
    fn paste(&mut self, list: &str) {
        self.act("app.open", json!({ "screen": "pastWork" }));
        // some browsers hand over what is pasted line by line
        let ends: Vec<usize> = list.char_indices().filter(|(_, c)| *c == '\n').map(|(at, _)| at).take(9).chain([list.len()]).collect();
        for end in ends {
            self.core.act(&json!({ "do": "past.setText", "value": &list[..end] }).to_string());
            self.wait(16.0);
        }
        self.wait(1000.0);
        self.wait(16.0);
    }
    fn show(&self, keys: &[&str]) {
        for k in keys {
            match &self.state[*k] {
                Value::Array(rows) => {
                    println!("{k}:");
                    for r in rows {
                        let t = |f: &str| r[f].as_str().unwrap_or("").to_owned();
                        println!("    {} | {} | {} | {}", t("title"), t("detail"), t("trailing"), t("badge"));
                    }
                }
                v => println!("{k}: {v}"),
            }
        }
    }
    fn is(&self, key: &str, wanted: impl Into<Value>) {
        assert_eq!(self.state[key], wanted.into(), "{key}");
    }
    fn id(&self, list: &str, title: &str) -> Value {
        let row = self.state[list].as_array().unwrap().iter().find(|r| r["title"] == title).unwrap_or_else(|| panic!("no {title} in {list}"));
        json!({ "id": row["id"] })
    }
    /// The records of these kinds that aren't deleted.
    fn alive(&self, kinds: &[&str]) -> BTreeSet<&str> {
        self.kept.iter().filter(|(k, r)| kinds.contains(&k.split('/').next().unwrap()) && !r.text.contains("\"deleted\":true")).map(|(k, _)| k.as_str()).collect()
    }
}
const ALL: [&str; 7] = ["client", "piano", "card", "visit", "service", "invoice", "payment"];

fn main() {
    if let Some(path) = std::env::args().nth(1) {
        return look_at(&std::fs::read(path).expect("a file"));
    }
    println!("One paste, and what it says before anything is saved");
    let mut d = OneDevice::new(BTreeMap::new(), NOW, 7, &["en-US"]);
    let before: Vec<String> = d.alive(&ALL).iter().map(|k| (*k).to_owned()).collect();
    d.paste(LIST);
    d.show(&["past.asks", "past.summary", "past.more", "past.rows", "past.add"]);
    d.is("past.summary", "7 visits for 4 clients, $1,740.00 in all");
    d.act("past.setText", json!({ "value": LIST }));
    d.is("past.asks", false);
    assert_eq!(d.alive(&ALL).len(), before.len(), "looking saves nothing");
    d.act("past.add", json!({}));
    d.show(&["past.done", "past.before", "clients.list", "due.list", "earnings.list", "activity.list"]);
    d.is("past.done", "7 visits are in the app now.");
    assert_eq!(d.alive(&["client"]).len(), 4);
    assert_eq!((d.alive(&["visit"]).len(), d.alive(&["invoice"]).len(), d.alive(&["payment"]).len()), (8, 6, 6), "with the visit of the piano to practise on");
    d.act("report.setPeriod", json!({ "value": "all" }));
    d.show(&["report.taken", "report.ways", "report.items"]);
    d.is("report.taken", "$1,740.00");
    d.act("report.setPeriod", json!({ "value": "lastYear" }));
    d.is("report.taken", "$170.00");
    let cora = d.id("clients.list", "Cora Dunn");
    d.act("clients.open", cora);
    d.show(&["clients.visits", "clients.invoices", "clients.pianos"]);
    let visit = json!({ "id": d.state["clients.visits"][1]["id"] });
    d.act("service.open", visit);
    d.is("service.note", "Tuning; A=435. Payment via Venmo, sent on to the bank.");
    d.is("service.tuned", true);
    let tuned: Vec<_> = d.state["clients.visits"].as_array().unwrap().iter().map(|r| r["badge"].clone()).collect();
    assert_eq!(tuned, ["Tuned", "Tuned"]);
    let first = d.kept.clone();

    println!("\nThe same again, after a restart: nothing is added twice");
    let mut d = OneDevice::new(first.clone(), d.now, 7, &["en-US"]);
    d.paste(LIST);
    d.is("past.summary", "All of these visits are in the app already.");
    d.is("past.canAdd", false);
    d.act("past.add", json!({}));
    assert_eq!(d.alive(&ALL), first.iter().filter(|(k, _)| ALL.contains(&k.split('/').next().unwrap())).map(|(k, _)| k.as_str()).collect());
    d.paste(&format!("{LIST}\n12/21/2026\tADA BELL\t100\t\n12/28/2026\tAda Bell\t100\tnot yet\n\tAda Bell\t100\t\n12/1/2026\tAda Bell\tfree\t\n12/1/2026\t\t5\t"));
    d.show(&["past.summary", "past.more", "past.trouble"]);
    d.is("past.summary", "1 visit for 1 client, $100.00 in all");
    d.is("past.more", "1 of these clients is in the app already, and the visits go there. 7 visits are in the app already and aren't added again.");
    assert_eq!(d.state["past.trouble"].as_array().unwrap().len(), 4);

    println!("\nTaken out, but for what was worked on since");
    let mut d = OneDevice::new(first.clone(), d.now, 7, &["en-US"]);
    let grace = d.id("clients.list", "Grace Hill");
    d.act("clients.open", grace);
    d.act("clients.edit", json!({}));
    d.act("clients.setPhone", json!({ "value": "555 0134" }));
    let ada = d.id("clients.list", "Ada Bell");
    d.act("clients.open", ada);
    let visit = json!({ "id": d.state["clients.visits"][0]["id"] });
    d.act("service.open", visit);
    d.act("service.setNote", json!({ "value": "Tuning, and a new string" }));
    d.act("app.open", json!({ "screen": "pastWork" }));
    let one = json!({ "id": d.state["past.before"][0]["id"] });
    d.act("past.undo", one);
    d.is("past.hasBefore", true);
    d.act("app.answer", json!({ "yes": true }));
    d.show(&["past.done", "clients.list", "earnings.list"]);
    d.is("past.done", "It is out again, but for 1 visit that you have worked on since.");
    assert_eq!((d.alive(&["client"]).len(), d.alive(&["service"]).len(), d.alive(&["invoice"]).len(), d.alive(&["payment"]).len()), (2, 1, 1, 1));
    d.is("past.hasBefore", false);

    println!("\nWhat was paid for one of them was a mistake");
    let mut d = OneDevice::new(first.clone(), d.now, 7, &["en-US"]);
    d.act("app.open", json!({ "screen": "report" }));
    d.act("report.setPeriod", json!({ "value": "all" }));
    let paid = json!({ "id": d.state["report.payments"][0]["id"] });
    d.show(&["report.payments"]);
    d.act("invoice.openPayment", paid);
    d.act("payment.remove", json!({}));
    d.act("app.answer", json!({ "yes": true }));
    assert_eq!(d.alive(&["payment"]).len(), 5);
    d.is("invoice.standing", "Not sent");
    d.is("invoice.canDelete", true);
    d.show(&["invoice.title", "invoice.big", "today.unpaid"]);
    d.paste(LIST);
    d.is("past.canAdd", false);

    println!("\nAll of it out, and in again");
    let mut d = OneDevice::new(first.clone(), d.now, 7, &["en-US"]);
    d.act("app.open", json!({ "screen": "pastWork" }));
    let one = json!({ "id": d.state["past.before"][0]["id"] });
    d.act("past.undo", one);
    d.act("app.answer", json!({ "yes": true }));
    d.is("past.done", "It is all out again.");
    assert_eq!(d.alive(&ALL), before.iter().map(String::as_str).collect(), "as it was before");
    d.paste(LIST);
    d.is("past.summary", "7 visits for 4 clients, $1,740.00 in all");
    d.act("past.add", json!({}));
    let again = d.kept.clone();
    let d = OneDevice::new(again, d.now, 7, &["en-US"]);
    assert_eq!((d.alive(&["client"]).len(), d.alive(&["visit"]).len(), d.alive(&["payment"]).len()), (4, 8, 6));

    println!("\nOn a second device, from a file, in Spanish: the same records");
    let mut other = OneDevice::new(BTreeMap::new(), NOW + 9e6, 9, &["es-ES"]);
    other.act("app.open", json!({ "screen": "pastWork" }));
    other.act("past.pickFile", json!({}));
    let csv = LIST.replace("Please add these to my work ", "").lines().map(|l| l.split('\t').map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(";")).collect::<Vec<_>>().join("\r\n");
    other.core.opened(csv.as_bytes());
    other.wait(20.0);
    other.show(&["past.summary", "past.rows"]);
    other.act("past.add", json!({}));
    let made = |d: &OneDevice| d.alive(&["client", "visit", "invoice", "payment"]).iter().filter(|k| k.contains("/past")).map(|k| (*k).to_owned()).collect::<Vec<_>>();
    let one = OneDevice::new(first, NOW + 1e7, 7, &["en-US"]);
    assert_eq!(made(&one), made(&other));

    println!("\nFiles that aren't a list");
    for data in [b"PK\x03\x04sheet".as_slice(), b"Hello there"] {
        other.act("app.open", json!({ "screen": "pastWork" }));
        other.act("past.pickFile", json!({}));
        other.core.opened(data);
        other.wait(20.0);
        other.is("past.hasProblem", true);
        other.show(&["past.problem"]);
    }

    println!("\nTwo years of a busy tuner");
    let many = std::iter::once("Date,Client,Charge,Notes".to_owned()).chain((0..1200).map(|i| format!("{}-{:02}-{:02},Client {},150,Tuning", 2024 + i / 600, i / 50 % 12 + 1, i % 25 + 1, i % 400)));
    let many = many.collect::<Vec<_>>().join("\n");
    let mut d = OneDevice::new(BTreeMap::new(), NOW, 7, &["en-US"]);
    let began = std::time::Instant::now();
    d.paste(&many);
    let seen = began.elapsed();
    d.act("past.add", json!({}));
    println!("    shown after {seen:?}, added after {:?}: {}", began.elapsed(), d.state["past.done"]);
    assert_eq!((d.alive(&["client"]).len(), d.alive(&["payment"]).len()), (400, 1200));
    println!("\nAll as it should be.");
}

/// What the app makes of this list.
fn look_at(data: &[u8]) {
    let mut d = OneDevice::new(BTreeMap::new(), NOW, 7, &["en-US"]);
    d.act("app.open", json!({ "screen": "pastWork" }));
    d.act("past.pickFile", json!({}));
    d.core.opened(data);
    d.wait(20.0);
    d.show(&["past.problem", "past.summary", "past.more", "past.rows", "past.trouble"]);
    d.act("past.add", json!({}));
    d.show(&["past.done", "clients.list", "due.list", "due.soon", "activity.list", "earnings.month", "earnings.year", "earnings.owed"]);
    for period in ["all", "year", "lastYear"] {
        d.act("report.setPeriod", json!({ "value": period }));
        d.show(&["report.period", "report.taken", "report.ways", "report.items"]);
    }
    let clients: Vec<Value> = d.state["clients.list"].as_array().cloned().unwrap_or_default();
    for c in clients {
        d.act("clients.open", json!({ "id": c["id"] }));
        d.show(&["clients.title", "clients.pianos", "clients.visits", "clients.invoices"]);
        for v in d.state["clients.visits"].as_array().cloned().unwrap_or_default() {
            d.act("service.open", json!({ "id": v["id"] }));
            d.show(&["service.title", "service.note", "service.tuned", "service.invoice"]);
        }
    }
    println!("records: {:?}", ALL.map(|k| (k, d.alive(&[k]).len())));
}
