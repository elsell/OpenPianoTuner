//! A piano as one file: its visits, every strike's numbers, and the sound of each.

use crate::{Core, Effect};
use serde_json::{Value, json};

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
/// `opentuner-church-hall-2026-12-26-14-14.json`.
pub fn file_name(what: &str, piano: &str, stamp: &str) -> String {
    let words: Vec<String> = piano.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    let name: String = words.join("-").chars().take(40).collect();
    format!("opentuner-{what}-{}-{stamp}.json", if name.is_empty() { "piano" } else { &name })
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
        let file = json!({
            "format": "opentuner-piano", "version": 1, "app": self.device.app, "exported": self.now,
            "sound": "16-bit samples, low byte first, base64, from 10 ms before the strike; rate is in each strike's clip",
            "piano": piano, "lockedStrings": locked, "settings": self.store.settings, "strikes": strikes, "times": times,
        });
        let name = file_name("piano", &piano.name, &self.local().stamp(self.now));
        self.effects.push(Effect::Share { name, kind: "application/json".into(), data: file.to_string().into_bytes() });
    }
}
