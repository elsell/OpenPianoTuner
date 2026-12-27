//! Suggestions while an address is typed.
//!
//! They come from public lists of addresses, one for each state, which this device keeps. So they work without a connection, and
//! nobody learns what is typed: all that is ever asked for is a whole state's list. Typing an address by hand works as it always did.
//!
//! tools/addresses makes the lists, and the branch `addresses` of the repository has them.

mod list;

use crate::generated::{AreasState, Row, Screen, Tone};
use crate::store::{Store, read_record};
use crate::words::say;
use crate::{Core, Effect, Record, Request};
use list::{Best, Found, List, Typed};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

const PLACE: &str = "https://raw.githubusercontent.com/elsell/openpianotuner/addresses";
/// Marks the requests for lists: this and the place of the state in `STATES`. Those of sync count from 1, and packs have 0.
const FIRST_ID: u64 = 1 << 40;
/// Suggestions shown at once.
const MOST: usize = 5;
const MINUTE: f64 = 60_000.0;
const DAY: f64 = 24.0 * 60.0 * MINUTE;
/// Houses are built and streets are named, so a list that is used and older than this is fetched again, though not over
/// mobile data, since nobody asked for it just then.
const OLD: f64 = 180.0 * DAY;
/// The longest wait for a list.
const PATIENCE: f64 = 5.0 * MINUTE;
/// The row that leads to the lists. The others are called by their place among the suggestions.
const LISTS: &str = "lists";

/// A state there is a list for.
#[derive(Deserialize)]
struct State {
    /// "NY", and its file is us-ny.
    id: String,
    /// The same in every language, like a town in an address.
    name: String,
    /// The size of its list.
    bytes: usize,
    /// Many of its houses are missing.
    #[serde(default)]
    some: bool,
}
static STATES: LazyLock<Vec<State>> = LazyLock::new(|| serde_json::from_str(include_str!("states.json")).expect("it is ours"));
impl State {
    fn file(&self) -> String {
        format!("us-{}", self.id.to_lowercase())
    }
    fn key(&self) -> String {
        format!("addresses/{}", self.file())
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// When it was fetched.
    at: f64,
}
struct Held {
    state: usize,
    at: f64,
    list: List,
}
/// Whose address is typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whose {
    #[default]
    Client,
    Own,
}
#[derive(Default)]
pub struct Addresses {
    held: Vec<Held>,
    /// The states asked for, and when.
    asked: Vec<(usize, f64)>,
    /// The state whose list didn't come.
    failed: Option<usize>,
    /// The states at the top: those kept here and those with addresses of this tuner's. They stay so while the lists are open, or a
    /// state would jump away from under the finger.
    top: Vec<usize>,
    /// What was typed last, where, and what fits.
    whose: Whose,
    typed: String,
    found: Vec<Found>,
}
impl Addresses {
    pub fn restore(&mut self, r: &mut Record) {
        let Some(state) = STATES.iter().position(|s| s.key() == r.key) else { return };
        let list = List::read(&STATES[state].id, std::mem::take(&mut r.blob));
        if let (Some(kept), Some(list)) = (read_record::<Kept>(&r.text), list) {
            self.held.push(Held { state, at: kept.at, list });
        }
    }
    fn holds(&self, state: usize) -> Option<&Held> {
        self.held.iter().find(|h| h.state == state)
    }
    fn asks_for(&self, state: usize) -> bool {
        self.asked.iter().any(|a| a.0 == state)
    }
    fn let_go(&mut self, state: usize, store: &mut Store) {
        self.held.retain(|h| h.state != state);
        store.delete_record(STATES[state].key());
    }
}

/// The ZIP code at the end of an address in the United States, and the state before it.
fn end_of(address: &str) -> Option<(usize, String)> {
    let words: Vec<&str> = address.split([' ', ',', '\n']).filter(|w| !w.is_empty()).collect();
    words.windows(2).rev().find_map(|w| {
        let code = w[1].get(..5).filter(|c| c.bytes().all(|b| b.is_ascii_digit()) && matches!(w[1].len(), 5 | 10))?;
        STATES.iter().position(|s| s.id.eq_ignore_ascii_case(w[0])).map(|s| (s, code.to_owned()))
    })
}

impl Core {
    /// Every address this tuner has written down says where they work.
    fn been_to(&self) -> Vec<(usize, String)> {
        let books = &self.store.books;
        let own = books.shop().address;
        let mut all: Vec<_> = books.clients.values().map(|c| c.address.as_str()).chain([own.as_str()]).filter_map(end_of).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    fn address(&self, whose: Whose) -> String {
        match whose {
            Whose::Client => self.client_on_form().address.clone(),
            Whose::Own => self.store.books.shop().address,
        }
    }
    fn set_address(&mut self, whose: Whose, value: String) {
        match whose {
            Whose::Client => self.client_set(|c| c.address = value),
            Whose::Own => self.shop_set(|s| s.address = value),
        }
        self.desk_changed();
    }

    pub(crate) fn address_typed(&mut self, whose: Whose, value: String) {
        (self.addresses.whose, self.addresses.typed) = (whose, value.clone());
        self.set_address(whose, value);
        self.find_addresses();
        let old: Vec<usize> = self.addresses.held.iter().filter(|h| self.now - h.at > OLD && self.sync.files.metered != Some(true)).map(|h| h.state).collect();
        for state in old {
            self.ask_for_list(state);
        }
    }
    fn find_addresses(&mut self) {
        let mut best = Best::new(MOST);
        if let Some(typed) = Typed::read(&self.addresses.typed) {
            let near: Vec<String> = self.been_to().into_iter().map(|b| b.1).collect();
            for held in &self.addresses.held {
                held.list.find(&typed, &near, &mut best);
            }
        }
        self.addresses.found = best.found;
        self.desk_changed();
    }
    pub(crate) fn address_pick(&mut self, whose: Whose, id: &str) {
        if id == LISTS {
            self.addresses.failed = None;
            self.addresses.top = self.addresses.held.iter().map(|h| h.state).chain(self.been_to().into_iter().map(|b| b.0)).collect();
            self.desk_changed();
            self.effects.push(Effect::Open(Screen::AddressLists));
        } else if let Some(found) = id.parse::<usize>().ok().and_then(|i| self.addresses.found.get(i)) {
            let whole = format!("{}\n{}", found.first, found.second);
            (self.addresses.typed, self.addresses.found) = Default::default();
            self.set_address(whose, whole);
        }
    }
    /// What fits under what is typed there now, and the way to the lists when that is what is missing.
    pub(crate) fn address_rows(&self, whose: Whose) -> Vec<Row> {
        let a = &self.addresses;
        if a.typed.trim().is_empty() || a.whose != whose || self.address(whose) != a.typed || a.typed.contains('\n') {
            return Vec::new();
        }
        let lead = |title, detail| vec![Row { id: LISTS.into(), title: self.word(title), detail: self.word(detail), tone: Tone::Accent, ..Row::default() }];
        if a.held.is_empty() {
            return match a.asked.first() {
                Some((state, _)) => lead(say::addresses_coming(&STATES[*state].name), say::addresses_type_on()),
                None => lead(say::addresses_offer(), say::addresses_offer_why()),
            };
        }
        if a.found.is_empty() && Typed::read(&a.typed).is_some() {
            return lead(say::addresses_none(), say::addresses_none_why());
        }
        a.found.iter().enumerate().map(|(i, f)| Row { id: i.to_string(), title: f.first.clone(), detail: f.second.clone(), ..Row::default() }).collect()
    }

    // ---- the lists ----

    /// Fetches a state's list, or lets go of it.
    pub(crate) fn address_list(&mut self, id: &str) {
        let Some(state) = STATES.iter().position(|s| s.id == id) else { return };
        if self.addresses.holds(state).is_some() {
            self.addresses.let_go(state, &mut self.store);
            self.find_addresses();
        } else {
            self.ask_for_list(state);
        }
        self.desk_changed();
    }
    fn ask_for_list(&mut self, state: usize) {
        if self.addresses.asks_for(state) {
            return;
        }
        self.addresses.asked.push((state, self.now));
        self.addresses.failed = None;
        self.effects.push(Effect::Fetch(Request { id: FIRST_ID + state as u64, method: "GET".into(), url: format!("{PLACE}/1/{}", STATES[state].file()), headers: Vec::new(), body: Vec::new() }));
    }
    /// Whether this was the answer to a question for a list.
    pub(crate) fn list_answered(&mut self, id: u64, status: Option<u16>, body: &[u8]) -> bool {
        let Some(state) = id.checked_sub(FIRST_ID).and_then(|n| usize::try_from(n).ok()) else { return false };
        // one that was given up on may still come
        let was_asked = self.addresses.asks_for(state);
        self.addresses.asked.retain(|a| a.0 != state);
        if !was_asked {
            return true;
        }
        match (status == Some(200)).then(|| List::read(&STATES[state].id, body.to_vec())).flatten() {
            Some(list) => {
                self.addresses.held.retain(|h| h.state != state);
                self.addresses.held.push(Held { state, at: self.now, list });
                self.store.save_record(STATES[state].key(), &Kept { at: self.now }, body.to_vec());
            }
            // an older one still serves
            None if self.addresses.holds(state).is_some() => {}
            None => self.addresses.failed = Some(state),
        }
        self.find_addresses();
        // nobody touched anything
        self.stale = true;
        true
    }
    pub(crate) fn addresses_tick(&mut self) {
        while let Some((state, _)) = self.addresses.asked.iter().copied().find(|a| !(0.0..PATIENCE).contains(&(self.now - a.1))) {
            self.list_answered(FIRST_ID + state as u64, None, &[]);
        }
    }
    pub(crate) fn view_address_lists(&self, s: &mut AreasState) {
        let a = &self.addresses;
        let mut order: Vec<usize> = (0..STATES.len()).collect();
        order.sort_by_key(|n| (!a.top.contains(n), &STATES[*n].name));
        s.list = order
            .into_iter()
            .map(|n| {
                let state = &STATES[n];
                let detail = if a.failed == Some(n) {
                    self.word(say::addresses_failed())
                } else if state.some {
                    self.word(say::addresses_some())
                } else {
                    String::new()
                };
                let trailing = if a.asks_for(n) { say::addresses_fetching() } else { crate::pianos::megabytes(state.bytes) };
                Row { id: state.id.clone(), title: state.name.clone(), detail, trailing: self.word(trailing), selected: a.holds(n).is_some(), ..Row::default() }
            })
            .collect();
    }
}
