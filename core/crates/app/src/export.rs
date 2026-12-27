//! What the person can take away: a piano (its visits, every strike's numbers, the sound of each) and its recordings.
//! A big one comes in several files, because mail and chat refuse large ones.

use crate::sounds::Found;
use crate::{Core, Effect, File};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            out.push(if i <= three.len() { LETTERS[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}
/// None for anything that isn't whole base64.
pub fn from_base64(text: &str) -> Option<Vec<u8>> {
    let (whole, letters) = (text.len() % 4 == 0, text.trim_end_matches('='));
    if !whole || text.len() - letters.len() > 2 {
        return None;
    }
    let mut out = Vec::with_capacity(letters.len() * 3 / 4);
    for four in letters.as_bytes().chunks(4) {
        let mut n = 0u32;
        for b in four {
            let v = match b {
                b'A'..=b'Z' => b - b'A',
                b'a'..=b'z' => b - b'a' + 26,
                b'0'..=b'9' => b - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return None,
            };
            n = (n << 6) | u32::from(v);
        }
        n <<= 6 * (4 - four.len());
        out.extend_from_slice(&n.to_be_bytes()[1..four.len()]);
    }
    Some(out)
}
/// `open-piano-tuner-piano-church-hall-2026-12-26-14-14`.
pub fn file_name(what: &str, piano: &str, stamp: &str) -> String {
    let words: Vec<String> = piano.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let name: String = words.join("-").chars().take(40).collect();
    format!("open-piano-tuner-{what}-{}-{stamp}", if name.is_empty() { "piano" } else { &name })
}

/// How a file holds sound.
// words-ok: for whoever reads the file
pub const SOUND: &str = "16-bit samples, low byte first, base64, from 10 ms before the strike; rate is in each clip";
/// The most one file holds. Mail stops at about 25 MB, chats at 30.
const MOST: usize = 20_000_000;

/// The files of one export. Every file says all that `about` says, which file of how many it is and what the others are
/// called; the things in `lists` are dealt out in order, each whole and in exactly one file.
pub fn files(name: &str, about: &Map<String, Value>, lists: Vec<(&str, Vec<Value>)>, most: usize) -> Vec<File> {
    let room = most.saturating_sub(Value::from(about.clone()).to_string().len() + 2_000);
    let mut parts: Vec<Vec<(usize, String)>> = vec![vec![]];
    let mut used = 0;
    let names: Vec<&str> = lists.iter().map(|(name, _)| *name).collect();
    for (list, (_, things)) in lists.into_iter().enumerate() {
        for thing in things {
            let text = thing.to_string();
            if used > 0 && used + text.len() + 1 > room {
                parts.push(vec![]);
                used = 0;
            }
            used += text.len() + 1;
            parts.last_mut().expect("starts with one").push((list, text));
        }
    }
    let of = parts.len();
    let called: Vec<String> = (1..=of).map(|n| if of == 1 { format!("{name}.json") } else { format!("{name}-part{n}of{of}.json") }).collect();
    parts
        .into_iter()
        .enumerate()
        .map(|(i, things)| {
            let mut about = about.clone();
            about.insert("file".into(), json!({ "number": i + 1, "of": of, "names": called }));
            let mut text = Value::from(about).to_string();
            text.pop();
            for (list, name) in names.iter().enumerate() {
                let here: Vec<&str> = things.iter().filter(|t| t.0 == list).map(|t| t.1.as_str()).collect();
                text += &format!(",\"{name}\":[{}]", here.join(","));
            }
            text.push('}');
            File { name: called[i].clone(), data: text.into_bytes() }
        })
        .collect()
}

/// Sounds asked for side by side, and milliseconds without any before the file is made without the rest.
const SIDE_BY_SIDE: usize = 6;
const LONGEST_WAIT: f64 = 15_000.0;

#[derive(Clone)]
pub enum Export {
    Piano,
    Recording,
    SelfCheck { visit: String },
}
pub struct Gathering {
    what: Export,
    piano: String,
    /// When the last sound came.
    since: f64,
    left: Vec<String>,
    /// As 16-bit samples.
    sounds: HashMap<String, Vec<u8>>,
}

impl Core {
    /// Starts to gather the sounds a file will hold. They are too many to be in memory, so it takes a moment.
    pub(crate) fn gather(&mut self, what: Export, ids: Vec<String>) {
        let piano = self.store.piano().id.clone();
        self.gathering = Some(Gathering { what, piano, since: self.now, left: ids, sounds: HashMap::new() });
        self.gather_tick();
    }
    pub(crate) fn gather_tick(&mut self) {
        let Some(mut g) = self.gathering.take() else { return };
        if self.store.piano().id != g.piano {
            return; // the person went on to something else
        }
        let mut coming = Vec::new();
        while coming.len() < SIDE_BY_SIDE && let Some(id) = g.left.pop() {
            match self.store.sound(&id) {
                Found::Here(sound) => {
                    g.sounds.insert(id, sound);
                    g.since = self.now;
                }
                Found::Coming => coming.push(id),
                // without a connection the file says what it lacks
                Found::Missing if self.now - g.since < LONGEST_WAIT && self.fetch_now(&format!("sound/{id}")).is_ok() => coming.push(id),
                Found::Missing => {}
            }
        }
        g.left.append(&mut coming);
        let is_done = g.left.is_empty();
        let what = g.what.clone();
        self.gathering = Some(g);
        if is_done {
            match what {
                Export::Piano => self.hand_over_piano(),
                Export::Recording => self.hand_over_recording(),
                Export::SelfCheck { visit } => self.hand_over_self_check(&visit),
            }
            self.gathering = None;
        }
    }
    /// A gathered sound, as base64.
    pub(crate) fn gathered(&self, id: &str) -> Value {
        self.gathering.as_ref().and_then(|g| g.sounds.get(id)).map_or(Value::Null, |b| base64(b).into())
    }

    pub(crate) fn export_piano(&mut self) {
        let piano = self.store.piano().clone();
        let strikes = self.store.strikes_of(&piano).map(|s| s.id.clone());
        let checks = piano.visits.iter().flat_map(|v| self.store.checks_in(&v.id)).map(|c| c.id.clone());
        self.gather(Export::Piano, strikes.chain(checks).collect());
    }
    fn hand_over_piano(&mut self) {
        self.save_times(true);
        let piano = self.store.piano().clone();
        let strikes: Vec<Value> = self.store.strikes_of(&piano).map(|s| self.with_sound(s, &s.id)).collect();
        let checks: Vec<Value> = piano.visits.iter().flat_map(|v| self.store.checks_in(&v.id)).map(|c| self.with_sound(c, &c.id)).collect();
        let times: Vec<Value> = piano.visits.iter().filter_map(|v| Some(json!({ "visit": v.id, "log": self.store.time_log(&v.id)? }))).collect();
        let locked = piano.lock.as_ref().and_then(|l| self.store.kept(&l.id));
        // The whole piano: a piano as it is saved leaves its visits and its lock to records of their own.
        let mut whole = serde_json::to_value(&piano).expect("plain data");
        (whole["visits"], whole["lock"]) = (json!(piano.visits), json!(piano.lock));
        let about = json!({
            "format": "open-piano-tuner-piano", "version": 1, "app": self.device.app, "exported": self.now,
            "sound": SOUND,
            "piano": whole, "lockedCurve": locked, "settings": self.store.settings,
        });
        let name = file_name("piano", &piano.name, &crate::words::stamp(self.now, self.device.minutes_from_utc));
        self.hand_over(&name, &about, vec![("strikes", strikes), ("checks", checks), ("times", times)]);
    }
    /// A strike or a check as it is saved, with its sound, once that was gathered.
    pub(crate) fn with_sound(&self, thing: &impl serde::Serialize, id: &str) -> Value {
        let mut v = serde_json::to_value(thing).expect("plain data");
        v["sound"] = self.gathered(id);
        v
    }

    pub(crate) fn hand_over(&mut self, name: &str, about: &Value, lists: Vec<(&str, Vec<Value>)>) {
        let about = about.as_object().expect("written as one");
        self.effects.push(Effect::Share { files: files(name, about, lists, MOST), cover: Default::default() });
    }
}
