//! What a client sees of their pianos in an app of their own (own.rs). It is made here, on the tuner's device, record by record and
//! field by field: only what is written down below ever leaves it. The tuner's own notes, inspections, prices, activity, other clients
//! and earnings are not among it.
//!
//! A page is a list of records, each with its key, so that the owner's app can keep them and work without a connection.

use super::books::{Card, Client, MAIN, Photo, Service, Shop};
use super::portal::{TOO_LONG, rev};
use crate::Core;
use crate::export::base64;
use crate::store::{ClipInfo, Kept, Piano, Sound, Strike, Visit, pack, write, write_book};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Keys whose sound an owner can hear before and after the last tuning: those it did most for.
const HEARD: usize = 8;
/// Seconds of each, and samples a second at least. A piano has little above half of that.
const SECONDS: f64 = 3.0;
const RATE: f64 = 20_000.0;

fn page(records: Vec<(String, String)>) -> String {
    json!({ "records": records }).to_string()
}
/// What an owner's app makes of a page. Nothing in it is trusted.
pub(super) fn records(page: &str) -> Vec<(String, String)> {
    let mut page: Value = serde_json::from_str(page).unwrap_or_default();
    serde_json::from_value(page["records"].take()).unwrap_or_default()
}

/// Half the samples a second, until there are just enough.
fn thinned(mut samples: Vec<f32>, mut rate: f64) -> (Vec<f32>, f64) {
    samples.truncate((SECONDS * rate) as usize);
    while rate / 2.0 >= RATE {
        samples = samples.as_chunks::<2>().0.iter().map(|[a, b]| (a + b) / 2.0).collect();
        rate /= 2.0;
    }
    (samples, rate)
}

impl Core {
    /// All pages of a client, each with its version.
    pub(super) fn pages_for(&self, client: &str) -> BTreeMap<String, String> {
        let mut all = BTreeMap::new();
        let mut add = |key: String, rev: String| drop(all.insert(key, rev));
        add("home".into(), rev(&self.home_page(client)));
        for p in self.pianos_of(client) {
            for v in self.seen(p).into_iter().filter(|v| v.check || self.is_tuning(v)) {
                add(format!("strikes/{}", v.id), rev(&self.strikes_page(p, v)));
            }
            // neither a sound nor a picture ever changes
            for s in self.heard(p) {
                add(format!("clip/{}", s.id), "1".into());
            }
        }
        for (id, _) in self.shared_photos(client) {
            add(format!("image/{id}"), "1".into());
        }
        all
    }
    /// One of them, but for pictures, which only the device has.
    pub(super) fn page_body(&self, client: &str, key: &str) -> Option<String> {
        let (kind, id) = key.split_once('/').unwrap_or((key, ""));
        let pianos = self.pianos_of(client);
        match kind {
            "home" => Some(self.home_page(client)),
            "strikes" => pianos.into_iter().find_map(|p| Some(self.strikes_page(p, p.visit_by_id(id)?))),
            "clip" => {
                let (samples, rate) = self.store.clip(id).filter(|c| !c.0.is_empty())?;
                let (samples, rate) = thinned(samples, rate);
                Some(page(vec![(key.into(), write(&Sound { rate, sound: base64(&pack(samples.into_iter())), changed: 0.0 }))]))
            }
            _ => None,
        }
    }
    fn shared_photos(&self, client: &str) -> Vec<(&String, &Photo)> {
        let of_client = |piano: &str| self.store.books.cards.get(piano).is_some_and(|c| c.client == client);
        self.store.books.photos.iter().filter(|(_, p)| p.shared && of_client(&p.piano)).collect()
    }
    /// The visits an owner sees: tunings, checks, and those with something for them. A piano always has one, because without any there
    /// is no piano in the app.
    fn seen<'a>(&self, piano: &'a Piano) -> Vec<&'a Visit> {
        let b = &self.store.books;
        let is_seen = |v: &&Visit| {
            if v.check {
                return self.struck(&v.id).keys() > 0;
            }
            self.is_tuning(v)
                || b.services.get(&v.id).is_some_and(|s| !s.told.trim().is_empty())
                || b.photos.values().any(|p| p.shared && p.visit == v.id)
                || b.invoices.values().any(|i| i.sent > 0.0 && i.visit == v.id)
        };
        let mut seen: Vec<&Visit> = piano.visits.iter().filter(is_seen).collect();
        if seen.iter().all(|v| v.check) {
            seen.extend(piano.visits.iter().rfind(|v| !v.check));
        }
        seen
    }
    /// The strikes whose sound goes along: before and after of the last tuning.
    fn heard(&self, piano: &Piano) -> Vec<&Strike> {
        let Some(visit) = piano.visits.iter().rfind(|v| self.is_tuning(v)) else { return Vec::new() };
        // the sound itself may be on another of the tuner's devices, which then puts it there
        let has_sound = |s: &Strike| s.clip.is_some();
        let mut both: Vec<(&Strike, &Strike)> = self.store.by_key(&visit.id).values().filter_map(|k| k.before.zip(k.after)).filter(|(b, a)| has_sound(b) && has_sound(a)).collect();
        both.sort_by(|x, y| (y.0.score() - y.1.score()).total_cmp(&(x.0.score() - x.1.score())));
        both.into_iter().take(HEARD).flat_map(|(b, a)| [b, a]).collect()
    }

    fn home_page(&self, client: &str) -> String {
        let b = &self.store.books;
        let mut all: Vec<(String, String)> = Vec::new();
        let s = b.shop();
        // how the tuner counts tax and how long they give is on each invoice
        let shop = Shop { every: s.every, name: s.name, address: s.address, phone: s.phone, email: s.email, tax_number: s.tax_number, how_to_pay: s.how_to_pay, currency: self.currency().code.into(), changed: s.changed, ..Shop::default() };
        all.push((format!("shop/{MAIN}"), write_book(&shop)));
        if let Some(c) = b.clients.get(client).cloned() {
            let own = Client { name: c.name, phone: c.phone, email: c.email, address: c.address, note: String::new(), since: c.since, changed: c.changed };
            all.push((format!("client/{client}"), write_book(&own)));
        }
        for p in self.pianos_of(client) {
            let piano = Piano { id: p.id.clone(), name: p.name.clone(), kind: p.kind, plain_low: p.plain_low, aims: p.aims.clone(), changed: p.changed, ..Piano::default() };
            all.push((format!("piano/{}", p.id), write(&piano)));
            let c = self.card(&p.id);
            let card = Card { client: client.into(), maker: c.maker, serial: c.serial, year: c.year, place: c.place, every: c.every, tuned_before: c.tuned_before, next: c.next, next_set: c.next_set, asked: 0.0, changed: c.changed };
            all.push((format!("card/{}", p.id), write_book(&card)));
            if let Some((lock, kept)) = p.lock.as_ref().and_then(|l| Some((&l.id, self.store.kept(&l.id)?))) {
                let Kept { piano, at, keys, stiffness, curves, lowest_plain, changed } = kept.clone();
                all.push((format!("lock/{lock}"), write(&Kept { piano, at, keys, stiffness, curves, lowest_plain, changed })));
            }
            for v in self.seen(p) {
                let visit = Visit { id: v.id.clone(), piano: p.id.clone(), began: v.began, check: v.check, targets_from: v.targets_from, before_from: v.before_from, after_from: v.after_from, unswept: v.unswept, changed: v.changed };
                all.push((format!("visit/{}", v.id), write(&visit)));
                if !v.check {
                    let s = b.services.get(&v.id).cloned().unwrap_or_default();
                    all.push((format!("service/{}", v.id), write_book(&Service { note: String::new(), told: s.told, tuned: Some(self.is_tuning(v)), changed: s.changed })));
                }
            }
        }
        for (id, p) in self.shared_photos(client) {
            let photo = Photo { piano: p.piano.clone(), visit: p.visit.clone(), part: p.part.clone(), note: p.note.clone(), shared: true, at: p.at, changed: p.changed };
            all.push((format!("photo/{id}"), write_book(&photo)));
        }
        // an invoice is the client's own once it was handed over, and all of it is on the paper they got
        for (id, i) in b.invoices.iter().filter(|(_, i)| i.client == client && i.sent > 0.0) {
            all.push((format!("invoice/{id}"), write_book(i)));
            all.extend(self.payments_of(id).map(|(id, p)| (format!("payment/{id}"), write_book(p))));
        }
        for (id, l) in b.letters.iter().filter(|(_, l)| l.client == client && l.what != "check") {
            let own = super::books::Letter { client: String::new(), ..l.clone() };
            all.push((format!("letter/{id}"), write_book(&own)));
        }
        page(all)
    }
    /// Before and after of every key of a tuning, or all strikes of a check. Not each try in between.
    fn strikes_page(&self, piano: &Piano, visit: &Visit) -> String {
        let heard: Vec<&str> = if visit.check { Vec::new() } else { self.heard(piano).into_iter().map(|s| s.id.as_str()).collect() };
        let strikes: Vec<&Strike> = if visit.check {
            self.store.in_visit(&visit.id).filter(|s| s.settled).collect()
        } else {
            self.store.by_key(&visit.id).into_values().flat_map(|k| [k.before, k.after]).flatten().filter(|s| s.settled).collect()
        };
        let text = |s: &Strike, whole: bool| {
            let clip = s.clip.as_ref().filter(|_| heard.contains(&s.id.as_str())).map(|c| {
                let mut rate = c.rate;
                while rate / 2.0 >= RATE {
                    rate /= 2.0;
                }
                ClipInfo { rate, seconds: c.seconds.min(SECONDS), ..c.clone() }
            });
            (format!("strike/{}", s.id), write(&Strike { clip, string: s.string.clone().filter(|_| whole), ..s.clone() }))
        };
        let whole = page(strikes.iter().map(|s| text(s, true)).collect());
        // each string's partials are most of it
        if whole.len() <= TOO_LONG { whole } else { page(strikes.iter().map(|s| text(s, false)).collect()) }
    }
}
