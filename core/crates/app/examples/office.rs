//! Runs a tuner's business without an app and prints what the screens would say: clients, visits, invoices, who is due.
//! `cargo run -p openpianotuner-app --example office`

use openpianotuner_app::{Core, Device, Effect, Mic, Record};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const DAY: f64 = 86_400_000.0;

struct Session {
    core: Core,
    now: f64,
    state: Map<String, Value>,
    kept: BTreeMap<String, Record>,
    asked: Option<openpianotuner_app::Question>,
}
impl Session {
    fn new(kept: BTreeMap<String, Record>, now: f64) -> Session {
        let mut core = Core::new(Device { app: "Open Piano Tuner 0.1.0".into(), minutes_from_utc: -300, clock_24_hours: false, languages: Vec::new(), camera: true, reminds: true, back: "opentuner://signed-in".into(), seed: [7; 32] });
        core.restore(kept.values().filter(|r| !r.key.starts_with("image/")).cloned().collect());
        let mut s = Session { core, now, state: Map::new(), kept, asked: None };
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
                Effect::Share { files, cover } => {
                    println!("    → {cover:?}");
                    for f in files {
                        println!("    → {} ({} bytes)", f.name, f.data.len());
                        let _ = std::fs::write(std::env::temp_dir().join(&f.name), &f.data);
                    }
                }
                Effect::Ask(q) => {
                    println!("    → {} | {} | [{}] [{}]", q.title, q.text, q.no, q.yes);
                    self.asked = Some(q);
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
    /// What the person presses in the dialog.
    fn answer(&mut self, yes: bool) {
        assert!(self.asked.take().is_some(), "nothing was asked");
        self.act("app.answer", json!({ "yes": yes }));
    }
    fn count(&self, kind: &str) -> usize {
        self.kept.iter().filter(|(k, r)| k.starts_with(kind) && !r.text.contains("\"deleted\":true")).count()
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
    fn is(&self, key: &str, wanted: impl Into<Value>) {
        assert_eq!(self.state[key], wanted.into(), "{key}");
    }
    fn first(&self, list: &str) -> Value {
        json!({ "id": self.state[list][0]["id"] })
    }
}

/// From its invoice, from the report and from what was done lately; on a copy, so that the rest goes on as it was.
fn deleting(mut s: Session) {
    let texts = |s: &Session, key: &str, field: &str| s.state[key].as_array().map_or(Vec::new(), |all| all.iter().map(|r| r[field].as_str().unwrap_or("").to_owned()).collect::<Vec<_>>());
    s.show(&["report.payments", "today.lately", "activity.list", "earnings.month"]);
    let ids = texts(&s, "activity.list", "id");
    assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), ids.len(), "every line has an id of its own");
    let before = s.count("payment/");
    let with_refund = texts(&s, "report.payments", "detail").iter().position(|d| d.starts_with("Venmo")).expect("it was paid with Venmo");
    s.act("invoice.openPayment", json!({ "id": s.state["report.payments"][with_refund]["id"] }));
    s.show(&["payment.title", "payment.subtitle", "payment.amount", "payment.removeTitle", "payment.removeWhy"]);
    s.act("payment.remove", json!({}));
    s.answer(false);
    assert_eq!(s.count("payment/"), before);
    s.act("payment.remove", json!({}));
    s.act("app.close", json!({}));
    s.answer(true);
    assert_eq!(s.count("payment/"), before, "an answer about something that isn't looked at any more does nothing");
    s.act("invoice.openPayment", json!({ "id": s.state["report.payments"][with_refund]["id"] }));
    s.act("payment.remove", json!({}));
    s.answer(true);
    assert_eq!(s.count("payment/"), before - 2, "with what was given back of it");
    s.act("payment.remove", json!({}));
    s.act("app.answer", json!({ "yes": true }));
    assert_eq!(s.count("payment/"), before - 2, "a second tap takes no other payment");
    s.show(&["invoice.standing", "invoice.canPay", "invoice.payments", "earnings.owed", "earnings.month", "report.taken", "report.sums", "report.payments", "activity.list"]);
    s.is("invoice.canPay", true);
    assert!(!texts(&s, "activity.list", "title").iter().any(|t| t.starts_with("Gave")), "nothing was given back any more");
    println!("  the other one, from what was done lately");
    let paid = texts(&s, "today.lately", "id").into_iter().find(|id| id.starts_with("payment/")).expect("a payment");
    s.act("activity.open", json!({ "id": paid }));
    s.act("payment.remove", json!({}));
    s.answer(true);
    assert_eq!(s.count("payment/"), before - 3);
    s.act("payment.remove", json!({}));
    assert!(s.asked.is_none(), "there is nothing left to delete");
    s.is("report.hasPayments", false);
    s.show(&["invoice.standing", "invoice.sums", "earnings.owed", "earnings.month"]);
    println!("  each of the other lines leads somewhere");
    for id in texts(&s, "activity.list", "id") {
        s.act("activity.open", json!({ "id": id }));
    }
    println!("  a line of the invoice, a price, and starting again");
    let lines = s.state["invoice.lines"].as_array().map_or(0, Vec::len);
    s.act("invoice.openLine", json!({ "id": "0" }));
    s.act("line.remove", json!({}));
    s.answer(true);
    assert_eq!(s.state["invoice.lines"].as_array().map_or(0, Vec::len), lines - 1);
    s.act("invoice.addOwn", json!({}));
    s.act("line.remove", json!({}));
    assert!(s.asked.is_none(), "an empty line just goes");
    let price = s.first("shop.prices");
    let prices = s.count("price/");
    s.act("shop.openPrice", price);
    s.act("price.remove", json!({}));
    s.answer(true);
    assert_eq!(s.count("price/"), prices - 1);
    s.act("sweep.restart", json!({}));
    s.act("piano.startVisit", json!({}));
    s.answer(false);
    s.act("settings.signOut", json!({}));
    s.answer(false);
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
    s.set("card.setSerial", "H 3500000");
    s.show(&["card.years", "card.noYear"]);
    let year = s.first("card.years");
    s.act("card.takeYear", year);
    s.is("card.year", "1982");
    s.set("card.setMaker", "Broadwood");
    s.set("card.setSerial", "5000");
    s.show(&["card.years", "card.year"]);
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
    s.answer(true);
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
    s.set("shop.setVenmo", "https://venmo.com/u/your-piano-service?x=1");
    s.set("shop.setTips", "15 20 25");
    for (name, amount, taxed) in [("Repair, by the hour", 85, true), ("Piano tuning", 165, false)] {
        s.act("shop.addPrice", json!({}));
        s.set("price.setName", name);
        s.set("price.setAmount", amount);
        s.set("price.setTaxed", taxed);
    }
    s.set("price.setUsual", true);
    s.show(&["shop.prices", "shop.paying", "shop.hasVenmo", "shop.venmoWrong"]);
    s.act("app.open", json!({ "screen": "visit" }));
    s.act("invoice.ofVisit", json!({}));
    s.act("app.open", json!({ "screen": "invoiceAdd" }));
    let hour = json!({ "id": s.state["items.list"][0]["id"] });
    s.act("invoice.add", hour.clone());
    s.act("invoice.add", hour);
    s.act("invoice.openLine", json!({ "id": "1" }));
    s.set("line.setCount", 1.5);
    s.act("invoice.addOwn", json!({}));
    s.set("line.setText", "Hammer shank at F♯5, with a long description of the work that goes on to a second line on the page because it is so very long");
    s.set("line.setEach", 42.5);
    s.act("line.keep", json!({}));
    s.show(&["line.canKeep", "shop.prices"]);
    s.act("invoice.addOff", json!({}));
    s.show(&["invoice.title", "invoice.subtitle", "invoice.big", "invoice.standing", "invoice.lines", "invoice.sums", "line.isOff", "line.offRate"]);
    // 165 + 127.50 + 42.50 = 335, less 10%: 301.50. Taxed 170 less 17: 153, and 8.875% of that is 13.58
    s.is("invoice.big", "$315.08");
    s.set("line.setOffKind", "amount");
    s.set("line.setOffAmount", 35);
    s.is("invoice.big", "$313.51");
    s.set("invoice.setNote", "Thank you. See you next year.");
    s.act("invoice.share", json!({}));
    s.show(&["invoice.standing", "invoice.shareTitle", "earnings.owed", "earnings.summary", "earnings.list"]);
    println!("\nA part in cash, the rest on Venmo with a tip");
    s.act("pay.open", json!({}));
    s.set("pay.setAmount", 100);
    s.set("pay.setHow", "cash");
    s.show(&["pay.subtitle", "pay.total", "pay.rest", "pay.tipOptions", "pay.howOptions", "pay.givenOptions", "pay.canDone"]);
    s.set("pay.setGiven", "own");
    s.set("pay.setOwnGiven", 120);
    s.is("pay.change", "Give back $20.00");
    s.act("pay.done", json!({}));
    s.show(&["pay.doneWord", "pay.doneText", "invoice.standing", "invoice.big", "invoice.bigTitle", "invoice.sums"]);
    s.act("pay.undo", json!({}));
    s.is("invoice.big", "$313.51");
    s.act("pay.done", json!({}));
    s.is("invoice.big", "$213.51");
    s.act("nudge.open", json!({}));
    s.show(&["nudge.title", "nudge.text", "nudge.letter", "nudge.ways"]);
    s.act("nudge.send", json!({ "id": "text" }));
    s.act("pay.open", json!({}));
    s.set("pay.setTip", "20");
    s.set("pay.setHow", "venmo");
    s.show(&["pay.total", "pay.totalDetail", "pay.codeTitle", "pay.hasCode"]);
    s.act("pay.sendLink", json!({}));
    s.act("pay.done", json!({}));
    s.show(&["pay.doneWord", "pay.doneText", "invoice.standing", "invoice.canPay", "invoice.payments", "earnings.list", "earnings.owed"]);
    s.act("invoice.share", json!({}));
    println!("\nSome of it goes back");
    let payment = json!({ "id": s.state["invoice.payments"][1]["id"] });
    s.act("invoice.openPayment", payment);
    s.set("payment.setFee", 4.77);
    s.act("refund.open", json!({}));
    s.show(&["refund.most", "refund.how"]);
    s.set("refund.setAmount", 50);
    s.set("refund.setNote", "The shank broke again");
    s.act("refund.done", json!({}));
    s.is("invoice.canPay", false);
    s.show(&["invoice.standing", "invoice.payments", "earnings.month", "report.taken", "report.before", "report.sums", "report.ways", "report.items", "report.invoiced"]);
    s.act("report.export", json!({}));
    println!("\nPayments that were a mistake");
    deleting(Session::new(s.kept.clone(), s.now));
    println!("\nWork without an invoice, a cancelled one, and one that is late");
    s.act("pay.quick", json!({}));
    s.show(&["pay.itemOptions", "pay.openInvoices", "pay.canDone"]);
    s.set("pay.setItem", "own");
    s.set("pay.setPrice", 40);
    s.set("pay.setHow", "check");
    s.set("pay.setNote", "Check 204");
    s.is("pay.total", "$43.55");
    s.act("pay.done", json!({}));
    s.show(&["pay.doneWord", "pay.doneText", "invoice.title", "invoice.standing"]);
    s.act("invoice.ofClient", json!({}));
    let before = s.kept.keys().filter(|k| k.starts_with("invoice/")).count();
    assert_eq!(before, 2, "looking at an empty invoice saves nothing");
    let hour = json!({ "id": s.state["items.list"][0]["id"] });
    s.act("invoice.add", hour);
    s.set("invoice.setDue", "2026-12-20");
    s.act("invoice.share", json!({}));
    s.act("earnings.setRemind", json!({ "value": true }));
    s.core.may_remind(true);
    s.wait(20.0);
    s.show(&["invoice.standing", "nudge.letter", "earnings.owed", "earnings.owedDetail", "earnings.list", "earnings.remind", "due.remind"]);
    s.act("invoice.copy", json!({}));
    s.show(&["invoice.title", "invoice.lines", "invoice.standing", "invoice.canDelete", "invoice.canCancel"]);
    s.act("invoice.share", json!({}));
    s.act("invoice.cancel", json!({}));
    s.answer(true);
    s.set("earnings.show", "all");
    s.show(&["invoice.standing", "invoice.canPay", "invoice.canShare", "earnings.owed", "earnings.list", "activity.list"]);
    s.act("earnings.pickMonth", json!({ "x": 0.1, "y": 0.5 }));
    s.show(&["report.period", "report.periodOptions", "report.taken", "report.before"]);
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
    s.answer(false);
    assert_eq!(s.state["clients.list"].as_array().map(Vec::len), Some(1), "a no leaves everything as it is");
    s.act("clients.delete", json!({}));
    s.answer(true);
    s.show(&["clients.none", "card.subtitle", "due.none", "activity.list"]);
}
