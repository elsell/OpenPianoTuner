//! What the person can take away: a piano (its visits, every strike's numbers, the sound of each) and its recordings.
//! A big one comes in several files, because mail and chat refuse large ones.

use crate::{Core, Effect, File};
use serde_json::{Map, Value, json};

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
/// `opentuner-piano-church-hall-2026-12-26-14-14`.
pub fn file_name(what: &str, piano: &str, stamp: &str) -> String {
    let words: Vec<String> = piano.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let name: String = words.join("-").chars().take(40).collect();
    format!("opentuner-{what}-{}-{stamp}", if name.is_empty() { "piano" } else { &name })
}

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

impl Core {
    pub(crate) fn export_piano(&mut self) {
        self.save_times(true);
        let piano = self.store.piano().clone();
        let strikes: Vec<Value> = self
            .store
            .strikes_of(&piano)
            .map(|s| {
                let mut v = serde_json::to_value(s).expect("plain data");
                v["sound"] = self.store.clip_bytes(&s.id).map_or(Value::Null, |b| base64(b).into());
                v
            })
            .collect();
        let times: Vec<Value> = piano.visits.iter().filter_map(|v| Some(json!({ "visit": v.id, "log": self.store.time_log(&v.id)? }))).collect();
        let locked = piano.lock.as_ref().and_then(|l| self.store.kept(&l.id));
        // The whole piano: a piano as it is saved leaves its visits and its lock to records of their own.
        let mut whole = serde_json::to_value(&piano).expect("plain data");
        (whole["visits"], whole["lock"]) = (json!(piano.visits), json!(piano.lock));
        let about = json!({
            "format": "opentuner-piano", "version": 1, "app": self.device.app, "exported": self.now,
            // words-ok: for whoever reads the file
            "sound": "16-bit samples, low byte first, base64, from 10 ms before the strike; rate is in each strike's clip",
            "piano": whole, "lockedCurve": locked, "settings": self.store.settings,
        });
        let name = file_name("piano", &piano.name, &crate::words::stamp(self.now, self.device.minutes_from_utc));
        self.hand_over(&name, &about, vec![("strikes", strikes), ("times", times)]);
    }

    pub(crate) fn hand_over(&mut self, name: &str, about: &Value, lists: Vec<(&str, Vec<Value>)>) {
        let about = about.as_object().expect("written as one");
        self.effects.push(Effect::Share(files(name, about, lists, MOST)));
    }
}
