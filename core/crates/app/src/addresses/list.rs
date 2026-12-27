//! One state's addresses in one small file, and finding in it what somebody is typing. tools/addresses/pack.py makes the files and
//! says how they are written.
//!
//! The file is read as it lies: unpacked it would take ten times the room. A name is looked for in all of it, which takes a few
//! milliseconds for the largest states.

use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// How streets are shortened, from the way the postal service does it. The tool that packs the lists uses the same.
#[derive(Deserialize)]
struct Short {
    ways: BTreeMap<String, Vec<String>>,
    sides: BTreeMap<String, Vec<String>>,
}
static SHORT: LazyLock<Short> = LazyLock::new(|| serde_json::from_str(include_str!("short.json")).expect("it is ours"));

/// What stands before a home's own number inside a house.
const UNITS: [&str; 6] = ["apt", "apartment", "unit", "ste", "suite", "rm"];

fn folded(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
fn is_side(word: &str) -> bool {
    SHORT.sides.keys().any(|s| s.eq_ignore_ascii_case(word))
}
/// "5th", which begins a street's name and is no house number.
fn is_ordinal(word: &str) -> bool {
    let end = word.trim_start_matches(|c: char| c.is_ascii_digit());
    end.len() < word.len() && ["st", "nd", "rd", "th"].iter().any(|e| end.eq_ignore_ascii_case(e))
}

/// An address on its way: "12a main st apt 4, roch".
#[derive(Debug, PartialEq)]
pub struct Typed {
    /// As it was typed, and the number it begins with.
    house: String,
    number: u32,
    /// "Apt 4".
    unit: String,
    words: Vec<Word>,
}
#[derive(Debug, PartialEq)]
struct Word {
    text: String,
    /// The short form when this is one written out, or begun: "st" for "stree" too.
    short: Vec<String>,
}
impl Typed {
    /// None when it is too little to look for, or isn't one line that begins with a house number.
    pub fn read(text: &str) -> Option<Typed> {
        let text = text.trim_start();
        if text.contains('\n') {
            return None;
        }
        let mut parts = text.split([' ', ',', '\t']).filter(|p| !p.is_empty());
        let house = parts.next().filter(|h| !is_ordinal(h))?;
        let digits = house.len() - house.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let number = house[..digits].parse().ok().filter(|n| *n > 0)?;
        let (mut words, mut unit) = (Vec::new(), String::new());
        while let Some(part) = parts.next() {
            let word = folded(part);
            let is_unit = !words.is_empty() && (part.starts_with('#') || UNITS.contains(&word.as_str()));
            if is_unit && unit.is_empty() {
                // "#4" is all of it, and "Apt" waits for what follows
                if part.starts_with('#') && part.len() > 1 {
                    unit = part.to_owned();
                } else {
                    let Some(which) = parts.next() else { break };
                    let (begin, rest) = part.split_at(part.chars().next().map_or(0, char::len_utf8));
                    unit = format!("{}{rest}{}{which}", begin.to_uppercase(), if part == "#" { "" } else { " " });
                }
            } else if !word.is_empty() {
                words.push(Word { short: Word::short(&word), text: word });
            }
        }
        let enough = words.first().is_some_and(|w| w.text.len() > 1 || words.len() > 1 || w.text.bytes().all(|b| b.is_ascii_digit()));
        enough.then(|| Typed { house: house.to_owned(), number, unit, words })
    }
}
impl Word {
    fn short(word: &str) -> Vec<String> {
        let all = SHORT.ways.iter().chain(&SHORT.sides);
        all.filter(|(short, longs)| short.eq_ignore_ascii_case(word) || word.len() > 1 && longs.iter().any(|l| l.starts_with(word))).map(|(short, _)| short.to_lowercase()).collect()
    }
    /// How well it fits a word of a name: 0 for the whole of it, 1 for its beginning.
    fn fits(&self, name: &str) -> Option<u8> {
        if name == self.text || self.short.iter().any(|s| s == name) {
            Some(0)
        } else {
            name.starts_with(&self.text).then_some(1)
        }
    }
}

struct Place {
    town: String,
    words: Vec<String>,
    /// Five digits, or empty.
    code: String,
}

/// A house that fits.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Less is better, one after the other: nobody knows of this number, but the street has lower and higher ones; the street's first
    /// word isn't the one typed; how far it is from where this tuner works; how much of the words is a guess; the length of the name.
    order: (bool, bool, u8, u8, usize),
    street: String,
    place: String,
    pub first: String,
    pub second: String,
}
impl Found {
    fn compare(&self, other: &Found) -> Ordering {
        self.order.cmp(&other.order).then_with(|| (&self.first, &self.second).cmp(&(&other.first, &other.second)))
    }
}
/// The best few, the best first.
pub struct Best {
    pub found: Vec<Found>,
    most: usize,
}
impl Best {
    pub fn new(most: usize) -> Best {
        Best { found: Vec::new(), most }
    }
    fn take(&mut self, one: Found) {
        // a town with two ZIP codes: where the house is known, the other one is a wrong guess
        let same = |f: &Found| f.street == one.street && f.place == one.place;
        if one.order.0 && self.found.iter().any(same) {
            return;
        }
        if !one.order.0 {
            self.found.retain(|f| !(f.order.0 && same(f)));
        }
        let at = self.found.partition_point(|f| f.compare(&one).is_le());
        if at < self.most {
            self.found.insert(at, one);
            self.found.truncate(self.most);
        }
    }
}

/// Reads on from a place in the file. None at its end, or where it makes no sense.
struct Reader<'a> {
    data: &'a [u8],
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (now, rest) = self.data.split_at_checked(n)?;
        self.data = rest;
        Some(now)
    }
    fn byte(&mut self) -> Option<usize> {
        self.bytes(1).map(|b| b[0].into())
    }
    fn number(&mut self) -> Option<usize> {
        let mut n = 0;
        for shift in (0..28).step_by(7) {
            let b = self.byte()?;
            n |= (b & 127) << shift;
            if b < 128 {
                return Some(n);
            }
        }
        None
    }
    fn piece(&mut self) -> Option<&'a [u8]> {
        let n = self.number()?;
        self.bytes(n)
    }
}

pub struct List {
    /// "NY".
    state: String,
    places: Vec<Place>,
    data: Vec<u8>,
    /// Where the streets begin, and how many there are.
    streets: (usize, usize),
}

impl List {
    /// None for a file that isn't one.
    pub fn read(state: &str, data: Vec<u8>) -> Option<List> {
        let mut r = Reader { data: data.strip_prefix(b"OTA1")? };
        let mut places = Vec::new();
        for _ in 0..r.number()? {
            let n = r.byte()?;
            let town = std::str::from_utf8(r.bytes(n)?).ok()?.to_owned();
            let code = r.number()?.checked_sub(1).map_or(String::new(), |c| format!("{c:05}"));
            places.push(Place { words: town.split(' ').map(folded).collect(), town, code });
        }
        let count = r.number()?;
        let streets = (data.len() - r.data.len(), count);
        let list = List { state: state.to_owned(), places, data, streets };
        // all of it, or none
        list.each_street(|_, _| {}).filter(|rest| *rest == 0).map(|_| list)
    }
    /// Says how many bytes were left after the last.
    fn each_street<'a>(&'a self, mut look: impl FnMut(&str, &'a [u8])) -> Option<usize> {
        let mut r = Reader { data: self.data.get(self.streets.0..)? };
        let mut name = Vec::new();
        for _ in 0..self.streets.1 {
            let same = r.byte()?;
            let n = r.byte()?;
            if same > name.len() {
                return None;
            }
            name.truncate(same);
            name.extend(r.bytes(n)?);
            look(std::str::from_utf8(&name).ok()?, r.piece()?);
        }
        Some(r.data.len())
    }

    /// `near` are the ZIP codes this tuner has been to.
    pub fn find(&self, typed: &Typed, near: &[String], best: &mut Best) {
        let Some(first) = typed.words.first() else { return };
        let mut words = Vec::new();
        // most names are passed by at a look at the letters their words begin with
        let begins: Vec<u8> = first.short.iter().chain([&first.text]).filter_map(|w| w.bytes().next()).collect();
        let is_ascii = begins.iter().all(u8::is_ascii);
        self.each_street(|name, places| {
            if is_ascii && !name.split(' ').any(|w| w.bytes().find(u8::is_ascii_alphanumeric).is_none_or(|b| begins.contains(&b.to_ascii_lowercase()))) {
                return;
            }
            words.clear();
            words.extend(name.split(' ').map(folded));
            // the words typed go to the street as far as they follow one another in its name, and the rest has to be about the town
            let Some(begin) = words.iter().position(|w| first.fits(w).is_some()) else { return };
            let is_first = begin == 0 || begin == 1 && is_side(&words[0]);
            let (mut at, mut taken, mut guess) = (begin, 0, begin as u8);
            for word in &typed.words {
                let Some(skipped) = words[at.min(words.len())..].iter().position(|w| word.fits(w).is_some()) else { break };
                guess += word.fits(&words[at + skipped]).unwrap_or(0) + 2 * skipped as u8;
                (at, taken) = (at + skipped + 1, taken + 1);
            }
            guess += words.len().saturating_sub(at) as u8;
            self.look_at(typed, near, (name, is_first, taken, guess), places, best);
        });
    }
    fn look_at(&self, typed: &Typed, near: &[String], (name, is_first, taken, guess): (&str, bool, usize, u8), places: &[u8], best: &mut Best) {
        let mut r = Reader { data: places };
        let mut at = 0;
        while let (Some(further), Some(numbers)) = (r.number(), r.piece()) {
            at += further;
            let Some(place) = self.places.get(at) else { return };
            // "10 Main R" may be Main Road, or Main Street in Rochester; "10 Lake" is no street in Lake Placid
            let Some(of_town) = (1..=taken).rev().map(|n| &typed.words[n..]).find(|w| self.is_in(w, place)) else { continue };
            let Some(is_known) = has(numbers, typed.number) else { continue };
            let distance = near.iter().map(|n| if *n == place.code { 0 } else { 4 - n.bytes().zip(place.code.bytes()).take_while(|(a, b)| a == b).count().min(3) as u8 }).min().unwrap_or(0);
            let unit = if typed.unit.is_empty() { String::new() } else { format!(" {}", typed.unit) };
            let state = [self.state.as_str(), &place.code].join(" ");
            best.take(Found {
                order: (!is_known, !is_first, distance, guess + of_town.len() as u8, name.len()),
                street: name.to_owned(),
                place: format!("{} {}", place.town, self.state),
                first: format!("{} {name}{unit}", typed.house),
                second: format!("{}, {}", place.town, state.trim_end()),
            });
        }
    }
    /// Whether these words are the town, the state and the ZIP code, as far as they go.
    fn is_in(&self, words: &[Word], place: &Place) -> bool {
        let mut town = place.words.iter();
        words.iter().all(|w| {
            town.as_slice().first().is_some_and(|t| t.starts_with(&w.text) || w.short.contains(t)) && town.next().is_some()
                || self.state.to_lowercase().starts_with(&w.text)
                || w.text.bytes().all(|b| b.is_ascii_digit()) && place.code.starts_with(&w.text)
        })
    }
}
/// Whether a house is among these numbers, or at least between two of them. None when it is outside.
fn has(numbers: &[u8], house: u32) -> Option<bool> {
    let (mut last, mut more, mut shift) = (0u32, 0u32, 0);
    let mut lower = false;
    for half in numbers.iter().flat_map(|b| [b & 15, b >> 4]) {
        if shift > 27 {
            return None;
        }
        more |= u32::from(half & 7) << shift;
        shift += 3;
        if half < 8 {
            last = last.saturating_add(more);
            (more, shift) = (0, 0);
            match last.cmp(&house) {
                Ordering::Less => lower = true,
                Ordering::Equal => return Some(true),
                Ordering::Greater => return lower.then_some(false),
            }
        }
    }
    None
}
