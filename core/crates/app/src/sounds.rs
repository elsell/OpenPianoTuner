//! The sound of strikes, checks and recordings, and the pictures of photos. There are far too many to hold in memory, so the device
//! keeps each as a file of its own, `sound/<id>` (FLAC) or `image/<id>` (JPEG), and hands it over when it is asked for. A small record,
//! `clip/<id>`, says that a sound is on this device. What isn't may be on the server (files.rs).

use crate::flac;
use crate::store::{Noting, Store, read_record, unpack};
use crate::{Effect, Record};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

/// What was handed over and never picked up is let go of after this long, in milliseconds.
const PATIENCE: f64 = 20_000.0;

/// What is known of a sound on this device.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Mark {
    rate: f64,
    changed: f64,
    /// 0 as long as the samples are in the record itself, as they were at first.
    bytes: usize,
}
struct Asked {
    at: f64,
    answer: Option<Option<Vec<u8>>>,
}
#[derive(Default)]
pub struct Sounds {
    /// As samples: strikes that aren't settled, and those an earlier version saved, with their rate.
    fresh: HashMap<String, (Vec<u8>, f64)>,
    /// Those of an earlier version: the key of the record each is in.
    old: Vec<(String, String)>,
    /// Files on this device, with their size.
    here: HashMap<String, usize>,
    asked: HashMap<String, Asked>,
    /// Files that wait to be sent, files that have to go from the server, and pictures that still have to come from there.
    pub send: BTreeSet<String>,
    pub drop: BTreeSet<String>,
    pub fetch: BTreeSet<String>,
}
/// What became of asking for a file.
pub enum Found<T> {
    Here(T),
    /// The device is asked. Ask again at the next tick.
    Coming,
    Missing,
}

pub fn is_file(key: &str) -> bool {
    key.starts_with("sound/") || key.starts_with("image/")
}
fn samples(bytes: &[u8]) -> Vec<i16> {
    bytes.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect()
}

impl Store {
    /// Takes in what was saved about files. False when the record is about something else.
    pub(crate) fn restore_sound(&mut self, r: &mut Record) -> bool {
        let Some((kind, id)) = r.key.split_once('/') else { return false };
        let s = &mut self.sounds;
        match kind {
            "clip" => {
                let Some(mark) = read_record::<Mark>(&r.text) else { return true };
                if r.blob.is_empty() {
                    s.here.insert(id.to_owned(), mark.bytes);
                } else {
                    s.old.push((r.key.clone(), id.to_owned()));
                    s.fresh.insert(id.to_owned(), (std::mem::take(&mut r.blob), mark.rate));
                }
            }
            "piece" if !r.blob.is_empty() => {
                let mark = read_record::<Mark>(&r.text).unwrap_or_default();
                let id = id.replace('/', ".");
                s.old.push((r.key.clone(), id.clone()));
                s.fresh.insert(id, (std::mem::take(&mut r.blob), mark.rate));
            }
            "unsent" if is_file(id) => drop(s.send.insert(id.to_owned())),
            "drop" => drop(s.drop.insert(id.to_owned())),
            "fetch" => drop(s.fetch.insert(id.to_owned())),
            _ => return false,
        }
        true
    }
    /// Packs one sound of an earlier version. All at once would hold up the start.
    pub fn pack_old_sound(&mut self) {
        if let Some((key, id)) = self.sounds.old.pop() {
            self.pack_sound(&id);
            if !key.starts_with("clip/") {
                self.delete_record(key); // the mark says it all now
            }
        }
    }
    /// Whether every sound here is a file, also those of an earlier version.
    pub fn is_packed(&self) -> bool {
        self.sounds.old.is_empty()
    }
    /// Keeps the sound of a strike that may still change.
    pub(crate) fn hold_sound(&mut self, id: &str, clip: Vec<u8>, rate: f64) {
        if clip.is_empty() {
            return; // a client's check can come without
        }
        self.sounds.fresh.insert(id.to_owned(), (clip, rate));
    }
    /// Lets go of a sound that was never saved.
    pub(crate) fn drop_held_sound(&mut self, id: &str) {
        self.sounds.fresh.remove(id);
    }
    /// Writes a held sound down for good.
    pub(crate) fn pack_sound(&mut self, id: &str) {
        if let Some((clip, rate)) = self.sounds.fresh.remove(id) {
            self.keep_sound(id, &clip, rate);
        }
    }
    pub fn keep_sound(&mut self, id: &str, clip: &[u8], rate: f64) {
        let file = flac::encode(&samples(clip), rate);
        self.file_here(&format!("sound/{id}"), file, rate);
        self.send_file(&format!("sound/{id}"));
    }
    /// Saves a file, and notes that it is here.
    fn file_here(&mut self, key: &str, file: Vec<u8>, rate: f64) {
        let bytes = file.len();
        // the file first: a mark without one would promise too much
        self.push(Effect::Save(Record { key: key.to_owned(), text: String::new(), blob: file }));
        if let Some(id) = key.strip_prefix("sound/") {
            self.sounds.here.insert(id.to_owned(), bytes);
            let changed = self.now();
            self.save_record(format!("clip/{id}"), &Mark { rate, changed, bytes }, Vec::new());
        }
    }
    pub fn keep_image(&mut self, id: &str, jpeg: Vec<u8>) {
        let key = format!("image/{id}");
        self.file_here(&key, jpeg, 0.0);
        self.send_file(&key);
    }
    /// A file came from the server. False when it isn't what it should be.
    pub fn file_arrived(&mut self, key: &str, file: Vec<u8>) -> bool {
        let rate = if key.starts_with("sound/") { flac::decode(&file).map(|s| s.1) } else { file.starts_with(&[0xff, 0xd8]).then_some(0.0) };
        let Some(rate) = rate else { return false };
        // deleted while it was on its way
        let owner = key.replacen("sound/", "strike/", 1).replacen("image/", "photo/", 1);
        if self.sounds.drop.contains(key) || self.version(&owner).is_some_and(|v| v.deleted) {
            self.fetched(key);
            return true;
        }
        self.file_here(key, file, rate);
        self.fetched(key);
        true
    }

    // ---- what the server still has to hear of ----

    fn note(&mut self, kind: &str, key: &str, on: bool) {
        let key = format!("{kind}/{key}");
        self.push(if on { Effect::Save(Record { key, ..Record::default() }) } else { Effect::Delete { key } });
    }
    fn send_file(&mut self, key: &str) {
        if self.noting != Noting::Nothing && self.sounds.send.insert(key.to_owned()) && self.noting == Noting::Each {
            self.note("unsent", key, true);
        }
    }
    /// The server has it, or never will.
    pub fn file_sent(&mut self, key: &str) {
        if self.sounds.send.remove(key) {
            self.note("unsent", key, false);
        }
    }
    pub fn file_dropped(&mut self, key: &str) {
        if self.sounds.drop.remove(key) {
            self.note("drop", key, false);
        }
    }
    /// A picture that was taken with another device has to come from the server.
    pub(crate) fn want_image(&mut self, id: &str) {
        let key = format!("image/{id}");
        if self.sounds.fetch.insert(key.clone()) {
            self.note("fetch", &key, true);
        }
    }
    pub fn want_lost_image(&mut self, key: &str) {
        if let Some(id) = key.strip_prefix("image/").filter(|id| self.books.photos.contains_key(*id)) {
            self.want_image(id);
        }
    }
    pub fn fetched(&mut self, key: &str) {
        if self.sounds.fetch.remove(key) {
            self.note("fetch", key, false);
        }
    }
    /// Lets go of a file here, and has it go from the server too. Another device may have sent it, so that is asked for in any case.
    pub(crate) fn forget_file(&mut self, key: &str) {
        let is_known = match key.strip_prefix("sound/") {
            Some(id) => {
                let had = self.sounds.fresh.remove(id).is_some();
                self.sounds.old.retain(|o| o.1 != id);
                had | self.sounds.here.remove(id).is_some()
            }
            None => !self.sounds.fetch.contains(key),
        };
        if let Some(id) = key.strip_prefix("sound/").filter(|_| is_known) {
            self.delete_record(format!("clip/{id}"));
        }
        self.sounds.asked.remove(key);
        self.file_sent(key);
        self.fetched(key);
        if is_known {
            self.delete_record(key.to_owned());
        }
        if self.noting != Noting::Nothing && self.sounds.drop.insert(key.to_owned()) {
            self.note("drop", key, true);
        }
    }
    /// All files here wait to be sent.
    pub(crate) fn send_all_files(&mut self) {
        for key in std::mem::take(&mut self.sounds.send) {
            self.note("unsent", &key, false);
        }
        // what another account had is nobody's business here
        for key in std::mem::take(&mut self.sounds.drop) {
            self.note("drop", &key, false);
        }
        let images = self.books.photos.keys().map(|id| format!("image/{id}")).filter(|k| !self.sounds.fetch.contains(k));
        let sounds = self.sounds.here.keys().map(|id| format!("sound/{id}"));
        self.sounds.send = images.chain(sounds).collect();
    }
    pub(crate) fn note_each_file(&mut self) {
        for key in self.sounds.send.clone() {
            self.note("unsent", &key, true);
        }
    }

    // ---- reading them ----

    /// A file as it is saved, once. Whoever asks takes it.
    pub fn file(&mut self, key: &str) -> Found<Vec<u8>> {
        let s = &mut self.sounds;
        if s.asked.get(key).is_some_and(|a| a.answer.is_some()) {
            return match s.asked.remove(key).and_then(|a| a.answer).flatten() {
                Some(file) => Found::Here(file),
                None => {
                    // the device lost it
                    if let Some(id) = key.strip_prefix("sound/")
                        && s.here.remove(id).is_some()
                    {
                        self.delete_record(format!("clip/{id}"));
                    }
                    Found::Missing
                }
            };
        }
        if key.strip_prefix("sound/").is_some_and(|id| !s.here.contains_key(id)) || s.fetch.contains(key) {
            return Found::Missing;
        }
        let at = self.now();
        if !self.sounds.asked.contains_key(key) {
            self.sounds.asked.insert(key.to_owned(), Asked { at, answer: None });
            self.push(Effect::Load { key: key.to_owned() });
        }
        Found::Coming
    }
    /// The device handed over a file, or has none.
    pub fn file_loaded(&mut self, key: &str, file: Option<Vec<u8>>) {
        if let Some(a) = self.sounds.asked.get_mut(key) {
            a.answer = Some(file.filter(|f| !f.is_empty()));
        }
    }
    pub(crate) fn forget_unclaimed(&mut self) {
        let now = self.now();
        self.sounds.asked.retain(|_, a| (0.0..PATIENCE).contains(&(now - a.at)));
    }
    /// 16-bit samples, low byte first.
    pub fn sound(&mut self, id: &str) -> Found<Vec<u8>> {
        if let Some((clip, _)) = self.sounds.fresh.get(id) {
            return Found::Here(clip.clone());
        }
        match self.file(&format!("sound/{id}")) {
            Found::Here(file) => flac::decode(&file).map_or(Found::Missing, |s| Found::Here(s.0.into_iter().flat_map(i16::to_le_bytes).collect())),
            Found::Coming => Found::Coming,
            Found::Missing => Found::Missing,
        }
    }
    /// The saved sound of a strike or a check, and its sample rate.
    pub fn clip(&mut self, id: &str) -> Found<(Vec<f32>, f64)> {
        let check = |s: &Store| s.checks.iter().find(|c| c.id == id)?.clip.clone();
        let Some(rate) = self.strike(id).map_or_else(|| check(self), |s| s.clip.clone()).map(|c| c.rate) else { return Found::Missing };
        match self.sound(id) {
            Found::Here(clip) => Found::Here((unpack(&clip).collect(), rate)),
            Found::Coming => Found::Coming,
            Found::Missing => Found::Missing,
        }
    }
    pub fn has_sound(&self, id: &str) -> bool {
        self.sounds.here.contains_key(id) || self.sounds.fresh.contains_key(id)
    }
    /// How much room the sounds take here. A picture says nothing of its size.
    pub fn sound_bytes(&self) -> usize {
        self.sounds.here.values().sum::<usize>() + self.sounds.fresh.values().map(|f| f.0.len()).sum::<usize>()
    }
    /// The same for the pieces of one recording. None when some aren't on this device.
    pub fn sound_bytes_of(&self, ids: &[String]) -> Option<usize> {
        ids.iter().map(|id| self.sounds.here.get(id).copied().or(self.sounds.fresh.get(id).map(|f| f.0.len()))).sum()
    }
    /// Sounds of a piano's newest visits that are only on the server.
    pub fn sounds_elsewhere(&self, visits: usize) -> Vec<String> {
        let newest: Vec<&str> = self.piano().visits.iter().rev().take(visits).map(|v| v.id.as_str()).collect();
        let strikes = self.strikes.iter().filter(|s| s.clip.is_some() && newest.contains(&s.visit.as_str())).map(|s| &s.id);
        let checks = self.checks.iter().filter(|c| c.clip.is_some() && newest.contains(&c.visit.as_str())).map(|c| &c.id);
        strikes.chain(checks).filter(|id| !self.has_sound(id)).map(|id| format!("sound/{id}")).collect()
    }
}
