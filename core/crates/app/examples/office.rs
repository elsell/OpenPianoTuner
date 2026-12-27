//! Runs a tuner's business without an app and prints what the screens would say: clients, visits, invoices, who is due.
//! `cargo run -p opentuner-app --example office`

use opentuner_app::{Core, Device, Effect, Mic, Record};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const DAY: f64 = 86_400_000.0;

struct Session {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    kept: BTreeMap<String, Record>,
}
impl Session {
    fn new(kept: BTreeMap<String, Record>, now: f64) -> Session {
        let mut core = Core::new(Device { app: "OpenTuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
        core.restore(kept.values().filter(|r| !r.key.starts_with("image/")).cloned().collect());
        core.act(r#"{"do":"role.choose","value":"tuner"}"#); // a new app asks first
        let mut s = Session { core, now, state: Map::new(), kept };
        s.wait(20.0);
        s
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
                Effect::Share(files) => {
                    for f in files {
                        println!("    → {} ({} bytes)", f.name, f.data.len());
                        let _ = std::fs::write(std::env::temp_dir().join(&f.name), &f.data);
                    }
                }
                Effect::Remind(all) => println!("    → {} reminders, first {:?}", all.len(), all.first().map(|r| (((r.at - self.now) / 3_600_000.0).round(), &r.title, &r.text))),
                Effect::ShowTab(_) | Effect::StartMic | Effect::StopMic | Effect::Open(_) | Effect::Close | Effect::Back | Effect::Reach(_) | Effect::TakePhoto { .. } => println!("    → {e:?}"),
                _ => {}
            }
        }
    }
    fn act(&mut self, name: &str, args: Value) {
        println!("  {name} {args}");
        let mut action = args;
        action["do"] = name.into();
        self.core.act(&action.to_string());
        self.wait(20.0);
    }
    /// The camera or the person's own photos answer with this one.
    fn photo(&mut self) {
        self.core.photo(vec![0xff, 0xd8, 0xff, 0xd9]);
        self.wait(20.0);
    }
    fn set(&mut self, name: &str, value: impl Into<Value>) {
        self.act(name, json!({ "value": value.into() }));
    }
    fn show(&self, keys: &[&str]) {
        for k in keys {
            match &self.state[*k] {
                Value::Array(rows) => {
                    println!("{k}:");
                    for r in rows {
                        let t = |f: &str| r[f].as_str().unwrap_or("").to_owned();
                        println!("    {} | {} | {} | {} | {}", t("title"), t("detail"), t("trailing"), t("tone"), t("badge"));
                    }
                }
                v => println!("{k}: {v}"),
            }
        }
    }
    fn first(&self, list: &str) -> Value {
        json!({ "id": self.state[list][0]["id"] })
    }
}

fn main() {
    let mut s = Session::new(BTreeMap::new(), 1_798_290_000_000.0);
    s.act("app.open", json!({ "screen": "piano" }));
    s.act("clients.new", json!({}));
    s.set("clients.setName", "Ruth Hale");
    s.set("clients.setPhone", "555 0134");
    s.set("clients.setAddress", "4 Mill Street\nSpringfield");
    s.act("clients.add", json!({}));
    s.act("clients.addPiano", json!({}));
    s.act("piano.add", json!({}));
    s.act("card.start", json!({}));
    s.show(&["piano.name", "clients.title", "clients.ways", "clients.pianos", "clients.visits", "clients.list"]);
    s.act("app.open", json!({ "screen": "card" }));
    s.set("card.setTunedBefore", "2025-10-31");
    s.set("card.setMaker", "Yamaha U1");
    s.show(&["card.title", "card.subtitle", "card.due", "due.list", "due.soon", "due.summary", "clients.list"]);
    let due = s.first("due.list");
    s.act("due.open", due);
    s.show(&["due.title", "due.subtitle", "due.text", "due.letter", "due.ways"]);
    s.act("due.send", json!({ "id": "text" }));
    s.set("due.later", "2");
    s.show(&["due.text", "due.list", "due.soon", "due.later"]);
    println!("\nA tuning");
    s.act("app.open", json!({ "screen": "sweep" }));
    s.act("app.tab", json!({ "tab": "tune" }));
    s.act("tune.skipSweep", json!({}));
    for key in 30..58 {
        s.set("test.setKey", key.to_string());
        s.act("test.strike", json!({}));
        for _ in 0..220 {
            s.wait(1000.0 / 60.0);
        }
    }
    s.act("app.open", json!({ "screen": "piano" }));
    s.set("service.setNote", "New hammer shank at F5.\nEased two keys.");
    s.show(&["service.title", "service.subtitle", "service.summary", "service.struck", "service.tuned", "card.due", "due.list", "due.soon", "clients.visits", "activity.list"]);
    println!("\nLooking something up in the middle of it");
    s.core.mic(Mic::On);
    s.act("app.leave", json!({}));
    s.core.mic(Mic::Off);
    s.show(&["service.title", "service.tuneTitle", "service.client", "today.visit", "today.struck", "today.pianos", "today.due", "today.lately"]);
    s.act("service.tune", json!({}));
    s.act("app.leave", json!({}));
    s.act("app.tab", json!({ "tab": "tune" }));
    s.wait(3_600_000.0);
    println!("closed in the tuning, opened an hour later:");
    let kept = std::mem::take(&mut s.kept);
    s = Session::new(kept, s.now);
    println!("closed at the visit, opened again:");
    s.act("app.leave", json!({}));
    let kept = std::mem::take(&mut s.kept);
    s = Session::new(kept, s.now);
    println!("\nInspection and photos");
    s.act("app.open", json!({ "screen": "visit" }));
    s.show(&["inspection.summary", "inspection.finish", "inspection.measured"]);
    s.act("inspection.open", json!({ "id": "hammers" }));
    s.set("part.setHow", "needs");
    s.set("part.setNote", "Worn in the middle.");
    s.act("photo.take", json!({ "whole": false }));
    s.photo();
    s.act("photo.choose", json!({ "whole": true }));
    s.photo();
    s.act("inspection.restFine", json!({}));
    s.show(&["part.title", "part.subtitle", "part.photos", "service.photos", "inspection.summary", "inspection.parts"]);
    let photo = s.first("service.photos");
    s.act("photo.open", photo);
    s.set("photo.setPart", "strings");
    s.set("photo.setNote", "Rust on the bass strings");
    s.show(&["photo.title", "photo.subtitle", "photo.one", "card.photos"]);
    s.act("photo.delete", json!({}));
    s.show(&["service.photos", "activity.list"]);
    println!("  images kept: {:?}", s.kept.keys().filter(|k| k.starts_with("image/")).count());
    s.act("due.setRemind", json!({ "value": true }));
    s.core.may_remind(true);
    s.wait(20.0);
    s.show(&["due.remind", "due.refused"]);
    println!("\nInvoice, payment and earnings");
    s.act("app.open", json!({ "screen": "shop" }));
    s.set("shop.setName", "Björn Dvořák Piano Service");
    s.set("shop.setAddress", "12 Hammer Lane\nSpringfield, IL 62701");
    s.set("shop.setPhone", "555 0100");
    s.set("shop.setHowToPay", "By check to Björn Dvořák, or cash at the visit.");
    s.set("shop.setTaxRate", 8.875);
    s.set("shop.setTax", "Sales tax");
    s.act("shop.addPrice", json!({}));
    s.set("price.setName", "Piano tuning");
    s.set("price.setAmount", 165);
    s.set("price.setTaxed", false);
    s.act("app.open", json!({ "screen": "visit" }));
    s.act("invoice.ofVisit", json!({}));
    s.act("invoice.add", json!({ "value": "own" }));
    s.set("line.setText", "Hammer shank at F♯5, with a long description of the work that goes on to a second line on the page because it is so very long");
    s.set("line.setAmount", 1042.5);
    s.act("line.keep", json!({}));
    s.show(&["invoice.title", "invoice.subtitle", "invoice.lines", "invoice.addOptions", "invoice.beforeTax", "invoice.taxName", "invoice.tax", "invoice.total", "invoice.standing", "line.canKeep", "shop.prices"]);
    s.set("invoice.setNote", "Thank you. See you next year.");
    s.act("invoice.share", json!({}));
    s.show(&["invoice.standing", "earnings.owed", "earnings.summary", "earnings.list"]);
    s.set("invoice.pay", "check");
    let payment = s.first("invoice.payments");
    s.act("invoice.openPayment", payment);
    s.set("payment.setAmount", 500);
    s.act("invoice.share", json!({}));
    s.show(&["invoice.standing", "invoice.left", "invoice.payments", "earnings.month", "earnings.year", "earnings.yearDetail", "earnings.owed", "clients.invoices", "service.invoice"]);
    s.set("invoice.pay", "cash");
    s.show(&["invoice.standing", "invoice.canPay", "earnings.list", "earnings.owed"]);
    s.act("earnings.export", json!({}));
    println!("\nBack after 11 months, from the list");
    s.wait(330.0 * DAY);
    let other = s.first("piano.list");
    s.act("piano.open", other);
    s.show(&["piano.name", "piano.visitInfo", "piano.canGoOn", "piano.list"]);
    let back = s.first("piano.list");
    s.act("piano.open", back);
    s.show(&["piano.name", "piano.visitInfo", "piano.canGoOn", "inspection.summary", "inspection.finish", "inspection.parts"]);
    s.act("piano.goOn", json!({}));
    s.show(&["piano.visitInfo", "piano.canGoOn", "due.soon"]);
    let mut s = Session::new(std::mem::take(&mut s.kept), s.now + DAY);
    println!("\nAfter a restart");
    s.show(&["piano.name", "clients.list", "due.soon", "activity.list"]);
    let client = s.first("clients.list");
    s.act("clients.open", client);
    s.act("clients.edit", json!({}));
    s.act("clients.delete", json!({}));
    s.show(&["clients.none", "card.subtitle", "due.none", "activity.list"]);
}
