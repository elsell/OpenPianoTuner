//! The list of pianos, their visits, and the settings.

use crate::generated::{Choice, PianoState, Row, SettingsState, Tone};
use crate::{Core, wording};

/// Where a piano's lowest plain string can be.
const PLAIN_LOW: std::ops::RangeInclusive<u8> = 10..=52;

#[derive(Default)]
pub struct PianoForm {
    pub new_name: String,
    pub ask_new_visit: bool,
}

impl Core {
    pub(crate) fn open_piano(&mut self, id: &str) {
        if self.store.piano_by_id(id).is_none() {
            return;
        }
        self.save_times(true);
        self.stop_clips();
        self.self_check_stop(false);
        let now = self.now;
        self.store.settings.piano = id.to_owned();
        self.store.settings.step = 0;
        self.store.save_settings();
        self.store.change_this_piano(|p| p.used = now);
        self.client.visit.clear();
        self.piano_form.ask_new_visit = false;
        self.tune.lock = None;
        self.visit_changed();
    }
    /// Everything on screen belongs to another piano or visit now.
    fn visit_changed(&mut self) {
        self.stop_following();
        self.tune.clear();
        self.sweep.forget_fits();
        self.targets_changed();
        self.sweep_resume();
        self.check.log.clear();
        self.check.result = None;
        self.octaves.log.clear();
        self.check_which_piano();
    }
    pub(crate) fn add_piano(&mut self) {
        let name = std::mem::take(&mut self.piano_form.new_name);
        if name.trim().is_empty() {
            return;
        }
        let id = self.store.add_piano(name.trim(), None);
        self.open_piano(&id);
    }
    pub(crate) fn start_visit(&mut self) {
        self.save_times(true);
        self.piano_form.ask_new_visit = false;
        let visit = self.store.new_visit(false);
        let now = self.now;
        self.store.change_this_piano(|p| {
            p.visits.push(visit);
            p.used = now;
        });
        self.client.visit.clear();
        self.sweep.pass = crate::store::Pass::Before;
        self.visit_changed();
    }
    pub(crate) fn set_plain_low(&mut self, value: &str) {
        let low = value.parse().ok().filter(|n| PLAIN_LOW.contains(n));
        self.store.change_this_piano(|p| p.plain_low = low);
        self.sweep.forget_fits();
        self.targets_changed();
    }

    pub(crate) fn view_piano(&self, s: &mut PianoState) {
        let piano = self.store.piano();
        let visit = self.store.visit();
        let local = self.local();
        let tunings = |p: &crate::store::Piano| p.visits.iter().filter(|v| !v.check).count();
        s.name = piano.name.clone();
        let number = piano.visits.iter().filter(|v| !v.check).position(|v| v.id == visit.id).map_or(1, |i| i + 1);
        s.visit = format!("Visit {number}, {}", local.day(visit.began));
        let mut pianos: Vec<_> = self.store.pianos.iter().collect();
        pianos.sort_by(|a, b| b.used.total_cmp(&a.used));
        s.list = pianos
            .into_iter()
            .map(|p| {
                let strikes = self.store.strikes_of(p).count();
                Row {
                    id: p.id.clone(),
                    title: p.name.clone(),
                    detail: format!("{}, {}{}", wording::count(tunings(p), "visit", "visits"), wording::count(strikes, "strike", "strikes"), if p.lock.is_some() { ", curve locked" } else { "" }),
                    trailing: String::new(),
                    tone: Tone::Plain,
                    badge: if p.id == piano.id { "Open".into() } else { String::new() },
                    selected: p.id == piano.id,
                }
            })
            .collect();
        s.new_name = self.piano_form.new_name.clone();
        s.can_add = !s.new_name.trim().is_empty();
        s.rename = piano.name.clone();
        s.plain_low = piano.plain_low.map_or("auto".into(), |n| n.to_string());
        s.plain_low_options = std::iter::once(Choice { id: "auto".into(), title: "Find it".into(), detail: String::new() })
            .chain(PLAIN_LOW.map(|n| Choice { id: n.to_string(), title: wording::name(n), detail: String::new() }))
            .collect();
        let here = self.store.in_visit(&visit.id).count();
        s.visit_info = format!("Visit {number} began on {} and has {}.", local.day(visit.began), wording::count(here, "strike", "strikes"));
        s.ask_new_visit = self.piano_form.ask_new_visit;
        self.view_which(s);
    }

    pub(crate) fn view_settings(&self, s: &mut SettingsState) {
        let set = &self.store.settings;
        s.a4 = set.a4;
        s.targets = set.targets.clone();
        s.target_options = [
            ("measured", "This piano's measured curve"),
            ("none", "Equal temperament, no stretch"),
            ("light", "Light stretch table"),
            ("medium", "Medium stretch table"),
        ]
        .map(|(id, title)| Choice { id: id.into(), title: title.into(), detail: String::new() })
        .into();
        s.theme = set.theme.clone();
        s.new_detector = set.new_detector;
        let bytes = self.store.sound_bytes() + self.recording.bytes();
        s.storage = format!("{} and {}, {}, on this device.", wording::count(self.store.pianos.len(), "piano", "pianos"), wording::count(self.store.strikes.len(), "strike", "strikes"), megabytes(bytes));
        s.curve = match (&self.store.piano().lock, self.curves.measured()) {
            (Some(l), n) => format!("Curve locked on {} from {}.{}", self.local().day(l.at), wording::count(n, "key", "keys"), self.break_words()),
            (None, 0) => match self.curves.latest_live().map_or(0, |l| l.strings.len()) {
                0 => "No keys measured yet, so targets are those of a typical piano.".into(),
                n => format!("{} measured. Lock the curve on Sweep to tune to it.", wording::count(n, "key", "keys")),
            },
            (None, n) => format!("{} measured.{}", wording::count(n, "key", "keys"), self.break_words()),
        };
        s.version = self.device.app.clone();
        s.screens = "Screens 1, built in".into();
        s.account_title = "Not signed in".into();
        s.account_text = "Everything works without an account. Sign in to keep your pianos in step on your other devices.".into();
        (s.signed_in, s.signed_out, s.can_sync) = (false, true, false);
    }
    fn break_words(&self) -> String {
        self.curves.lowest_plain(&self.store).map_or(String::new(), |k| format!(" The lowest plain string is {k}."))
    }
}

pub fn megabytes(bytes: usize) -> String {
    match bytes as f64 / 1e6 {
        mb if mb < 0.1 => "under 1 MB".into(),
        mb if mb < 10.0 => format!("{mb:.1} MB"),
        mb => format!("{} MB", wording::thousands(mb.round() as i64)),
    }
}
