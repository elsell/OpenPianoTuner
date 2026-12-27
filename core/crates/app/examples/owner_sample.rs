//! Writes what a piano owner's device holds, for the review pictures: the made-up tuner of review/sample-piano.json hands Ruth Hale what she
//! may see, through the running backend, and Ruth's app writes down what came (sample-owner.json), as the tuner's does what came back
//! (sample-shared.json, on top of sample-piano.json). Nothing is made up here that the app wouldn't have kept.
//! `cargo run --release -p opentuner-app --example owner_sample -- ../review`, with the backend of `./dev.sh up`
//! as it is new: Ben, who is the tuner here, has to have nothing there yet.
mod phone;

use opentuner_app::Record;
use phone::Phone;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64(bytes: &[u8]) -> String {
    let four = |b: &[u8]| {
        let bits = b.iter().chain([&0, &0]).take(3).fold(0usize, |all, b| all << 8 | usize::from(*b));
        (0..4).map(|i| if i > b.len() { '=' } else { char::from(LETTERS[bits >> (18 - 6 * i) & 63]) }).collect::<String>()
    };
    bytes.chunks(3).map(four).collect()
}
fn unbase64(text: &str) -> Vec<u8> {
    let six: Vec<u32> = text.bytes().filter_map(|b| LETTERS.iter().position(|l| *l == b)).map(|i| i as u32).collect();
    six.chunks(4).flat_map(|c| (0..c.len().saturating_sub(1)).map(|i| (c.iter().chain([&0, &0]).take(4).fold(0, |all, x| all << 6 | x) >> (16 - 8 * i)) as u8).collect::<Vec<_>>()).collect()
}

/// Lets both apps run until something is so.
fn until(what: &str, a: &mut Phone, b: &mut Phone, right: impl Fn(&Phone, &Phone) -> bool) {
    for _ in 0..1500 {
        for p in [&mut *a, &mut *b] {
            (0..10).for_each(|_| p.tick(100.0));
        }
        if right(a, b) {
            return eprintln!("{what}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    eprintln!("NOT SO: {what}\n{}\n{}\n{}\n{}\n{:?}", a.line(), b.text("join.status"), b.state["mine.toPay"], b.state["mine.news"], b.kept.keys().filter(|k| !k.starts_with("strike/")).collect::<Vec<_>>());
    std::process::exit(1);
}
fn rows<'a>(p: &'a Phone, key: &str) -> &'a [Value] {
    p.state[key].as_array().map_or(&[], Vec::as_slice)
}
fn row(p: &Phone, key: &str, title: &str) -> Value {
    let found = rows(p, key).iter().find(|r| r["title"].as_str().is_some_and(|t| t.starts_with(title)));
    json!({ "id": found.unwrap_or_else(|| panic!("no {title} in {:?}", rows(p, key)))["id"] })
}
fn json_of(r: &Record) -> Value {
    serde_json::from_str(&r.text).expect("JSON")
}

/// The sample has no sound, though its strikes say so of theirs. These keys of its last visit get the test piano's, before and after.
const HEARD: [(u8, f64); 3] = [(40, 9.0), (52, 14.0), (64, 11.0)];
fn give_sound(kept: &mut BTreeMap<String, Record>, visit: &str, now: f64) {
    for r in kept.values_mut().filter(|r| r.key.starts_with("strike/")) {
        let mut text = json_of(r);
        text["clip"] = Value::Null;
        r.text = text.to_string();
    }
    for (key, off) in HEARD {
        let mut of_key: Vec<(f64, String)> = kept.iter().filter(|(k, _)| k.starts_with("strike/")).map(|(k, r)| (k.clone(), json_of(r))).filter(|(_, s)| s["visit"] == visit && s["key"] == key).map(|(k, s)| (s["at"].as_f64().unwrap_or(0.0), k)).collect();
        of_key.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (strike, off) in [(of_key.first(), off), (of_key.last(), 0.0)] {
            let strike = &strike.expect("a strike of this key").1;
            let mut other = Phone::new("Another", BTreeMap::new(), now);
            other.set("test.setOff", off);
            other.strike(key);
            let at = |kind: &str| other.kept.iter().find(|(k, _)| k.starts_with(kind)).map(|(_, r)| r.clone()).expect("just struck");
            let mut text = json_of(&kept[strike]);
            text["clip"] = json_of(&at("strike/"))["clip"].clone();
            kept.get_mut(strike).expect("just found").text = text.to_string();
            for kind in ["sound/", "clip/"] {
                let key = strike.replace("strike/", kind);
                kept.insert(key.clone(), Record { key, ..at(kind) });
            }
        }
    }
}

fn main() {
    let folder = std::env::args().nth(1).expect("the folder of the samples");
    let server = std::env::var("SERVER").unwrap_or("http://localhost:8000".into());
    let sample: Vec<Value> = serde_json::from_str(include_str!("../../../../review/sample-piano.json")).expect("the sample");
    let word = |r: &Value, name: &str| r[name].as_str().unwrap_or("").to_owned();
    let mut kept: BTreeMap<String, Record> = sample.iter().map(|r| (word(r, "key"), Record { key: word(r, "key"), text: word(r, "text"), blob: unbase64(&word(r, "jpeg")) })).collect();
    let invoice = kept.values().filter(|r| r.key.starts_with("invoice/")).map(json_of).find(|i| i["to"] == "Ruth Hale").expect("Ruth's invoice");
    let visit = invoice["visit"].as_str().expect("a visit").to_owned();
    let now = invoice["changed"].as_f64().expect("a time") + 60_000.0;
    give_sound(&mut kept, &visit, now);

    let given: Vec<String> = kept.keys().cloned().collect();
    let mut anna = Phone::start("The tuner's", kept, now);
    let mut ruth = Phone::start("Ruth's", BTreeMap::new(), now);
    ruth.set("role.choose", "owner");
    anna.sign_in(&server, "ben");
    until("The tuner is in step", &mut anna, &mut ruth, |a, _| a.unsent() == 0 && a.line().starts_with("In step"));
    for (field, value) in [("Name", "Anna Berg Piano Service"), ("Address", "12 Hammer Lane\nSpringfield, IL 62701"), ("Phone", "555 0100"), ("Email", "anna@example.com"), ("HowToPay", "By check to Anna Berg, or cash at the visit.")] {
        anna.set(&format!("shop.set{field}"), value);
    }
    let client = row(&anna, "clients.list", "Ruth Hale");
    anna.act("clients.open", client.clone());
    anna.act("sharing.invite", json!({ "id": "text" }));
    ruth.set("join.setLink", anna.message.clone());
    ruth.go("join.go");
    ruth.fill_in("anna");
    until("Ruth is connected", &mut anna, &mut ruth, |_, r| r.state["mine.connected"] == true && r.text("mine.title") == "Practice piano");

    anna.act("service.open", json!({ "id": visit }));
    anna.set("service.setTuned", true);
    anna.set("service.setTold", "New hammer shank at F5, and two keys eased. It will settle over a few weeks. Keep the room between 40 and 60% humidity if you can.");
    for (photo, note) in rows(&anna, "service.photos").iter().map(|r| json!({ "id": r["id"] })).collect::<Vec<_>>().into_iter().zip(["Ready for the season", "The strings, cleaned"]) {
        anna.act("photo.open", photo);
        anna.set("photo.setNote", note);
        anna.set("photo.setShared", true);
    }
    until("The invoice, the note and the photos came", &mut anna, &mut ruth, |_, r| rows(r, "mine.toPay").len() == 1 && rows(r, "mine.news").iter().any(|n| n["detail"].as_str().is_some_and(|d| d.starts_with("New hammer"))) && r.kept.keys().filter(|k| k.starts_with("image/")).count() == 2 && r.kept.keys().filter(|k| k.starts_with("sound/")).count() == 2 * HEARD.len());
    let heard: Vec<String> = ruth.kept.keys().filter(|k| k.starts_with("sound/")).cloned().collect();
    // she checks it a day later
    for p in [&mut anna, &mut ruth] {
        p.now += 24.0 * phone::HOUR;
    }
    ruth.go("client.startSelfCheck");
    for key in [4, 16, 28, 37, 40, 49, 52, 64, 76] {
        ruth.set("test.setOff", 1.0);
        ruth.strike(key);
    }
    ruth.go("client.stopSelfCheck");
    ruth.set("wish.setKind", "repair");
    ruth.set("wish.setText", "The damper of C\u{266f}4 still rings on a little.");
    ruth.go("wish.send");
    anna.act("clients.open", client);
    until("Her wish is with the tuner", &mut anna, &mut ruth, |a, _| rows(a, "inbox.wishes").len() == 1);
    anna.act("letter.open", json!({ "id": rows(&anna, "inbox.wishes")[0]["id"] }));
    anna.set("letter.setDay", "2027-01-14");
    until("And so is the day", &mut anna, &mut ruth, |_, r| r.state["mine.hasWaiting"] == false && rows(r, "wish.sent").iter().any(|w| w["trailing"].as_str().is_some_and(|t| t.contains("Jan 14"))));

    // the server and the sign-in are nobody's, and her own check goes without its sound, as in the other sample
    let text = |r: &Record| match r.key.as_str() {
        "sign-in" => json!({ "tokens": "https://tuning.example.com/oauth2/token", "refresh": "made-up" }).to_string(),
        "sync" | "portal" => {
            let mut v = json_of(r);
            for (field, value) in [("server", "tuning.example.com"), ("person", "made-up"), ("typed", "")] {
                if v.get(field).is_some() {
                    v[field] = value.into();
                }
            }
            if v.get("taken").is_some_and(Value::is_object) {
                v["taken"]["s"] = "https://tuning.example.com".into();
                v["taken"]["t"] = "made-up".into();
            }
            v.to_string()
        }
        _ => r.text.clone(),
    };
    let write = |name: &str, records: Vec<&Record>| {
        let line = |r: &Record| match r.key.split('/').next() {
            Some("image") => json!({ "key": r.key, "jpeg": base64(&r.blob) }),
            Some("sound") => json!({ "key": r.key, "sound": base64(&r.blob) }),
            _ => json!({ "key": r.key, "text": text(r) }),
        };
        let all: Vec<String> = records.into_iter().map(|r| line(r).to_string()).collect();
        std::fs::write(format!("{folder}/{name}"), format!("[\n{}\n]\n", all.join(",\n"))).expect("the folder of the samples");
    };
    write("sample-owner.json", ruth.kept.values().filter(|r| !["sound/", "clip/"].iter().any(|k| r.key.starts_with(k)) || heard.contains(&r.key.replacen("clip/", "sound/", 1))).collect());
    let is_hers = |r: &&Record| ["sharing/", "letter/"].iter().any(|k| r.key.starts_with(k)) || !given.contains(&r.key) && ["visit/", "strike/"].iter().any(|k| r.key.starts_with(k));
    write("sample-shared.json", anna.kept.values().filter(is_hers).collect());
    // and it ends well, so that nothing is left on the server
    ruth.go("join.askLeave");
    ruth.go("join.leave");
    until("She left", &mut anna, &mut ruth, |a, r| r.state["mine.connected"] == false && a.text("sharing.status").contains("disconnected"));
}
