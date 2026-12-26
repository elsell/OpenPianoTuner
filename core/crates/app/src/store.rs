//! What is kept: pianos with their visits, strikes, the sound of each, and the settings.
//!
//! Each thing is one record with an id of its own and the time it last changed, so that two devices can later be brought in
//! step record by record. What a strike measured never changes once its last look is done: a strike can only be filed under
//! another visit or deleted, and a deleted one leaves its key behind marked as deleted.

use crate::curves::Table;
use crate::{Effect, Record};
use opentuner_dsp::{Key, StrikeReading};
use opentuner_tuning::{Partial, Plan, Reading, TopReading};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Version of the record format. Records of a newer version are left alone.
const VERSION: u32 = 1;
/// Most strikes kept for one key in one visit, apart from those of a sweep.
const MOST_PER_KEY: usize = 8;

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
    pub visits: Vec<Visit>,
    pub lock: Option<Lock>,
    /// The visit in which the person said that this is the right piano after all.
    pub known_in: String,
    /// Visits the person said belong here although their strings look like another piano's.
    pub known_visits: Vec<String>,
    pub used: f64,
    pub changed: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Visit {
    pub id: String,
    pub began: f64,
    /// A client's self-check rather than a tuning.
    pub check: bool,
    /// While the curve isn't locked, targets come from the strikes up to this moment, so that they don't move under the pin.
    pub targets_from: f64,
    /// When the before and the after pass were last started over: older strikes of a pass don't count for its progress.
    pub before_from: f64,
    pub after_from: f64,
}

/// A locked tuning curve. Its numbers are a record of their own, written once.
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
            changed: 0.0,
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
    pub string: Option<StringRecord>,
    pub clip: Option<ClipInfo>,
    pub changed: f64,
    /// Its last look is done.
    #[serde(skip)]
    pub settled: bool,
}
impl Strike {
    pub fn is_clean(&self) -> bool {
        self.beat_depth < 1.5
    }
    /// How far the key is from being done: its offset plus a share of the beating.
    pub fn score(&self) -> f64 {
        self.cents.abs() + 1.5 * self.beat_depth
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
    }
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
    pub test_piano: bool,
    pub new_detector: bool,
    pub wave: String,
    /// The graph in front on Tune.
    pub graph: String,
    pub client_view: String,
    /// The readings of the sweep lie over the methods' curves.
    pub sweep_on_curves: bool,
    pub order: String,
    pub step: usize,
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
            test_piano: true,
            new_detector: false,
            wave: s("trace"),
            graph: s("curve"),
            client_view: s("both"),
            sweep_on_curves: false,
            order: s("free"),
            step: 0,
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
#[derive(Deserialize)]
struct Head {
    v: u32,
    #[serde(default)]
    deleted: bool,
}

fn read<T: DeserializeOwned>(text: &str) -> Option<T> {
    let head: Head = serde_json::from_str(text).ok()?;
    if head.v > VERSION || head.deleted { None } else { serde_json::from_str(text).ok() }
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
    clips: HashMap<String, Vec<u8>>,
    times: HashMap<String, TimeLog>,
    locks: HashMap<String, Kept>,
    /// Goes up with every change to pianos or strikes, for whatever is worked out from them.
    pub revision: u64,
    outbox: Vec<Effect>,
    made: u32,
    now: f64,
    bytes: usize,
}

impl Store {
    /// Takes in everything saved before.
    pub fn restore(&mut self, records: Vec<Record>) {
        for r in records {
            let (kind, id) = r.key.split_once('/').unwrap_or((&r.key, ""));
            match kind {
                "settings" => self.settings = read::<Settings>(&r.text).unwrap_or_default().up_to_date(),
                "piano" => self.pianos.extend(read::<Piano>(&r.text)),
                "strike" => self.strikes.extend(read::<Strike>(&r.text).map(|s| Strike { settled: true, ..s })),
                "times" => drop(read(&r.text).map(|t| self.times.insert(id.to_owned(), t))),
                "lock" => drop(read(&r.text).map(|k| self.locks.insert(id.to_owned(), k))),
                "clip" if !r.blob.is_empty() => {
                    self.bytes += r.blob.len();
                    self.clips.insert(id.to_owned(), r.blob);
                }
                _ => {}
            }
        }
        self.pianos.retain(|p| !p.visits.is_empty());
        // a lock whose numbers are lost or damaged holds nothing, so the app says that it isn't locked
        for p in &mut self.pianos {
            p.lock = p.lock.take().filter(|l| self.locks.get(&l.id).is_some_and(|k| k.plan().is_some()));
        }
        self.strikes.sort_by(|a, b| a.at.total_cmp(&b.at));
        self.revision += 1;
    }
    /// Sets the clock, and makes the first piano when there is none.
    pub fn begin(&mut self, now: f64) {
        self.now = now;
        if self.settings.device.is_empty() {
            use std::hash::{BuildHasher, RandomState};
            self.settings.device = base36(RandomState::new().hash_one(now.to_bits()) % 1_679_616);
            self.save_settings();
        }
        if self.pianos.is_empty() {
            let id = self.add_piano("Practice piano", None);
            self.settings.piano = id;
            self.save_settings();
        }
        if self.piano_by_id(&self.settings.piano).is_none() {
            let newest = self.pianos.iter().max_by(|a, b| a.used.total_cmp(&b.used));
            self.settings.piano = newest.map_or(String::new(), |p| p.id.clone());
        }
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
    pub fn set_now(&mut self, now: f64) {
        self.now = now;
    }
    pub fn new_id(&mut self) -> String {
        self.made += 1;
        format!("{}{}{}", base36(self.now as u64), base36(u64::from(self.made % 46_656)), self.settings.device)
    }
    pub fn take_outbox(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.outbox)
    }

    fn put(&mut self, key: String, thing: &impl Serialize, blob: Vec<u8>) {
        let text = serde_json::to_string(&Envelope { v: VERSION, thing }).expect("plain data");
        self.outbox.push(Effect::Save(Record { key, text, blob }));
    }
    pub fn save_settings(&mut self) {
        self.settings.changed = self.now;
        let settings = self.settings.clone();
        self.put("settings".into(), &settings, Vec::new());
    }
    /// Changes a piano and saves it.
    pub fn change_piano(&mut self, id: &str, change: impl FnOnce(&mut Piano)) {
        let now = self.now;
        let Some(p) = self.pianos.iter_mut().find(|p| p.id == id) else { return };
        change(p);
        p.changed = now;
        let p = p.clone();
        self.revision += 1;
        self.put(format!("piano/{id}"), &p, Vec::new());
    }
    pub fn change_this_piano(&mut self, change: impl FnOnce(&mut Piano)) {
        let id = self.piano().id.clone();
        self.change_piano(&id, change);
    }
    pub fn new_visit(&mut self, check: bool) -> Visit {
        Visit { id: self.new_id(), began: self.now, check, targets_from: self.now, ..Visit::default() }
    }
    pub fn add_piano(&mut self, name: &str, plain_low: Option<u8>) -> String {
        let (id, visit) = (self.new_id(), self.new_visit(false));
        let aims = Some(self.settings.usual.clone());
        self.pianos.push(Piano { id: id.clone(), name: name.to_owned(), plain_low, aims, visits: vec![visit], used: self.now, ..Piano::default() });
        self.change_piano(&id, |_| {});
        id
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
        let now = self.now;
        let Some(s) = self.strikes.iter_mut().rfind(|s| s.id == id) else { return };
        s.settled = true;
        s.changed = now;
        let s = s.clone();
        self.put(format!("strike/{id}"), &s, Vec::new());
        if let Some(clip) = self.clips.get(id).cloned() {
            #[derive(Serialize)]
            struct Sound {
                rate: f64,
                changed: f64,
            }
            self.put(format!("clip/{id}"), &Sound { rate: s.clip.as_ref().map_or(0.0, |c| c.rate), changed: now }, clip);
        }
        let piano = self.settings.piano.clone();
        self.change_piano(&piano, |p| p.used = now);
        self.thin_out(s.key, &s.visit);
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
        let gone = self.strikes.remove(at);
        self.bytes -= self.clips.remove(id).map_or(0, |c| c.len());
        self.revision += 1;
        if gone.settled {
            #[derive(Serialize)]
            struct Gone {
                deleted: bool,
                changed: f64,
            }
            self.put(format!("strike/{id}"), &Gone { deleted: true, changed: self.now }, Vec::new());
            self.outbox.push(Effect::Delete { key: format!("clip/{id}") });
        }
    }
    /// Files strikes under another visit.
    pub fn refile(&mut self, ids: &[String], visit: &str) {
        for id in ids {
            let now = self.now;
            let Some(s) = self.strikes.iter_mut().find(|s| s.id == *id) else { continue };
            s.visit = visit.to_owned();
            s.changed = now;
            let s = s.clone();
            self.put(format!("strike/{id}"), &s, Vec::new());
        }
        self.revision += 1;
    }

    /// The saved sound of a strike, and its sample rate.
    pub fn clip(&self, id: &str) -> Option<(Vec<f32>, f64)> {
        let rate = self.strike(id)?.clip.as_ref()?.rate;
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
        let kept = Kept { changed: self.now, ..kept };
        self.put(format!("lock/{id}"), &kept, Vec::new());
        self.locks.insert(id.clone(), kept);
        let at = self.now;
        self.change_this_piano(|p| p.lock = Some(Lock { id, at, keys }));
    }
    /// Lets the targets follow the strikes made so far.
    pub fn unlock(&mut self) {
        let (now, visit) = (self.now, self.visit().id.clone());
        let Some(lock) = self.piano().lock.clone() else { return };
        self.locks.remove(&lock.id);
        self.outbox.push(Effect::Delete { key: format!("lock/{}", lock.id) });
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
        let now = self.now;
        let Some(log) = self.times.get_mut(visit) else { return };
        log.changed = now;
        let log = log.clone();
        self.put(format!("times/{visit}"), &log, Vec::new());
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
