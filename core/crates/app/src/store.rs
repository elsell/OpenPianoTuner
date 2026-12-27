//! What is kept: pianos with their visits, strikes, the sound of each, and the settings.
//!
//! Each thing is one record with an id of its own and the time it last changed, so that two devices can be brought in step record
//! by record (sync.rs). What a strike measured never changes once its last look is done: a strike can only be filed under another
//! visit or deleted. What is deleted leaves its key behind, marked as deleted.

use crate::business::books::{Books, Photo, Thing};
use crate::export::base64;
use crate::curves::Table;
use crate::{Effect, Record};
use opentuner_dsp::{Key, StrikeReading};
use opentuner_tuning::{Partial, Plan, Reading, TopReading};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Version of the record format. Records of a newer version are left alone.
const VERSION: u32 = 1;
/// The records of the business came later. An app from before them leaves them on the server until it is updated.
const BOOKS_VERSION: u32 = 2;
/// Most strikes kept for one key in one visit, apart from those of a sweep.
const MOST_PER_KEY: usize = 8;

/// What a tuner's devices share: pianos, their visits, strikes, checks, locked curves, and how long each key took. Everything else
/// stays on this device: its settings, the sound of strikes and checks, recordings for training, and the sign-in.
const SHARED: [&str; 6] = ["piano", "visit", "strike", "check", "lock", "times"];
/// Whether a record with this key is shared. All of the business is (business/books.rs).
fn is_shared(key: &str) -> bool {
    key.split_once('/').is_some_and(|k| SHARED.contains(&k.0) || Books::has(k.0))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    #[default]
    Grand,
    Upright,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Piano {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// The lowest plain string, when the person knows it.
    pub plain_low: Option<u8>,
    /// Its own since pianos have settings of their own; `begin` gives them to the ones from before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aims: Option<Aims>,
    /// Its visits by the time they began, and the newest lock. Both are records of their own; old piano records still hold them.
    #[serde(skip_serializing)]
    pub visits: Vec<Visit>,
    #[serde(skip_serializing)]
    pub lock: Option<Lock>,
    /// The visit in which the person said that this is the right piano after all.
    pub known_in: String,
    /// Visits the person said belong here although their strings look like another piano's.
    pub known_visits: Vec<String>,
    /// 0 for the piano a new device starts with, until something is done with it.
    pub changed: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Visit {
    pub id: String,
    pub piano: String,
    pub began: f64,
    /// A client's self-check rather than a tuning.
    pub check: bool,
    /// While the curve isn't locked, targets come from the strikes up to this moment, so that they don't move under the pin.
    pub targets_from: f64,
    /// When the before and the after pass were last started over: older strikes of a pass don't count for its progress.
    pub before_from: f64,
    pub after_from: f64,
    /// The person chose to tune without a sweep.
    pub unswept: bool,
    pub changed: f64,
}

impl Piano {
    pub fn visit_by_id(&self, id: &str) -> Option<&Visit> {
        self.visits.iter().find(|v| v.id == id)
    }
}

/// What a piano says of its locked tuning curve.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Lock {
    pub id: String,
    pub at: f64,
    /// How many keys had been measured.
    pub keys: usize,
}

/// A curve as it was locked: the finished numbers, so that nothing struck, moved or deleted later moves the targets, and no later
/// version of the app works them out differently. They are whole numbers, in the steps of the proven maths.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Kept {
    pub piano: String,
    pub at: f64,
    /// How many keys had been measured.
    pub keys: usize,
    /// Stiffness of each string.
    pub stiffness: Vec<u64>,
    /// Every method's targets, in the order of their list. One that couldn't be worked out is empty.
    pub curves: Vec<Option<Vec<i64>>>,
    /// The lowest plain string, given or found.
    pub lowest_plain: Option<u8>,
    pub changed: f64,
}
impl Kept {
    pub fn new(plan: &Plan, lowest_plain: Option<Key>) -> Kept {
        Kept {
            stiffness: plan.b.to_vec(),
            curves: plan.curves.iter().map(|c| c.map(Vec::from)).collect(),
            lowest_plain: lowest_plain.map(|k| k.number() as u8),
            ..Kept::default()
        }
    }
    /// The same numbers for the maths; None for a damaged record.
    pub fn plan(&self) -> Option<Plan> {
        let mut plan = Plan { b: self.stiffness.as_slice().try_into().ok()?, curves: Default::default() };
        for (curve, saved) in plan.curves.iter_mut().zip(&self.curves) {
            *curve = saved.as_ref().map(|c| c.as_slice().try_into()).transpose().ok()?;
        }
        Some(plan)
    }
}

/// Which pass a strike belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pass {
    /// Struck while tuning.
    #[default]
    None,
    Before,
    After,
    Check,
}

/// The string as one strike showed it: its partials and the stiffness they give.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StringRecord {
    /// Nominal fundamental in Hz, and stiffness B with the uncertainty of its logarithm.
    pub fundamental: f64,
    pub b: f64,
    pub sigma: f64,
    /// How many partials it rests on.
    pub used: usize,
    /// Number, frequency in Hz, level in dB, and whether it counted.
    pub partials: Vec<(u32, f64, f64, bool)>,
    /// The longer look at the top octaves: stiffness and number of partials.
    pub top: Option<(f64, usize)>,
}
impl StringRecord {
    pub fn new(r: &Reading) -> StringRecord {
        let round = |v: f64, places: f64| (v * places).round() / places;
        StringRecord {
            fundamental: r.fundamental,
            b: r.inharmonicity,
            sigma: r.ln_sigma,
            used: r.used,
            partials: r.partials.iter().map(|p| (p.number, round(p.frequency, 1e4), round(p.level, 10.0), p.used)).collect(),
            top: r.top.map(|t| (t.inharmonicity, t.partials)),
        }
    }
    pub fn reading(&self, key: u8) -> Option<Reading> {
        Some(Reading {
            key: Key::new(i32::from(key))?,
            fundamental: self.fundamental,
            inharmonicity: self.b,
            ln_sigma: self.sigma,
            used: self.used,
            partials: self.partials.iter().map(|&(number, frequency, level, used)| Partial { number, frequency, level, used }).collect(),
            top: self.top.map(|(inharmonicity, partials)| TopReading { inharmonicity, partials }),
        })
    }
}

/// One strike, as numbers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Strike {
    pub id: String,
    pub visit: String,
    pub key: u8,
    pub at: f64,
    pub pass: Pass,
    /// The partial read, and where it was in Hz. Pitch and cents follow from these and the targets in force.
    pub partial: u8,
    pub frequency: f64,
    /// Uncertainty of the reading in cents.
    pub sigma: Option<f64>,
    /// Cents from the target at the time.
    pub cents: f64,
    /// How sure it was a strike of this key.
    pub sure: f64,
    /// Beating of the unison: depth in dB, beats a second (0 when none stands out), and seconds listened to.
    pub beat_depth: f64,
    pub beat_rate: f64,
    pub beat_seconds: f64,
    pub beat_share: f64,
    /// Cents between its strings where they were heard at different pitches, else 0.
    pub apart: f64,
    /// The pitches heard in it, as frequencies of the partial read: one for each string at a pitch of its own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub strings: Vec<f64>,
    /// Cents the worst of the strings muted for it was still off, else 0.
    pub waiting: f64,
    pub string: Option<StringRecord>,
    pub clip: Option<ClipInfo>,
    pub changed: f64,
    /// Its last look is done.
    #[serde(skip)]
    pub settled: bool,
}
impl Strike {
    pub fn is_clean(&self) -> bool {
        self.beat_depth < 1.5 && self.apart == 0.0 && self.waiting == 0.0
    }
    /// How far the key is from being done: its offset plus a share of the beating, and the strings that were muted.
    pub fn score(&self) -> f64 {
        self.cents.abs() + 1.5 * self.beat_depth + self.waiting
    }
    pub fn take(&mut self, r: &StrikeReading) {
        self.partial = r.partial as u8;
        self.frequency = r.partial_frequency;
        self.sigma = r.sigma;
        self.cents = r.cents;
    }
    pub fn take_unison(&mut self, r: &StrikeReading) {
        self.beat_depth = r.unison.depth;
        self.beat_rate = r.unison.rate;
        self.beat_seconds = r.unison.seconds;
        self.beat_share = r.unison.share;
        self.apart = crate::session::Unison::heard_apart(r);
        self.strings = crate::strings::heard(r);
    }
}

/// Two keys struck together, and how they beat.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Check {
    pub id: String,
    pub visit: String,
    pub lower: u8,
    pub upper: u8,
    pub interval: String,
    /// Beats a second the curve asked for, and those heard: 0 when none stood out.
    pub expected: f64,
    pub heard: f64,
    /// right, fast, slow or none.
    pub verdict: String,
    pub at: f64,
    pub clip: Option<ClipInfo>,
    pub changed: f64,
}

/// What the saved sound of a strike is like.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClipInfo {
    pub rate: f64,
    pub seconds: f64,
    pub peak: f64,
    /// Long enough, and neither clipped nor hardly audible.
    pub good: bool,
}

/// Readings of one visit in the order they came, for the time each key took: key, seconds since the first, tenths of a cent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TimeLog {
    pub began: f64,
    pub readings: Vec<(u8, f64, i32)>,
    pub changed: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub piano: String,
    /// What new pianos start with.
    #[serde(flatten)]
    pub usual: Aims,
    /// Only read: the fixed tables were a setting of their own before they joined `curve`.
    #[serde(skip_serializing)]
    targets: String,
    pub theme: String,
    /// Both are "auto" to go by the device and by the language.
    pub language: String,
    pub key_names: String,
    pub test_piano: bool,
    /// The way strikes were judged before the neural net. Not the `newDetector` of versions up to 0.7: that was off for everyone who
    /// never touched it, so it can't say who wanted it off.
    pub old_detector: bool,
    pub wave: String,
    /// The graph in front on Tune.
    pub graph: String,
    pub client_view: String,
    /// The readings of the sweep lie over the methods' curves.
    pub sweep_on_curves: bool,
    pub order: String,
    pub step: usize,
    /// This device says so on the day a client is due for a tuning.
    pub remind: bool,
    /// The newest version whose news were read.
    pub news: String,
    /// Marks ids made on this device.
    pub device: String,
    pub changed: f64,
}
impl Default for Settings {
    fn default() -> Self {
        let s = str::to_owned;
        Settings {
            piano: String::new(),
            usual: Aims::default(),
            targets: String::new(),
            theme: s("auto"),
            language: s("auto"),
            key_names: s("auto"),
            test_piano: true,
            old_detector: false,
            wave: s("trace"),
            graph: s("curve"),
            client_view: s("both"),
            sweep_on_curves: false,
            order: s("free"),
            step: 0,
            remind: false,
            news: String::new(),
            device: String::new(),
            changed: 0.0,
        }
    }
}
/// All that decides where a piano's keys should be, beside its strings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Aims {
    pub a4: f64,
    /// A method for the piano's own strings, or one of the fixed tables.
    pub curve: String,
    pub keyboard_fit: String,
    pub string_fit: String,
    pub temperament: String,
    pub raise: String,
    pub cap: String,
}
impl Default for Aims {
    fn default() -> Self {
        let s = str::to_owned;
        Aims { a4: 440.0, curve: s("blend"), keyboard_fit: s("rigaud"), string_fit: s("robust"), temperament: s("equal"), raise: s("off"), cap: s("usual") }
    }
}
impl Aims {
    /// The same for a piano that no pitch raise was picked for.
    fn without_raise(&self) -> Aims {
        let d = Aims::default();
        Aims { raise: d.raise, cap: d.cap, ..self.clone() }
    }
}
impl Settings {
    /// Settings of an earlier version, so that every target stays where it was. No temperament moved the tables then.
    fn up_to_date(mut self) -> Settings {
        let targets = std::mem::take(&mut self.targets);
        if Table::from_id(&targets).is_some() {
            (self.usual.curve, self.usual.temperament) = (targets, "equal".into());
        }
        self
    }
}

/// A record's text: the thing itself, with the format's version beside it.
#[derive(Serialize)]
struct Envelope<'a, T> {
    v: u32,
    #[serde(flatten)]
    thing: &'a T,
}
/// What every record has, and the two ways one names what it belongs to.
#[derive(Deserialize)]
struct Head {
    v: u32,
    #[serde(default)]
    deleted: bool,
    #[serde(default)]
    changed: f64,
    #[serde(default)]
    piano: String,
    #[serde(default)]
    visit: String,
}
/// What a deleted thing leaves behind.
#[derive(Serialize)]
struct Gone<'a> {
    id: &'a str,
    deleted: bool,
    changed: f64,
}
pub fn write(thing: &impl Serialize) -> String {
    serde_json::to_string(&Envelope { v: VERSION, thing }).expect("plain data")
}
pub fn write_book(thing: &impl Serialize) -> String {
    serde_json::to_string(&Envelope { v: BOOKS_VERSION, thing }).expect("plain data")
}
/// Whether only a newer version of the app can read a record.
pub fn is_newer(text: &str) -> bool {
    serde_json::from_str::<Head>(text).is_ok_and(|h| h.v > BOOKS_VERSION)
}
pub fn gone(id: &str, changed: f64) -> String {
    write(&Gone { id, deleted: true, changed })
}

/// In place of a record that isn't here any more, for `take_in`.
fn gone_text(id: &str) -> String {
    gone(id, 0.0)
}

/// Which of two versions of a record counts, on every device alike: a deletion always wins, then the newest edit. Should two edits
/// share a millisecond, their text decides, so that all devices still agree.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Version {
    pub deleted: bool,
    pub changed: f64,
    text: u64,
}
impl Version {
    fn of(text: &str) -> Option<Version> {
        let head: Head = serde_json::from_str(text).ok()?;
        let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        Some(Version { deleted: head.deleted, changed: head.changed, text: hash })
    }
}

/// A picture as other devices get it.
#[derive(Default, Serialize, Deserialize)]
struct Image {
    jpeg: String,
    changed: f64,
}
/// What is known of the sound of a strike. The sound itself lies beside it, or goes along as text to a piano's owner.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    pub rate: f64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sound: String,
    pub changed: f64,
}
fn unbase64(text: &str) -> Option<Vec<u8>> {
    let value = |b: u8| match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 2);
    for four in text.chunks(4) {
        let bits = four.iter().try_fold(0u32, |all, b| Some(all << 6 | u32::from(value(*b)?)))? << (6 * (4 - four.len()));
        out.extend(&bits.to_be_bytes()[1..four.len()]);
    }
    Some(out)
}

/// How the store notes what still has to be sent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Noting {
    /// Nobody ever signed in here.
    #[default]
    Nothing,
    /// All of it waits, after the first sign-in. Nothing is written down for each record.
    Everything,
    /// Each record that waits has a note of its own, so that a restart forgets none.
    Each,
}

fn read<T: DeserializeOwned>(text: &str) -> Option<T> {
    let head: Head = serde_json::from_str(text).ok()?;
    if head.v > BOOKS_VERSION || head.deleted { None } else { serde_json::from_str(text).ok() }
}

/// Sound as 16-bit samples, low byte first.
pub fn pack(samples: impl Iterator<Item = f32>) -> Vec<u8> {
    samples.flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()).collect()
}
pub fn unpack(bytes: &[u8]) -> impl Iterator<Item = f32> + '_ {
    bytes.as_chunks::<2>().0.iter().map(|b| f32::from(i16::from_le_bytes(*b)) / 32767.0)
}

/// One key's strikes in one visit.
#[derive(Clone, Debug, Default)]
pub struct KeyStrikes<'a> {
    /// All of them, oldest first.
    pub list: Vec<&'a Strike>,
    pub before: Option<&'a Strike>,
    pub after: Option<&'a Strike>,
}
impl<'a> KeyStrikes<'a> {
    /// The newest state of the key.
    pub fn best(&self) -> Option<&'a Strike> {
        self.after.or(self.before)
    }
}

#[derive(Default)]
pub struct Store {
    pub pianos: Vec<Piano>,
    pub settings: Settings,
    /// Every piano's strikes, oldest first.
    pub strikes: Vec<Strike>,
    /// Every piano's checks, oldest first.
    pub checks: Vec<Check>,
    clips: HashMap<String, Vec<u8>>,
    times: HashMap<String, TimeLog>,
    locks: HashMap<String, Kept>,
    /// Clients, service notes and the rest of the business.
    pub books: Books,
    /// Pianos that have no visit yet and visits whose piano isn't here yet: the rest may still arrive from another device.
    bare: Vec<Piano>,
    loose: Vec<Visit>,
    /// The version of every shared record.
    versions: HashMap<String, Version>,
    /// Keys of the shared records that wait to be sent, and when the last one was changed.
    pub unsent: BTreeSet<String>,
    pub noting: Noting,
    pub edited: f64,
    /// Goes up with every change to pianos or strikes, for whatever is worked out from them.
    pub revision: u64,
    outbox: Vec<Effect>,
    /// The picture the device was asked for, and the one it handed over.
    image_asked: Option<String>,
    image: Option<(String, Vec<u8>)>,
    /// What the first piano is called until the person names it.
    first_piano: String,
    made: u32,
    now: f64,
    bytes: usize,
}

impl Store {
    /// Takes in everything saved before.
    pub fn restore(&mut self, records: Vec<Record>) {
        for r in records {
            match r.key.split_once('/').unwrap_or((&r.key, "")) {
                ("settings", _) => self.settings = read::<Settings>(&r.text).unwrap_or_default().up_to_date(),
                ("unsent", key) => drop(self.unsent.insert(key.to_owned())),
                ("clip", id) if !r.blob.is_empty() => {
                    self.bytes += r.blob.len();
                    self.clips.insert(id.to_owned(), r.blob);
                }
                _ => self.take_in(&r.key, &r.text),
            }
        }
        self.gather();
    }
    /// Takes in a shared record in place of the one with the same key. `gather` has to follow.
    fn take_in(&mut self, key: &str, text: &str) {
        let Some((kind, id)) = key.split_once('/').filter(|_| is_shared(key)) else { return };
        let Some(version) = Version::of(text) else { return };
        let known = self.versions.insert(key.to_owned(), version).is_some();
        match kind {
            "piano" => {
                self.bare.retain(|p| p.id != id);
                self.bare.extend(read::<Piano>(text));
            }
            "visit" => {
                self.loose.retain(|v| v.id != id);
                self.loose.extend(read::<Visit>(text));
            }
            "strike" => {
                if known {
                    self.strikes.retain(|s| s.id != id);
                }
                self.strikes.extend(read::<Strike>(text).map(|s| Strike { settled: true, ..s }));
            }
            "check" => {
                if known {
                    self.checks.retain(|c| c.id != id);
                }
                self.checks.extend(read::<Check>(text));
            }
            "lock" => {
                self.locks.remove(id);
                self.locks.extend(read(text).map(|k| (id.to_owned(), k)));
            }
            "times" => {
                self.times.remove(id);
                self.times.extend(read(text).map(|t| (id.to_owned(), t)));
            }
            _ => self.books.take_in(kind, id, text),
        }
    }
    /// Takes every piano apart again, for `take_in`.
    fn scatter(&mut self) {
        self.bare.append(&mut self.pianos);
        self.loose.extend(self.bare.iter_mut().flat_map(|p| std::mem::take(&mut p.visits)));
    }
    /// Gives every piano its visits and its lock.
    fn gather(&mut self) {
        for p in &mut self.bare {
            // as they were saved before visits and locks had records of their own
            self.loose.extend(p.visits.drain(..).map(|v| Visit { piano: p.id.clone(), changed: v.changed.max(p.changed), ..v }));
            if let Some((l, kept)) = p.lock.take().and_then(|l| Some((self.locks.get_mut(&l.id)?, l))).filter(|(k, _)| k.piano.is_empty()) {
                (l.piano, l.at, l.keys) = (p.id.clone(), kept.at, kept.keys);
            }
        }
        self.loose.sort_by(|a, b| a.id.cmp(&b.id).then(b.changed.total_cmp(&a.changed)));
        self.loose.dedup_by(|a, b| a.id == b.id);
        self.loose.sort_by(|a, b| a.began.total_cmp(&b.began));
        for v in std::mem::take(&mut self.loose) {
            match self.bare.iter_mut().find(|p| p.id == v.piano) {
                Some(p) => p.visits.push(v),
                None => self.loose.push(v),
            }
        }
        for p in &mut self.bare {
            // a lock whose numbers are damaged holds nothing, so the app says that it isn't locked
            let locks = self.locks.iter().filter(|(_, k)| k.piano == p.id && k.plan().is_some());
            p.lock = locks.max_by(|a, b| a.1.at.total_cmp(&b.1.at).then(a.0.cmp(b.0))).map(|(id, k)| Lock { id: id.clone(), at: k.at, keys: k.keys });
        }
        let (whole, bare) = std::mem::take(&mut self.bare).into_iter().partition(|p| !p.visits.is_empty());
        (self.pianos, self.bare) = (whole, bare);
        self.strikes.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.checks.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.revision += 1;
    }
    /// Sets the clock, and makes the first piano when there is none. `mark` tells this device's ids from those of others.
    pub fn begin(&mut self, now: f64, mark: u64, first_piano: String) {
        self.first_piano = first_piano;
        self.set_now(now);
        if self.settings.device.is_empty() {
            self.settings.device = base36(mark % 1_679_616);
            self.save_settings();
        }
        self.renew();
        if self.pianos.is_empty() {
            // saved as it is, with no time of a change
            let id = self.make_piano(&self.first_piano.clone(), None);
            let p = self.pianos[0].clone();
            self.put(format!("piano/{id}"), &p, Vec::new());
            self.put(format!("visit/{}", p.visits[0].id), &p.visits[0], Vec::new());
            self.settings.piano = id;
            self.save_settings();
        }
        self.find_open();
        // pianos from before they had settings of their own keep what the app was set to, and the open one its pitch raise
        let without: Vec<String> = self.pianos.iter().filter(|p| p.aims.is_none()).map(|p| p.id.clone()).collect();
        if !without.is_empty() {
            for id in without {
                let aims = if id == self.settings.piano { self.settings.usual.clone() } else { self.settings.usual.without_raise() };
                self.change_piano(&id, |p| p.aims = Some(aims));
            }
            self.settings.usual = self.settings.usual.without_raise();
            self.save_settings();
        }
    }
    /// Writes visits and locks that were saved inside their piano as records of their own.
    fn renew(&mut self) {
        for p in self.pianos.clone() {
            let old: Vec<&Visit> = p.visits.iter().filter(|v| !self.versions.contains_key(&format!("visit/{}", v.id))).collect();
            if old.is_empty() {
                continue;
            }
            if let Some((id, kept)) = p.lock.as_ref().and_then(|l| Some((&l.id, self.locks.get(&l.id)?.clone()))) {
                self.put(format!("lock/{id}"), &kept, Vec::new());
            }
            for v in old {
                self.put(format!("visit/{}", v.id), v, Vec::new());
            }
            self.put(format!("piano/{}", p.id), &p, Vec::new());
        }
    }
    /// Opens the piano used last when the open one isn't there.
    fn find_open(&mut self) {
        if self.piano_by_id(&self.settings.piano).is_none() {
            let newest = self.pianos.iter().zip(self.used()).max_by(|a, b| a.1.0.total_cmp(&b.1.0));
            self.settings.piano = newest.map_or(String::new(), |(p, _)| p.id.clone());
        }
    }
    /// For every piano, when it was last struck or its last visit began, and how many strikes it has.
    pub fn used(&self) -> Vec<(f64, usize)> {
        let mut struck: HashMap<&str, (f64, usize)> = HashMap::new();
        for s in &self.strikes {
            let (last, count) = struck.entry(&s.visit).or_default();
            (*last, *count) = (last.max(s.at), *count + 1);
        }
        let of = |v: &Visit| struck.get(v.id.as_str()).map_or((v.began, 0), |s| (s.0.max(v.began), s.1));
        self.pianos.iter().map(|p| p.visits.iter().map(of).fold((0f64, 0), |a, b| (a.0.max(b.0), a.1 + b.1))).collect()
    }
    pub fn set_now(&mut self, now: f64) {
        self.now = now.round();
    }
    pub fn new_id(&mut self) -> String {
        self.made += 1;
        format!("{}{}{}", base36(self.now as u64), base36(u64::from(self.made % 46_656)), self.settings.device)
    }
    pub fn take_outbox(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.outbox)
    }

    fn put(&mut self, key: String, thing: &impl Serialize, blob: Vec<u8>) {
        let is_book = key.split_once('/').is_some_and(|k| Books::has(k.0));
        let text = if is_book { write_book(thing) } else { write(thing) };
        if is_shared(&key) {
            let version = Version::of(&text).expect("just written");
            self.versions.insert(key.clone(), version);
            if version.changed > 0.0 {
                self.wait_to_send(&key);
            }
        }
        self.outbox.push(Effect::Save(Record { key, text, blob }));
    }
    /// Leaves a mark that a thing is deleted.
    fn bury(&mut self, key: String) {
        let changed = self.stamp(&key);
        let id = key.split_once('/').map_or(String::new(), |k| k.1.to_owned());
        self.put(key, &Gone { id: &id, deleted: true, changed }, Vec::new());
    }
    /// The time of an edit made now. It is always later than the version it replaces, even when that came from a device whose clock
    /// is ahead.
    fn stamp(&self, key: &str) -> f64 {
        self.versions.get(key).map_or(self.now, |v| self.now.max(v.changed + 1.0))
    }
    pub fn save_settings(&mut self) {
        self.settings.changed = self.now;
        let settings = self.settings.clone();
        self.put("settings".into(), &settings, Vec::new());
    }
    /// Changes a piano, and saves what of it and its visits is different then.
    pub fn change_piano(&mut self, id: &str, change: impl FnOnce(&mut Piano)) {
        let Some(at) = self.pianos.iter().position(|p| p.id == id) else { return };
        let old = self.pianos[at].clone();
        change(&mut self.pianos[at]);
        self.revision += 1;
        let mut p = self.pianos[at].clone();
        let itself = |p: &Piano| Piano { visits: Vec::new(), lock: None, ..p.clone() };
        if old.changed == 0.0 || itself(&p) != itself(&old) {
            p.changed = self.stamp(&format!("piano/{id}"));
            self.put(format!("piano/{id}"), &p, Vec::new());
        }
        for v in &mut p.visits {
            id.clone_into(&mut v.piano);
            if v.changed == 0.0 || !old.visits.contains(v) {
                v.changed = self.stamp(&format!("visit/{}", v.id));
                self.put(format!("visit/{}", v.id), v, Vec::new());
            }
        }
        self.pianos[at] = p;
        for v in old.visits {
            if !self.pianos.iter().any(|p| p.visits.iter().any(|w| w.id == v.id)) {
                self.bury(format!("visit/{}", v.id));
            }
        }
    }
    pub fn change_this_piano(&mut self, change: impl FnOnce(&mut Piano)) {
        let id = self.piano().id.clone();
        self.change_piano(&id, change);
    }
    pub fn new_visit(&mut self, check: bool) -> Visit {
        Visit { id: self.new_id(), began: self.now, check, targets_from: self.now, ..Visit::default() }
    }
    fn make_piano(&mut self, name: &str, plain_low: Option<u8>) -> String {
        let (id, visit) = (self.new_id(), self.new_visit(false));
        let aims = Some(self.settings.usual.clone());
        self.pianos.push(Piano { id: id.clone(), name: name.to_owned(), plain_low, aims, visits: vec![Visit { piano: id.clone(), ..visit }], ..Piano::default() });
        id
    }
    pub fn add_piano(&mut self, name: &str, plain_low: Option<u8>) -> String {
        let id = self.make_piano(name, plain_low);
        self.change_piano(&id, |_| {});
        id
    }

    /// Nobody did anything here yet.
    pub fn is_blank(&self) -> bool {
        self.pianos.len() == 1 && self.pianos[0].changed == 0.0 && self.strikes.is_empty() && self.books.is_empty()
    }
    /// Names the piano this device starts with. That is no edit: it still gives way to the first one of the person's own.
    pub fn name_first(&mut self, name: String) {
        self.first_piano.clone_from(&name);
        self.pianos[0].name = name;
        let p = self.pianos[0].clone();
        self.put(format!("piano/{}", p.id), &p, Vec::new());
    }
    pub fn has_visit(&self, id: &str) -> bool {
        self.pianos.iter().any(|p| p.visit_by_id(id).is_some())
    }

    // ---- an owner's copy of what their tuner shares ----

    /// Puts records in place of those with the same keys, whatever their versions, and lets go of others. The tuner's app decides what
    /// an owner has of them, so nothing here is weighed against it.
    pub fn mirror(&mut self, records: Vec<(String, String)>, gone: Vec<String>) {
        self.scatter();
        for key in gone {
            let id = key.split_once('/').map_or("", |k| k.1).to_owned();
            if key.starts_with("clip/") {
                self.forget_clip(&id);
                continue;
            }
            self.take_in(&key, &gone_text(&id));
            self.versions.remove(&key);
            self.outbox.push(Effect::Delete { key });
        }
        for (key, text) in records {
            let (kind, id) = key.split_once('/').map_or(("", String::new()), |k| (k.0, k.1.to_owned()));
            match kind {
                "image" => {
                    if let Some(jpeg) = read::<Image>(&text).and_then(|i| unbase64(&i.jpeg)) {
                        self.outbox.push(Effect::Save(Record { key, text: String::new(), blob: jpeg }));
                    }
                }
                "clip" => {
                    if let Some(sound) = read::<Sound>(&text).and_then(|s| Some((s.rate, unbase64(&s.sound)?))).filter(|s| !s.1.is_empty()) {
                        self.forget_clip(&id);
                        self.bytes += sound.1.len();
                        self.clips.insert(id, sound.1.clone());
                        self.put(key, &Sound { rate: sound.0, ..Sound::default() }, sound.1);
                    }
                }
                _ if is_shared(&key) => {
                    // the owner's own check comes back without its sound, which never left
                    let own = self.strike(&id).filter(|_| kind == "strike" && self.clips.contains_key(&id)).and_then(|s| s.clip.clone());
                    let text = match (own, read::<Strike>(&text).filter(|_| kind == "strike")) {
                        (Some(clip), Some(s)) => write(&Strike { clip: Some(clip), ..s }),
                        _ => text,
                    };
                    self.take_in(&key, &text);
                    self.outbox.push(Effect::Save(Record { key, text, blob: Vec::new() }));
                }
                _ => {}
            }
        }
        self.gather();
        if self.pianos.is_empty() {
            self.make_piano(&self.first_piano.clone(), None);
        }
        self.books.revision += 1;
        let open = self.settings.piano.clone();
        self.find_open();
        if self.settings.piano != open {
            self.save_settings();
        }
    }
    /// The piano a device started with gives way to another, which gets the checks made on it.
    pub fn give_way(&mut self, from: &str, to: &str) {
        let Some(at) = self.pianos.iter().position(|p| p.id == from) else { return };
        let old = self.pianos.remove(at);
        let mut keys = vec![format!("piano/{from}")];
        let (checks, rest): (Vec<Visit>, Vec<Visit>) = old.visits.into_iter().partition(|v| v.check);
        keys.extend(rest.iter().map(|v| format!("visit/{}", v.id)));
        for key in keys {
            self.versions.remove(&key);
            self.outbox.push(Effect::Delete { key });
        }
        self.change_piano(to, |p| {
            p.visits.extend(checks);
            p.visits.sort_by(|a, b| a.began.total_cmp(&b.began));
        });
        self.find_open();
        self.save_settings();
        self.revision += 1;
    }

    // ---- the business ----

    pub fn get<T: Thing>(&self, id: &str) -> Option<&T> {
        T::all(&self.books).get(id)
    }
    /// Changes a record of the business, or makes it when there is none yet, and saves it if it is different then.
    pub fn change<T: Thing>(&mut self, id: &str, change: impl FnOnce(&mut T)) -> bool {
        let old = self.get::<T>(id);
        let mut new = old.cloned().unwrap_or_default();
        change(&mut new);
        if old == Some(&new) {
            return false;
        }
        let key = format!("{}/{id}", T::KIND);
        *new.changed() = self.stamp(&key);
        self.put(key, &new, Vec::new());
        T::all_mut(&mut self.books).insert(id.to_owned(), new);
        self.books.revision += 1;
        true
    }
    pub fn remove<T: Thing>(&mut self, id: &str) {
        if T::all_mut(&mut self.books).remove(id).is_some() {
            self.bury(format!("{}/{id}", T::KIND));
            self.books.revision += 1;
        }
    }
    /// Lets go of the newest visit of the open piano when nothing was done at it, and there is another to go back to.
    pub fn drop_empty_visit(&mut self) -> bool {
        let (piano, visit) = (self.piano(), self.visit());
        let is_empty = self.in_visit(&visit.id).next().is_none() && !self.times.contains_key(&visit.id) && self.books.is_untouched(&visit.id);
        if !is_empty || piano.visits.iter().filter(|v| !v.check).count() < 2 {
            return false;
        }
        let id = visit.id.clone();
        self.change_this_piano(|p| p.visits.retain(|v| v.id != id));
        true
    }

    // ---- pictures of photos: kept by the device, sent and read one at a time ----

    pub fn keep_image(&mut self, id: &str, jpeg: Vec<u8>) {
        let key = format!("image/{id}");
        self.wait_to_send(&key);
        self.outbox.push(Effect::Save(Record { key, text: String::new(), blob: jpeg }));
    }
    /// Lets go of a photo and its picture.
    pub fn remove_photo(&mut self, id: &str) {
        self.remove::<Photo>(id);
        self.forget_image(id);
    }
    fn forget_image(&mut self, id: &str) {
        let key = format!("image/{id}");
        self.is_sent(&key);
        self.outbox.push(Effect::Delete { key });
    }
    /// The device handed over a picture, or has none.
    pub fn image_loaded(&mut self, key: &str, jpeg: Option<Vec<u8>>) {
        if self.image_asked.take_if(|k| k == key).is_none() {
            return;
        }
        match jpeg.filter(|j| !j.is_empty()) {
            Some(jpeg) => self.image = Some((key.to_owned(), jpeg)),
            None => self.is_sent(key), // it is on the device it was taken with
        }
    }
    /// A picture on its way to other devices. None while the device is still asked for it.
    pub fn image_text(&mut self, key: &str, changed: f64) -> Option<String> {
        if let Some((_, jpeg)) = self.image.take_if(|i| i.0 == key) {
            return Some(write_book(&Image { jpeg: base64(&jpeg), changed }));
        }
        if self.image_asked.as_deref() != Some(key) {
            self.image_asked = Some(key.to_owned());
            self.outbox.push(Effect::Load { key: key.to_owned() });
        }
        None
    }
    /// Whether something waits for a picture the device was asked for.
    pub fn waits_for_image(&self) -> bool {
        self.image_asked.is_some()
    }

    // ---- what other devices get, and what comes from them ----

    fn wait_to_send(&mut self, key: &str) {
        self.edited = self.now;
        if self.noting != Noting::Nothing && self.unsent.insert(key.to_owned()) && self.noting == Noting::Each {
            self.outbox.push(Effect::Save(Record { key: format!("unsent/{key}"), ..Record::default() }));
        }
    }
    /// The server has the version that is here now.
    pub fn is_sent(&mut self, key: &str) {
        if self.unsent.remove(key) && self.noting == Noting::Each {
            self.outbox.push(Effect::Delete { key: format!("unsent/{key}") });
        }
    }
    /// All that is here waits to be sent, but for a piano nobody has touched.
    pub fn send_everything(&mut self) {
        for key in std::mem::take(&mut self.unsent) {
            self.outbox.push(Effect::Delete { key: format!("unsent/{key}") });
        }
        self.noting = Noting::Everything;
        self.unsent = self.versions.iter().filter(|(_, v)| v.changed > 0.0).map(|(k, _)| k.clone()).collect();
        self.unsent.extend(self.books.photos.keys().map(|id| format!("image/{id}")));
    }
    /// From now on, each record that waits has its own note.
    pub fn note_each(&mut self) {
        self.noting = Noting::Each;
        self.outbox.extend(self.unsent.iter().map(|key| Effect::Save(Record { key: format!("unsent/{key}"), ..Record::default() })));
    }
    pub fn version(&self, key: &str) -> Option<Version> {
        // a picture never changes, so it is as old as its photo
        if let Some(id) = key.strip_prefix("image/") {
            return self.books.photos.get(id).map(|p| Version { changed: p.at, ..Version::default() });
        }
        self.versions.get(key).copied()
    }
    /// A shared record as it is now. None for one that only a newer app can read.
    /// For a picture, also None until the device has handed it over.
    pub fn text(&mut self, key: &str) -> Option<String> {
        let (kind, id) = key.split_once('/')?;
        let version = self.version(key)?;
        if version.deleted {
            return Some(gone(id, version.changed));
        }
        match kind {
            "image" => self.image_text(key, version.changed),
            "piano" => self.pianos.iter().chain(&self.bare).find(|p| p.id == id).map(write),
            "visit" => self.pianos.iter().flat_map(|p| &p.visits).chain(&self.loose).find(|v| v.id == id).map(write),
            "strike" => self.strike(id).map(write),
            "check" => self.checks.iter().find(|c| c.id == id).map(write),
            "lock" => self.locks.get(id).map(write),
            "times" => self.times.get(id).map(write),
            _ => self.books.text(kind, id),
        }
    }
    /// Whether a record belongs to the piano that is open.
    pub fn is_open(&self, key: &str, text: &str) -> bool {
        let Ok(head) = serde_json::from_str::<Head>(text) else { return false };
        let id = key.split_once('/').map_or("", |k| k.1);
        let p = self.piano();
        let visit = |id: &str| p.visits.iter().any(|v| v.id == id);
        p.id == id || p.id == head.piano || visit(id) || visit(&head.visit) || p.lock.as_ref().is_some_and(|l| l.id == id) || self.versions.contains_key(key) && self.strike(id).is_some_and(|s| visit(&s.visit))
    }
    /// Takes in records from another device, each where it counts more than the version here.
    pub fn arrive(&mut self, records: Vec<(String, String)>) {
        self.scatter();
        for (key, text) in records {
            if let Some(id) = key.strip_prefix("image/") {
                let is_deleted = self.version(&format!("photo/{id}")).is_some_and(|v| v.deleted);
                if let Some(jpeg) = read::<Image>(&text).and_then(|i| unbase64(&i.jpeg)).filter(|_| !is_deleted) {
                    self.outbox.push(Effect::Save(Record { key, text: String::new(), blob: jpeg }));
                }
                continue;
            }
            let Some(new) = Version::of(&text).filter(|_| is_shared(&key)) else { continue };
            match self.version(&key) {
                Some(here) if here >= new => {}
                _ => {
                    self.take_in(&key, &text);
                    if let Some(id) = key.strip_prefix("strike/").filter(|_| new.deleted) {
                        self.forget_clip(id);
                    }
                    if let Some(id) = key.strip_prefix("photo/").filter(|_| new.deleted) {
                        self.forget_image(id);
                    }
                    self.outbox.push(Effect::Save(Record { key, text, blob: Vec::new() }));
                }
            }
        }
        self.gather();
        // the untouched piano this device started with gives way to the tuner's own
        let open = self.pianos.iter().position(|p| p.id == self.settings.piano && p.changed == 0.0 && self.strikes_of(p).next().is_none());
        if let Some(at) = open.filter(|_| self.pianos.len() > 1) {
            let p = self.pianos.remove(at);
            let keys = p.visits.iter().map(|v| format!("visit/{}", v.id)).chain([format!("piano/{}", p.id)]);
            for key in keys {
                self.versions.remove(&key);
                self.outbox.push(Effect::Delete { key });
            }
        }
        let open = self.settings.piano.clone();
        if self.pianos.is_empty() {
            self.make_piano(&self.first_piano.clone(), None);
        }
        self.find_open();
        if self.settings.piano != open {
            self.save_settings();
        }
    }
    fn forget_clip(&mut self, id: &str) {
        if let Some(clip) = self.clips.remove(id) {
            self.bytes -= clip.len();
            self.outbox.push(Effect::Delete { key: format!("clip/{id}") });
        }
    }

    pub fn piano_by_id(&self, id: &str) -> Option<&Piano> {
        self.pianos.iter().find(|p| p.id == id)
    }
    /// The open piano. There always is one once `begin` ran.
    pub fn piano(&self) -> &Piano {
        self.piano_by_id(&self.settings.piano).unwrap_or(&self.pianos[0])
    }
    /// What the open piano is set to.
    pub fn aims(&self) -> &Aims {
        self.piano().aims.as_ref().unwrap_or(&self.settings.usual)
    }
    /// The visit being worked on: the latest that isn't a client's check.
    pub fn visit(&self) -> &Visit {
        let visits = &self.piano().visits;
        visits.iter().rfind(|v| !v.check).unwrap_or(&visits[visits.len() - 1])
    }

    pub fn strikes_of(&self, piano: &Piano) -> impl Iterator<Item = &Strike> {
        let visits: Vec<&str> = piano.visits.iter().map(|v| v.id.as_str()).collect();
        self.strikes.iter().filter(move |s| visits.contains(&s.visit.as_str()))
    }
    pub fn in_visit<'a>(&'a self, visit: &'a str) -> impl Iterator<Item = &'a Strike> {
        self.strikes.iter().filter(move |s| s.visit == visit)
    }
    pub fn strike(&self, id: &str) -> Option<&Strike> {
        self.strikes.iter().rfind(|s| s.id == id)
    }
    /// Before and after of every key struck in a visit. A sweep's strike wins; without one, before is the first strike and after
    /// the best later one.
    pub fn by_key(&self, visit: &str) -> BTreeMap<u8, KeyStrikes<'_>> {
        let mut keys: BTreeMap<u8, KeyStrikes> = BTreeMap::new();
        for s in self.strikes.iter().filter(|s| s.visit == visit) {
            keys.entry(s.key).or_default().list.push(s);
        }
        for k in keys.values_mut() {
            let clearest = |s: &&&Strike| (s.string.as_ref().map_or(0, |b| b.used), (s.sure * 1e6) as i64, (-s.beat_depth * 1e6) as i64);
            let free: Vec<&Strike> = k.list.iter().copied().filter(|s| s.pass == Pass::None).collect();
            k.before = k.list.iter().filter(|s| s.pass == Pass::Before).max_by_key(clearest).copied().or(free.first().copied());
            k.after = k.list.iter().rfind(|s| s.pass == Pass::After).copied();
            if k.after.is_none() {
                let began = k.before.map_or(f64::INFINITY, |b| b.at);
                k.after = free.into_iter().filter(|s| s.at > began).min_by(|a, b| a.score().total_cmp(&b.score()));
            }
            if k.before.is_none() && k.after.is_none() {
                k.before = k.list.last().copied();
            }
        }
        keys
    }

    /// Keeps a strike. It is written down once its last look is done.
    pub fn add_strike(&mut self, strike: Strike, clip: Vec<u8>) {
        let id = strike.id.clone();
        self.bytes += clip.len();
        self.clips.insert(id.clone(), clip);
        let at = self.strikes.partition_point(|s| s.at <= strike.at);
        self.strikes.insert(at, strike);
        self.revision += 1;
        if self.strikes[at].settled {
            self.settle(&id);
        }
    }
    pub fn change_unsettled(&mut self, id: &str, clip: Option<Vec<u8>>, change: impl FnOnce(&mut Strike)) {
        let Some(s) = self.strikes.iter_mut().rfind(|s| s.id == id && !s.settled) else { return };
        change(s);
        if let Some(clip) = clip {
            self.bytes += clip.len();
            self.bytes -= self.clips.insert(id.to_owned(), clip).map_or(0, |old| old.len());
        }
        self.revision += 1;
    }
    /// Writes a strike down for good, and lets go of the least useful one when its key has too many.
    pub fn settle(&mut self, id: &str) {
        let now = self.stamp(&format!("strike/{id}"));
        let Some(s) = self.strikes.iter_mut().rfind(|s| s.id == id) else { return };
        s.settled = true;
        s.changed = now;
        let s = s.clone();
        self.put(format!("strike/{id}"), &s, Vec::new());
        self.save_clip(id, s.clip.as_ref());
        // the piano a device starts with is the tuner's own from its first strike
        self.change_this_piano(|_| {});
        self.thin_out(s.key, &s.visit);
    }
    fn save_clip(&mut self, id: &str, info: Option<&ClipInfo>) {
        if let Some(clip) = self.clips.get(id).cloned() {
            self.put(format!("clip/{id}"), &Sound { rate: info.map_or(0.0, |c| c.rate), changed: self.now, ..Sound::default() }, clip);
        }
    }
    /// Keeps a check with its sound. Of the same two keys in one visit only the newest sound stays.
    pub fn add_check(&mut self, check: Check, clip: Vec<u8>) {
        let older: Vec<String> = self.checks.iter().filter(|c| c.visit == check.visit && (c.lower, c.upper) == (check.lower, check.upper)).map(|c| c.id.clone()).collect();
        for id in older {
            self.forget_clip(&id);
        }
        let check = Check { changed: self.now, ..check };
        self.put(format!("check/{}", check.id), &check, Vec::new());
        self.bytes += clip.len();
        self.clips.insert(check.id.clone(), clip);
        self.save_clip(&check.id, check.clip.as_ref());
        self.checks.push(check);
        self.change_this_piano(|_| {});
        self.revision += 1;
    }
    pub fn checks_in<'a>(&'a self, visit: &'a str) -> impl DoubleEndedIterator<Item = &'a Check> {
        self.checks.iter().filter(move |c| c.visit == visit)
    }
    /// Strikes whose last look never came are kept as they are.
    pub fn settle_old(&mut self) {
        let waiting: Vec<String> = self.strikes.iter().rev().take(20).filter(|s| !s.settled && self.now - s.at > 6000.0).map(|s| s.id.clone()).collect();
        for id in waiting {
            self.settle(&id);
        }
    }
    fn thin_out(&mut self, key: u8, visit: &str) {
        loop {
            let list: Vec<&Strike> = self.strikes.iter().filter(|s| s.visit == visit && s.key == key && s.pass == Pass::None && s.settled).collect();
            if list.len() <= MOST_PER_KEY {
                return;
            }
            // the first and the best always stay
            let best = list.iter().min_by(|a, b| a.score().total_cmp(&b.score())).map(|s| s.id.clone());
            let worst = list[1..].iter().filter(|s| Some(&s.id) != best.as_ref()).max_by(|a, b| a.score().total_cmp(&b.score()));
            let Some(id) = worst.map(|s| s.id.clone()) else { return };
            self.delete_strike(&id);
        }
    }
    pub fn delete_strike(&mut self, id: &str) {
        let Some(at) = self.strikes.iter().rposition(|s| s.id == id) else { return };
        let strike = self.strikes.remove(at);
        self.revision += 1;
        if strike.settled {
            self.forget_clip(id);
            self.bury(format!("strike/{id}"));
        } else {
            self.bytes -= self.clips.remove(id).map_or(0, |c| c.len());
        }
    }
    /// Files strikes under another visit.
    pub fn refile(&mut self, ids: &[String], visit: &str) {
        for id in ids {
            let now = self.stamp(&format!("strike/{id}"));
            let Some(s) = self.strikes.iter_mut().find(|s| s.id == *id) else { continue };
            s.visit = visit.to_owned();
            s.changed = now;
            let s = s.clone();
            self.put(format!("strike/{id}"), &s, Vec::new());
        }
        self.revision += 1;
    }

    /// The saved sound of a strike or a check, and its sample rate.
    pub fn clip(&self, id: &str) -> Option<(Vec<f32>, f64)> {
        let check = || self.checks.iter().find(|c| c.id == id)?.clip.as_ref();
        let rate = self.strike(id).map_or_else(check, |s| s.clip.as_ref())?.rate;
        Some((unpack(self.clips.get(id)?).collect(), rate))
    }
    pub fn clip_bytes(&self, id: &str) -> Option<&[u8]> {
        self.clips.get(id).map(Vec::as_slice)
    }
    pub fn kept(&self, lock: &str) -> Option<&Kept> {
        self.locks.get(lock)
    }
    /// Locks the open piano's curve on these numbers.
    pub fn lock(&mut self, kept: Kept, keys: usize) {
        let id = self.new_id();
        let kept = Kept { piano: self.piano().id.clone(), at: self.now, keys, changed: self.now, ..kept };
        self.put(format!("lock/{id}"), &kept, Vec::new());
        self.locks.insert(id.clone(), kept);
        let at = self.now;
        self.change_this_piano(|p| p.lock = Some(Lock { id, at, keys }));
    }
    /// Lets the targets follow the strikes made so far.
    pub fn unlock(&mut self) {
        let (now, visit, piano) = (self.now, self.visit().id.clone(), self.piano().id.clone());
        // two devices can each have locked it
        let locks: Vec<String> = self.locks.iter().filter(|(_, k)| k.piano == piano).map(|(id, _)| id.clone()).collect();
        if locks.is_empty() {
            return;
        }
        for id in locks {
            self.locks.remove(&id);
            self.bury(format!("lock/{id}"));
        }
        self.change_this_piano(|p| {
            p.lock = None;
            for v in p.visits.iter_mut().filter(|v| v.id == visit) {
                v.targets_from = now;
            }
        });
    }
    pub fn time_log(&self, visit: &str) -> Option<&TimeLog> {
        self.times.get(visit)
    }
    pub fn change_time_log(&mut self, visit: &str) -> &mut TimeLog {
        self.times.entry(visit.to_owned()).or_default()
    }
    pub fn save_time_log(&mut self, visit: &str) {
        let now = self.stamp(&format!("times/{visit}"));
        let Some(log) = self.times.get_mut(visit) else { return };
        log.changed = now;
        let log = log.clone();
        self.put(format!("times/{visit}"), &log, Vec::new());
    }
    /// Keeps something only this device may know, or lets go of it.
    pub fn keep_secret(&mut self, key: &str, text: Option<String>) {
        let key = key.to_owned();
        self.outbox.push(text.map_or(Effect::DeleteSecret { key: key.clone() }, |text| Effect::SaveSecret { key, text }));
    }
    /// Lets go of a record of another part of the app.
    pub fn delete_record(&mut self, key: String) {
        self.outbox.push(Effect::Delete { key });
    }
    /// Keeps a record of another part of the app, like a recording session.
    pub fn save_record(&mut self, key: String, thing: &impl Serialize, blob: Vec<u8>) {
        self.put(key, thing, blob);
    }
    pub fn sound_bytes(&self) -> usize {
        self.bytes
    }
}

fn base36(mut n: u64) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    digits.reverse();
    String::from_utf8(digits).expect("ascii")
}
pub fn read_record<T: DeserializeOwned>(text: &str) -> Option<T> {
    read(text)
}
