//! The list of pianos, their visits, and the settings.

use crate::generated::{Choice, PianoState, Row, SettingsState, Tone};
use crate::Core;
use crate::words::{KeyNames, Say, number, say};
use crate::curves::Table;
use crate::names;
use opentuner_tuning::{CurveMethod, Temperament};

/// Where a piano's lowest plain string can be.
const PLAIN_LOW: std::ops::RangeInclusive<u8> = 10..=52;

#[derive(Default)]
pub struct PianoForm {
    pub new_name: String,
    pub new_plain_low: Option<u8>,
    pub ask_new_visit: bool,
}
impl PianoForm {
    /// An empty form for a new piano.
    pub fn start(&mut self) {
        self.new_name.clear();
        self.new_plain_low = None;
    }
}

impl Core {
    pub(crate) fn open_piano(&mut self, id: &str) {
        if self.store.piano_by_id(id).is_none() {
            return;
        }
        self.save_times(true);
        self.stop_clips();
        self.self_check_stop(false);
        self.store.settings.piano = id.to_owned();
        self.store.settings.step = 0;
        self.store.save_settings();
        self.client.visit.clear();
        self.piano_form.ask_new_visit = false;
        self.tune.lock = None;
        self.visit_changed();
    }
    /// Everything on screen belongs to another piano or visit now.
    pub(crate) fn visit_changed(&mut self) {
        self.stop_following();
        self.tune.clear();
        self.sweep.forget_fits();
        self.targets_changed();
        self.sweep_resume();
        self.check.heard_at = None;
        self.check.result = None;
        self.octaves.log.clear();
        self.check_which_piano();
    }
    pub(crate) fn add_piano(&mut self) {
        let name = std::mem::take(&mut self.piano_form.new_name);
        if name.trim().is_empty() {
            return;
        }
        let plain_low = self.piano_form.new_plain_low.take().filter(|n| PLAIN_LOW.contains(n));
        let id = self.store.add_piano(name.trim(), plain_low);
        self.open_piano(&id);
        self.sweep_new();
    }
    /// A piano nobody swept yet begins with the sweep.
    fn sweep_new(&mut self) {
        if self.needs_sweep() {
            self.show_tab(crate::generated::Screen::Sweep);
        }
    }
    pub(crate) fn start_visit(&mut self) {
        self.save_times(true);
        self.piano_form.ask_new_visit = false;
        let visit = self.store.new_visit(false);
        self.store.change_this_piano(|p| p.visits.push(visit));
        self.client.visit.clear();
        self.sweep.pass = crate::store::Pass::Before;
        self.visit_changed();
        self.sweep_new();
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
        let tunings = |p: &crate::store::Piano| p.visits.iter().filter(|v| !v.check).count();
        s.name = piano.name.clone();
        let number = piano.visits.iter().filter(|v| !v.check).position(|v| v.id == visit.id).map_or(1, |i| i + 1);
        s.visit = self.word(say::piano_visit(number, visit.began));
        // the ones used last first; the open one has a place of its own
        let used = self.store.used();
        let mut pianos: Vec<_> = self.store.pianos.iter().zip(&used).filter(|(p, _)| p.id != piano.id).collect();
        pianos.sort_by(|(_, a), (_, b)| b.0.total_cmp(&a.0));
        s.list = pianos
            .into_iter()
            .map(|(p, &(_, strikes))| {
                let (visits, strikes) = (say::visits(tunings(p)), say::strikes(strikes));
                Row {
                    id: p.id.clone(),
                    title: p.name.clone(),
                    detail: self.word(if p.lock.is_some() { say::piano_summary_locked(visits, strikes) } else { say::piano_summary(visits, strikes) }),
                    tone: Tone::Plain,
                    ..Row::default()
                }
            })
            .collect();
        s.new_name = self.piano_form.new_name.clone();
        s.can_add = !s.new_name.trim().is_empty();
        s.rename = piano.name.clone();
        s.plain_low = piano.plain_low.map_or("auto".into(), |n| n.to_string());
        let plain_low_options = |unknown: Say| {
            let keys = PLAIN_LOW.map(|n| Choice { id: n.to_string(), title: self.words.key(n), detail: String::new() });
            std::iter::once(Choice { id: "auto".into(), title: self.word(unknown), detail: String::new() }).chain(keys).collect()
        };
        s.plain_low_options = plain_low_options(say::piano_plain_low_auto());
        s.new_plain_low = self.piano_form.new_plain_low.map_or("auto".into(), |n| n.to_string());
        s.new_plain_low_options = plain_low_options(say::piano_plain_low_unknown());
        let here = self.store.in_visit(&visit.id).count();
        s.visit_info = self.word(say::piano_visit_info(number, visit.began, say::strikes(here)));
        s.ask_new_visit = self.piano_form.ask_new_visit;
        s.a4 = self.store.aims().a4;
        let with_break = |text: Say| match self.curves.lowest_plain(&self.store) {
            Some(k) => say::two_sentences(text, say::piano_lowest_plain(crate::words::n(k))),
            None => text,
        };
        s.strings = self.word(match (&self.store.piano().lock, self.curves.measured()) {
            (Some(l), n) => with_break(say::piano_locked(l.at, say::keys(n))),
            (None, 0) => match self.curves.latest_live().map_or(0, |l| l.strings.len()) {
                0 => say::piano_not_measured(),
                n => say::piano_measured_unlocked(say::keys(n)),
            },
            (None, n) => with_break(say::piano_measured(say::keys(n))),
        });
        self.view_which(s);
    }

    pub(crate) fn view_settings(&self, s: &mut SettingsState) {
        let set = &self.store.settings;
        s.a4 = set.usual.a4;
        s.curve = set.usual.curve.clone();
        s.temperament = set.usual.temperament.clone();
        s.temperament_options = Temperament::ALL.map(|t| Choice { id: t.id().into(), title: self.word(crate::names::temperament_in_list(t)), detail: String::new() }).into();
        s.theme = set.theme.clone();
        let option = |id: &str, title: String| Choice { id: id.into(), title, detail: String::new() };
        s.language = set.language.clone();
        s.language_options = vec![option("auto", self.word(say::language_auto()))];
        s.language_options.extend(self.words.languages().map(|l| option(&l.tag, l.name.to_string())));
        s.has_languages = s.language_options.len() > 2;
        s.key_names = set.key_names.clone();
        s.key_names_options = vec![option("auto", self.word(say::key_names_auto()))];
        s.key_names_options.extend(KeyNames::ALL.map(|k| option(k.id(), self.words.key_names(k))));
        s.new_detector = !set.old_detector;
        let curve = CurveMethod::from_id(&set.usual.curve).map(names::curve).or(Table::from_id(&set.usual.curve).map(names::table));
        s.new_pianos = self.word(say::settings_new_pianos_now(number(set.usual.a4, if set.usual.a4.fract() == 0.0 { 0 } else { 1 }), curve.map(|c| c.title).unwrap_or_default()));
        let bytes = self.store.sound_bytes() + self.recording.bytes();
        s.storage = self.word(say::settings_storage(say::pianos(self.store.pianos.len()), say::strikes(self.store.strikes.len()), megabytes(bytes)));
        s.version = self.device.app.clone();
        s.screens = self.word(self.packs.words());
        self.view_account(s);
    }
}

pub fn megabytes(bytes: usize) -> Say {
    match bytes as f64 / 1e6 {
        mb if mb < 0.1 => say::megabytes_few(),
        mb if mb < 10.0 => say::megabytes(number(mb, 1)),
        mb => say::megabytes(number(mb, 0)),
    }
}
