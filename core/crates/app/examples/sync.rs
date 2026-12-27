//! Two of Anna's devices and one of Ben's, each with a real core, against the running backend: signing in, the first sync, edits on
//! both while offline, a deletion against an edit, a restart in the middle of sending, and an expired token.
//! `./dev.sh up && ./dev.sh check` in backend/. The clock is made up and runs fast; the network and the server are real.

mod phone;

use opentuner_app::Mic;
use phone::{HOUR, Phone, check};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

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
    phone.go("tune.skipSweep");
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
    let secret: Value = serde_json::from_str(&phone.kept["sign-in"].text).expect("JSON");
    let refresh = secret["refresh"].as_str().expect("a token").to_owned();
    check("The sign-in is only in what is marked secret", phone.secrets.contains(&"sign-in".to_owned()) && !phone.kept.iter().any(|(k, r)| k != "sign-in" && r.text.contains(&refresh)));

    println!("-- edits on both while offline --");
    let id = phone.pianos().iter().find(|p| p["title"] == church.as_str()).expect("the piano")["id"].clone();
    tablet.act("piano.open", json!({ "id": id }));
    (phone.online, tablet.online) = (false, false);
    phone.strike(28);
    phone.go("piano.startVisit");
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
    check("A token the server refuses is replaced by itself", phone.sent.starts_with(&["GET api/v1/libraries/*/changes", "POST oauth2/token"].map(String::from)) && phone.line().starts_with("In step"));
    phone.sent.clear();
    phone.now += HOUR;
    phone.sync();
    check("So is one that ran out", phone.sent.starts_with(&["POST oauth2/token".to_owned()]));

    println!("-- a stranger --");
    let mut ben = Phone::new("Ben's phone", BTreeMap::new(), start);
    ben.sign_in(&server, "ben");
    ben.sync();
    check("Ben sees nothing of Anna's", ben.names() == ["Practice piano"] || !ben.names().iter().any(|n| n.contains(&run)));

    println!("-- signing out --");
    phone.go("settings.signOut");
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
