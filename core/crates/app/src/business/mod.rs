//! The business side: whose pianos these are, what was done at each visit, and who is due. It works on the same pianos and visits as
//! the tuning, and never changes a strike or a target.

mod activity;
pub mod books;
mod clients;
mod day;
mod due;
mod visits;

use crate::Core;
use crate::generated::State;
use crate::store::{Pass, Piano, Visit};
use books::Client;
pub use day::Day;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Keys struck while tuning that make a visit count as a tuning: two octaves, which no repair and no quick check takes.
const TUNING: u32 = 24;

/// After this long, going back to a piano is another visit.
pub(crate) const ANOTHER_DAY: f64 = 10.0 * 3_600_000.0;

/// What was struck at a visit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Struck {
    /// One bit for each key, and the same without those of the pass before tuning.
    all: u128,
    tuning: u128,
    first: f64,
    last: f64,
}
impl Struck {
    fn keys(&self) -> usize {
        self.all.count_ones() as usize
    }
}

/// What the business screens are looking at.
#[derive(Default)]
pub struct Desk {
    client: String,
    piano: String,
    visit: String,
    /// A client that isn't added yet, and the piano they are added for.
    draft: Option<Client>,
    draft_for: Option<String>,
    /// Whose a piano being added is.
    new_piano_of: String,
    search: String,
    piano_search: String,
    ask_delete: bool,
    /// The message to a client, once the person changed it.
    letter: Option<String>,
    /// The activity list is about the client looked at.
    of_client: bool,
    /// By visit.
    struck: HashMap<String, Struck>,
    /// Goes up with everything done on these screens.
    revision: u64,
    /// What was shown last, boiled down to one number.
    shown: u64,
}

impl Core {
    pub(crate) fn today(&self) -> Day {
        self.day_at(self.now)
    }
    fn day_at(&self, ms: f64) -> Day {
        Day::of(ms, self.device.minutes_from_utc)
    }
    /// A day, for a text that takes a date.
    fn at(&self, day: Day) -> f64 {
        day.noon(self.device.minutes_from_utc)
    }
    /// Every word is another one now.
    pub(crate) fn desk_all_again(&mut self) {
        self.desk.shown = 0;
    }
    /// Something changed that no record shows.
    pub(crate) fn desk_changed(&mut self) {
        self.desk.revision += 1;
    }

    fn count_strikes(&mut self) {
        let mut struck: HashMap<String, Struck> = HashMap::new();
        for s in &self.store.strikes {
            let bit = 1u128 << s.key;
            let of = |v: &mut Struck| {
                v.all |= bit;
                v.tuning |= if matches!(s.pass, Pass::None | Pass::After) { bit } else { 0 };
                v.first = if v.first == 0.0 { s.at } else { v.first.min(s.at) };
                v.last = v.last.max(s.at);
            };
            match struck.get_mut(&s.visit) {
                Some(v) => of(v),
                None => of(struck.entry(s.visit.clone()).or_default()),
            }
        }
        self.desk.struck = struck;
    }
    fn struck(&self, visit: &str) -> Struck {
        self.desk.struck.get(visit).copied().unwrap_or_default()
    }
    fn is_tuning(&self, visit: &Visit) -> bool {
        let said = self.store.books.services.get(&visit.id).and_then(|s| s.tuned);
        !visit.check && said.unwrap_or(self.struck(&visit.id).tuning.count_ones() >= TUNING)
    }
    /// The day a visit is known by: when its last key was struck, or when it began.
    fn day_of(&self, visit: &Visit) -> Day {
        self.day_at(self.struck(&visit.id).last.max(visit.began))
    }
    /// The moment of the last tuning in this app, or 0.
    fn tuned_at(&self, piano: &Piano) -> f64 {
        piano.visits.iter().filter(|v| self.is_tuning(v)).map(|v| self.struck(&v.id).last.max(v.began)).fold(0.0, f64::max)
    }
    fn last_tuned(&self, piano: &Piano) -> Option<Day> {
        let here = piano.visits.iter().filter(|v| self.is_tuning(v)).map(|v| self.day_of(v)).max();
        here.max(self.store.books.cards.get(&piano.id).and_then(|c| c.tuned_before))
    }
    /// A screen that is opened by itself is about the open piano, the visit going on and whose piano it is.
    pub(crate) fn desk_to_open_piano(&mut self) {
        self.desk.piano = self.store.piano().id.clone();
        self.desk.visit = self.store.visit().id.clone();
        self.desk.client = self.owner(&self.desk.piano).map_or(String::new(), |o| o.0.to_owned());
        (self.desk.draft, self.desk.letter) = (None, None);
        self.desk_changed();
    }

    /// Everything the business screens show. It is worked out again only when something in it can have changed, since there may be
    /// hundreds of clients and a strike changes nothing here until it makes a visit a tuning.
    pub(crate) fn view_business(&mut self, s: &mut State) {
        self.count_strikes();
        let mut h = DefaultHasher::new();
        (self.store.books.revision, self.desk.revision, self.today(), &self.store.settings.piano, &self.store.visit().id).hash(&mut h);
        for p in &self.store.pianos {
            (&p.id, &p.name, p.lock.is_some()).hash(&mut h);
            for v in &p.visits {
                (&v.id, self.is_tuning(v), self.day_of(v)).hash(&mut h);
            }
        }
        let now = h.finish();
        if now == self.desk.shown {
            return;
        }
        self.desk.shown = now;
        self.view_pianos(&mut s.piano);
        self.view_clients(&mut s.clients);
        self.view_card(&mut s.card);
        self.view_service(&mut s.service);
        self.view_due(&mut s.due);
        self.view_activity(&mut s.activity);
    }
}

/// Whether every word of a search is somewhere in these texts.
fn finds(search: &str, texts: &[&str]) -> bool {
    let all = texts.join(" ").to_lowercase();
    search.to_lowercase().split_whitespace().all(|w| all.contains(w))
}
/// Order for names, as people read a list: capitals don't matter.
fn by_name(name: &str) -> String {
    name.to_lowercase()
}
