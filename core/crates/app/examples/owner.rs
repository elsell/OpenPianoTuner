//! Anna tunes Ben's piano. Her app and his, each with a real core, meet at the running backend: the first question, an invitation, what
//! he sees and what he must never see, a check he makes without a connection, a wish for a visit, and the end of it.
//! `./dev.sh up && ./dev.sh check` in backend/. The clock is made up and runs fast; the network and the server are real.
mod phone;

use phone::{Phone, check};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

const DAY: f64 = 24.0 * phone::HOUR;

/// Lets both apps run until something is so. What one sends can be read by the other a moment later.
fn until(what: &str, a: &mut Phone, b: &mut Phone, right: impl Fn(&Phone, &Phone) -> bool) {
    let start = a.now;
    for _ in 0..1500 {
        for p in [&mut *a, &mut *b] {
            (0..10).for_each(|_| p.tick(100.0));
        }
        if right(a, b) {
            println!("ok    {what} ({:.0} s of theirs)", (a.now - start) / 1000.0);
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("{:#?}\n{:#?}", a.sent.iter().rev().take(12).collect::<Vec<_>>(), b.sent.iter().rev().take(12).collect::<Vec<_>>());
    check(what, false);
}
fn rows<'a>(p: &'a Phone, key: &str) -> &'a [Value] {
    p.state[key].as_array().map_or(&[], Vec::as_slice)
}
fn first(p: &Phone, key: &str) -> Value {
    json!({ "id": rows(p, key)[0]["id"] })
}
/// All that is stored on a device, as one text.
fn all(p: &Phone) -> String {
    p.kept.values().map(|r| format!("{} {}\n", r.key, r.text)).collect()
}
fn self_check(p: &mut Phone, off: f64) {
    p.go("client.startSelfCheck");
    for key in [4, 16, 28, 37, 40, 49, 52, 64, 76] {
        p.set("test.setOff", off);
        p.strike(key);
    }
}

fn main() {
    let server = std::env::var("SERVER").unwrap_or("http://localhost:8000".into());
    let start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_secs_f64() * 1000.0;
    let run = format!("{:05}", (start / 1000.0) as u64 % 100_000);

    println!("-- the first question --");
    let mut ben = Phone::start("Ben's phone", BTreeMap::new(), start);
    check("A new app asks whose piano it is", ben.tab == "welcome");
    ben.restart();
    check("And asks again when it wasn't answered", ben.tab == "welcome");
    let mut anna = Phone::new("Anna's phone", BTreeMap::new(), start);
    check("A tuner gets the tuner's app", anna.tab == "today");
    ben.set("role.choose", "owner");
    check("An owner gets the owner's", ben.tab == "home" && ben.text("mine.title") == "My piano" && ben.state["mine.apart"] == true);
    ben.set("role.choose", "tuner");
    check("They can still change it", ben.tab == "today");
    ben.set("role.choose", "owner");
    let mut old = ben.kept.clone();
    old.remove("role");
    check("Whoever used the app before is a tuner, and isn't asked", Phone::start("An old phone", old, start).tab.is_empty());

    println!("-- before they are connected --");
    self_check(&mut ben, 6.0);
    check("Ben can check his piano on his own", ben.state["client.selfDone"] == true && ben.text("mine.headline") == "Your piano has drifted a little");
    println!("      {}. {} {}", ben.text("mine.headline"), ben.text("mine.line"), ben.text("client.selfGoes"));
    check("Nothing goes out", ben.sent.is_empty());

    println!("-- Anna's work --");
    anna.sign_in(&server, "anna");
    anna.sync();
    for (field, value) in [("shop.setName", "Anna's Pianos"), ("shop.setPhone", "555 0100"), ("shop.setEmail", "anna@example.com"), ("shop.setHowToPay", "By bank transfer.")] {
        anna.set(field, value);
    }
    let secrets = ["Slow to pay. SECRETNOTE", "Cracked bridge, tell nobody. SECRETVISIT", "SECRETOTHER", "SECRETPART", "SECRETPHOTO", "SECRETDRAFT", "SECRETPAYMENT"];
    for (name, note) in [(format!("Ben {run}"), secrets[0]), (format!("SECRETOTHER {run}"), "")] {
        anna.go("clients.new");
        anna.set("clients.setName", name);
        anna.set("clients.setNote", note);
        anna.set("clients.setPhone", "555 0199");
        anna.go("clients.add");
        anna.go("clients.addPiano");
        anna.set("piano.setNewName", if note.is_empty() { "SECRETOTHER upright" } else { "Hall upright" });
        anna.go("piano.add");
        anna.act("app.tab", json!({ "tab": "tune" }));
        anna.go("tune.skipSweep");
        anna.act("app.open", json!({ "screen": "visit" }));
        // before and after of some keys, and her own word that it was a tuning
        for (key, off) in [(40, 9.0), (44, 12.0), (49, 7.0), (40, 0.3), (44, -0.2), (49, 0.1)] {
            anna.set("test.setOff", off);
            anna.strike(key);
        }
        anna.set("service.setTuned", true);
        anna.go("invoice.ofVisit");
        anna.act("invoice.openLine", json!({ "id": "0" }));
        anna.set("line.setEach", 150.0);
    }
    // back to Ben's
    let ben_row = rows(&anna, "clients.list").iter().find(|r| r["title"].as_str().is_some_and(|t| t == format!("Ben {run}"))).expect("Ben")["id"].clone();
    anna.act("clients.open", json!({ "id": ben_row }));
    let piano = first(&anna, "clients.pianos");
    let visit = first(&anna, "clients.visits");
    anna.act("service.open", visit.clone());
    anna.set("service.setNote", secrets[1]);
    anna.act("inspection.open", json!({ "id": "bridges" }));
    anna.set("part.setNote", secrets[3]);
    anna.act("photo.take", json!({ "whole": true }));
    anna.core.photo(vec![0xff, 0xd8, 0xff, 0xd9]);
    anna.tick(16.0);
    let hidden = first(&anna, "service.photos");
    anna.act("photo.open", hidden);
    anna.set("photo.setNote", secrets[4]);
    anna.act("photo.take", json!({ "whole": true }));
    anna.now += 1000.0;
    anna.core.photo(vec![0xff, 0xd8, 0xff, 0xda, 0xff, 0xd9]);
    anna.tick(16.0);
    let shown = first(&anna, "service.photos");
    anna.act("photo.open", shown);
    anna.set("photo.setNote", "The new hammer");
    anna.set("photo.setShared", true);

    println!("-- the invitation --");
    until("Anna's app is in step", &mut anna, &mut ben, |a, _| a.unsent() == 0 && a.line().starts_with("In step"));
    anna.act("clients.open", json!({ "id": ben_row }));
    check("Anna can invite Ben", anna.state["sharing.canInvite"] == true);
    println!("      {}", anna.text("sharing.status"));
    anna.act("sharing.invite", json!({ "id": "text" }));
    println!("      {}", anna.message);
    check("The message has a link", anna.message.contains("/#join=") && anna.text("sharing.summary") == "Invited");
    ben.set("join.setLink", "https://example.com/hello");
    check("Any other link is turned down in words", ben.state["join.canJoin"] == false && ben.text("join.status").starts_with("That isn't"));
    ben.set("join.setLink", anna.message.clone());
    check("Ben sees who it is from before he takes it up", ben.state["join.canJoin"] == true && ben.text("join.status").contains("Anna's Pianos"));
    println!("      {}", ben.text("join.status"));
    ben.go("join.go");
    ben.fill_in("ben");
    until("Ben is connected", &mut anna, &mut ben, |_, b| b.state["mine.connected"] == true);
    until("Anna hears of it", &mut anna, &mut ben, |a, _| a.text("sharing.summary") == "Connected");
    until("Ben sees his piano", &mut anna, &mut ben, |_, b| b.text("mine.title") == "Hall upright");
    ben.tick(16.0);
    for key in ["mine.subtitle", "mine.headline", "mine.line", "mine.lastTuned", "mine.next", "mine.nextDetail"] {
        println!("      {key}: {}", ben.text(key));
    }

    println!("-- his check of before, which Anna gets by itself --");
    until("It reaches Anna's app", &mut anna, &mut ben, |a, _| a.text("app.notice").contains("sent a check of Hall upright"));
    until("And is under the right piano", &mut anna, &mut ben, |a, _| rows(a, "clients.visits").len() == 2 && rows(a, "inbox.ofClient").len() == 1);
    anna.act("letter.open", first(&anna, "inbox.ofClient"));
    check("She opens it where a tuning is looked at", anna.text("client.title") == "Hall upright" && anna.text("client.within").ends_with("of 9"));
    println!("      {} strikes, {} sounds", anna.count("strike/"), anna.kept.keys().filter(|k| k.starts_with("sound/")).count());
    check("With its sound", anna.kept.keys().filter(|k| k.starts_with("sound/")).count() >= 9 + 12);

    println!("-- what he sees, and what he doesn't --");
    check("The invoice isn't there before it is handed over", rows(&ben, "mine.invoices").is_empty());
    anna.act("clients.open", json!({ "id": ben_row }));
    anna.act("service.open", visit.clone());
    anna.set("service.setTold", "New hammer at F5. Keep the room above 40% humidity.");
    anna.act("invoice.open", first(&anna, "service.invoice"));
    // he paid a part of it, and what she noted about that is hers
    anna.go("pay.open");
    anna.set("pay.setAmount", 100.0);
    anna.set("pay.setHow", "check");
    anna.set("pay.setNote", secrets[6]);
    anna.go("pay.done");
    anna.go("pay.close");
    anna.set("shop.setVenmo", "@anna-berg-pianos");
    anna.go("invoice.share");
    until("A note for him and the invoice come", &mut anna, &mut ben, |_, b| rows(b, "mine.toPay").len() == 1 && rows(b, "mine.news").iter().any(|r| r["detail"].as_str().is_some_and(|d| d.starts_with("New hammer"))));
    until("The photo she showed him too", &mut anna, &mut ben, |_, b| b.kept.keys().filter(|k| k.starts_with("image/")).count() == 1);
    ben.act("mine.openVisit", first(&ben, "mine.news"));
    println!("      {}: {} {} photo", ben.text("mine.visitTitle"), ben.text("mine.told"), rows(&ben, "mine.photos").len());
    check("He can hear the difference", ben.state["mine.canHear"] == true && ben.kept.keys().filter(|k| k.starts_with("sound/")).count() == 9 + 6);
    ben.act("mine.openInvoice", first(&ben, "mine.toPay"));
    ben.go("mine.savePdf");
    check("And keep the invoice as a PDF", ben.files.last().is_some_and(|f| f.0.ends_with(".pdf") && f.1.starts_with(b"%PDF")));
    println!("      {} {}, {}", ben.text("invoice.bigTitle"), ben.text("invoice.big"), ben.text("invoice.standing"));
    ben.go("mine.payVenmo");
    check("And pay the rest with Venmo, two taps from home", ben.state["mine.canVenmo"] == true && ben.message.starts_with("https://venmo.com/u/anna-berg-pianos?txn=pay&amount=50.00&note="));
    check("With a call one tap away", ben.state["mine.canCall"] == true && ben.text("mine.callDetail") == "555 0100");
    let on_his = all(&ben);
    for s in secrets.iter().map(|s| s.split_whitespace().last().unwrap_or("?")) {
        check(&format!("{s} isn't on his phone"), !on_his.contains(s));
    }
    for kind in ["inspection/", "price/", "entry/", "times/", "sharing/"] {
        check(&format!("Nor is any {kind}"), !ben.kept.keys().any(|k| k.starts_with(kind)));
    }
    check("Nor who else she tunes for", ben.kept.keys().filter(|k| k.starts_with("client/")).count() == 1 && ben.kept.keys().filter(|k| k.starts_with("piano/")).count() == 1);

    println!("-- without a connection --");
    ben.online = false;
    ben.now += 40.0 * DAY;
    anna.now = ben.now;
    ben.restart();
    check("All of it is there after a restart", ben.text("mine.title") == "Hall upright" && rows(&ben, "mine.visits").len() == 2 && ben.state["mine.canHear"] == true);
    self_check(&mut ben, 11.0);
    ben.go("client.stopSelfCheck");
    ben.set("wish.setKind", "repair");
    ben.set("wish.setText", "The B above middle C sticks.");
    ben.go("wish.send");
    ben.wait(200.0);
    println!("      {}. {}", ben.text("mine.headline"), ben.text("mine.line"));
    check("He is told that it waits", ben.state["mine.hasWaiting"] == true && ben.text("mine.waiting").starts_with("No connection"));
    check("The piano is out of tune now", ben.text("mine.headline") == "Your piano is out of tune");
    check("Trying again gets rarer", ben.sent.len() < 40);
    ben.restart();
    ben.online = true;
    anna.act("clients.open", json!({ "id": ben_row }));
    until("Once there is one, both go out by themselves", &mut anna, &mut ben, |a, _| rows(a, "clients.visits").len() == 3 && rows(a, "inbox.wishes").len() == 1);
    until("And nothing waits any more", &mut anna, &mut ben, |_, b| b.state["mine.hasWaiting"] == false);

    println!("-- an answer --");
    anna.act("letter.open", first(&anna, "inbox.wishes"));
    println!("      {}, {}: {}", anna.text("inbox.title"), anna.text("inbox.subtitle"), anna.text("inbox.text"));
    anna.set("letter.setDay", "2027-03-05");
    until("Ben sees the day she comes", &mut anna, &mut ben, |_, b| rows(b, "wish.sent").iter().any(|r| r["trailing"].as_str().is_some_and(|t| t.contains("Mar 5") || t.contains("5 Mar"))));
    anna.go("letter.done");

    println!("-- the end --");
    anna.act("clients.open", json!({ "id": ben_row }));
    let sharing = format!("sharing/{}", ben_row.as_str().expect("an id"));
    anna.go("sharing.askEnd");
    anna.go("sharing.end");
    until("Anna ends it, and the server lets go of all of it", &mut anna, &mut ben, |a, _| a.kept[&sharing].text.contains("\"deleted\":true"));
    until("Ben is told, and keeps what he has", &mut anna, &mut ben, |_, b| b.state["mine.connected"] == false && b.text("join.status").contains("stopped sharing") && b.text("mine.title") == "Hall upright");

    println!("-- once more, and Ben ends it --");
    anna.act("sharing.invite", json!({ "id": "text" }));
    ben.set("join.setLink", anna.message.clone());
    ben.go("join.go");
    until("He takes up a new invitation without signing in again", &mut anna, &mut ben, |a, b| b.state["mine.connected"] == true && a.text("sharing.summary") == "Connected");
    until("And has his piano again", &mut anna, &mut ben, |_, b| b.state["join.status"].as_str().is_some_and(|s| s.starts_with("You see")));
    ben.go("join.askLeave");
    ben.go("join.leave");
    until("He leaves", &mut anna, &mut ben, |a, b| b.state["mine.connected"] == false && a.text("sharing.status").contains("disconnected"));
    check("And is signed out", !ben.kept.contains_key("sign-in"));
    let _ = piano;
    println!("All right.");
}
