//! What the client sees: before against after for every key, and the sound of both.

use crate::curves::{self, IN_TUNE};
use crate::ear::Playing;
use crate::generated::{Choice, ClientState, Icon, Tone};
use crate::sounds::Found;
use crate::store::{KeyStrikes, Strike};
use crate::words::{Say, cents, exactly, number, say};
use crate::{Core, Effect};
use std::collections::VecDeque;

/// Loudest a saved strike is played, and the most it is turned up for that.
const LOUD: f32 = 0.7;
const MOST_GAIN: f32 = 8.0;
/// Milliseconds a sound may take to come from the server.
const LONGEST_WAIT: f64 = 15_000.0;

enum Next {
    Strike { id: String, key: u8 },
    Rest(f64),
}

#[derive(Default)]
pub struct Client {
    /// The visit looked at, when it isn't the current one.
    pub visit: String,
    pub presenting: bool,
    queue: VecDeque<Next>,
    playing: Option<(String, u8)>,
    all: bool,
    /// Since when the next one's sound has been on its way, from the device or the server.
    coming: Option<f64>,
    /// When the next one starts, after a rest.
    rest_until: Option<f64>,
    /// The key heard last, whose numbers stay on screen.
    pub heard: Option<u8>,
    pub revision: u64,
}
impl Client {
    pub fn playing_strike(&self) -> Option<&str> {
        self.playing.as_ref().map(|p| p.0.as_str())
    }
    pub fn playing_key(&self) -> Option<u8> {
        self.playing.as_ref().map(|p| p.1)
    }
}

/// Before and after of the keys that have both, or of all keys when nothing was tuned yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Difference {
    pub keys: usize,
    pub has_after: bool,
    /// Mean distance from the target in cents, keys in tune, and keys with a clean unison: before, then after.
    pub away: (f64, f64),
    pub in_tune: (usize, usize),
    pub clean: (usize, usize),
}

impl Core {
    pub(crate) fn client_visit(&self) -> String {
        let piano = self.store.piano();
        let known = piano.visits.iter().any(|v| v.id == self.client.visit);
        if known { self.client.visit.clone() } else { self.store.visit().id.clone() }
    }
    pub(crate) fn difference(&self, visit: &str) -> Difference {
        let keys = self.store.by_key(visit);
        let both: Vec<(&Strike, &Strike)> = keys.values().filter_map(|k| k.before.zip(k.after)).collect();
        let has_after = !both.is_empty();
        let pairs: Vec<(&Strike, &Strike)> = if has_after { both } else { keys.values().filter_map(KeyStrikes::best).map(|s| (s, s)).collect() };
        let away = |s: &Strike| self.curves.off(s).abs();
        let mean = |f: &dyn Fn(&(&Strike, &Strike)) -> f64| pairs.iter().map(f).sum::<f64>() / pairs.len().max(1) as f64;
        let count = |f: &dyn Fn(&(&Strike, &Strike)) -> bool| pairs.iter().filter(|p| f(p)).count();
        Difference {
            keys: pairs.len(),
            has_after,
            away: (mean(&|p| away(p.0)), mean(&|p| away(p.1))),
            in_tune: (count(&|p| away(p.0) <= IN_TUNE), count(&|p| away(p.1) <= IN_TUNE)),
            clean: (count(&|p| p.0.is_clean()), count(&|p| p.1.is_clean())),
        }
    }

    // ---- playing saved strikes ----

    /// Plays saved strikes one after another.
    fn play_list(&mut self, list: Vec<Next>, all: bool) {
        self.stop_clips();
        self.client.queue = list.into();
        self.client.all = all && !self.client.queue.is_empty();
        self.play_next();
    }
    pub(crate) fn play_strike(&mut self, id: &str) {
        let check = || self.store.checks.iter().find(|c| c.id == id).map(|c| c.upper);
        let Some(key) = self.store.strike(id).map(|s| s.key).or_else(check) else { return };
        if self.client.playing_strike() == Some(id) {
            return self.stop_clips();
        }
        self.play_list(vec![Next::Strike { id: id.to_owned(), key }], false);
    }
    fn play_next(&mut self) {
        self.client.revision += 1;
        self.client.rest_until = None;
        loop {
            match self.client.queue.pop_front() {
                None => {
                    self.client.playing = None;
                    self.client.all = false;
                    return;
                }
                Some(Next::Rest(seconds)) => {
                    self.client.playing = None;
                    self.client.rest_until = Some(self.now + 1000.0 * seconds);
                    return;
                }
                Some(Next::Strike { id, key }) => {
                    let (mut samples, rate) = match self.store.clip(&id) {
                        Found::Here(clip) if !clip.0.is_empty() => clip,
                        Found::Coming => return self.play_later(id, key),
                        Found::Missing if self.clip_on_its_way(&id) => return self.play_later(id, key),
                        _ => {
                            self.client.coming = None;
                            continue;
                        }
                    };
                    self.client.coming = None;
                    let peak = samples.iter().fold(0f32, |p, v| p.max(v.abs()));
                    let gain = if peak > 0.0 { (LOUD / peak).min(MOST_GAIN) } else { 1.0 };
                    samples.iter_mut().for_each(|v| *v *= gain);
                    self.client.playing = Some((id, key));
                    self.client.heard = Some(key);
                    self.play(Playing::Clip, samples, rate);
                    return;
                }
            }
        }
    }
    /// The sound isn't in hand yet: `client_tick` looks again.
    fn play_later(&mut self, id: String, key: u8) {
        self.client.queue.push_front(Next::Strike { id, key });
        self.client.playing = None;
        self.client.coming.get_or_insert(self.now);
    }
    /// Asks the server for a sound that isn't on this device. False once it can't come, which is said unless many are played in a row.
    fn clip_on_its_way(&mut self, id: &str) -> bool {
        let waited = self.client.coming.map_or(0.0, |since| self.now - since);
        let why = self.fetch_now(&format!("sound/{id}")).err().or((waited > LONGEST_WAIT).then(say::sound_no_connection));
        if let Some(why) = why.clone().filter(|_| !self.client.all) {
            self.notice = Some(why);
            self.stale = true;
        }
        why.is_none()
    }
    /// A clip is over: on to the next.
    pub(crate) fn clip_ended(&mut self) {
        if self.client.playing.is_some() {
            self.play_next();
        }
    }
    pub(crate) fn client_tick(&mut self) {
        if self.client.rest_until.is_some_and(|t| self.now >= t) {
            self.play_next();
            self.stale = true;
        }
        if self.client.coming.is_some() {
            self.play_next();
        }
    }
    pub(crate) fn stop_clips(&mut self) {
        self.client.queue.clear();
        self.client.all = false;
        self.client.rest_until = None;
        self.client.coming = None;
        self.client.revision += 1;
        if self.client.playing.take().is_some() && self.ear.playing() == Some(Playing::Clip) {
            self.ear.stop(self.now);
            self.effects.push(Effect::StopSound);
        }
    }
    /// What to play for a key in the chosen view.
    fn clips_of(&self, n: u8, strikes: &KeyStrikes, rest: f64) -> Vec<Next> {
        let play = |s: Option<&Strike>| s.map(|s| Next::Strike { id: s.id.clone(), key: n });
        let (before, after) = (play(strikes.before), play(strikes.after));
        match (self.store.settings.client_view.as_str(), before, after) {
            ("before", Some(b), _) => vec![b],
            ("after", _, Some(a)) => vec![a],
            ("both", Some(b), Some(a)) => vec![b, Next::Rest(rest), a],
            ("both", b, a) => b.or(a).into_iter().collect(),
            _ => Vec::new(),
        }
    }
    pub(crate) fn client_play_key(&mut self, n: u8) {
        self.client.heard = Some(n);
        self.client.revision += 1;
        let visit = self.client_visit();
        let list = self.store.by_key(&visit).get(&n).map_or(Vec::new(), |k| self.clips_of(n, k, 0.4));
        self.play_list(list, false);
    }
    pub(crate) fn client_play_all(&mut self) {
        if self.client.all {
            return self.stop_clips();
        }
        let visit = self.client_visit();
        let mut list = Vec::new();
        for (n, k) in self.store.by_key(&visit) {
            let one = self.clips_of(n, &k, 0.4);
            if !one.is_empty() {
                let rest = if one.len() > 1 { 0.8 } else { 0.25 };
                list.extend(one);
                list.push(Next::Rest(rest));
            }
        }
        self.play_list(list, true);
    }

    pub(crate) fn view_client(&self, s: &mut ClientState) {
        let piano = self.store.piano();
        let id = self.client_visit();
        let current = &self.store.visit().id;
        let d = self.difference(&id);
        s.title = piano.name.clone();
        let began = piano.visits.iter().find(|v| v.id == id).map_or(self.now, |v| v.began);
        s.subtitle = self.word(if d.has_after { say::client_tuned(began) } else { say::client_heard(began) });
        s.visits = piano
            .visits
            .iter()
            .rev()
            .map(|v| {
                let title = match () {
                    () if v.check => say::client_visit_check(v.began),
                    () if v.id == *current => say::client_visit_now(v.began),
                    () => Say::Date(v.began),
                };
                Choice { id: v.id.clone(), title: self.word(title), detail: String::new() }
            })
            .collect();
        s.visit = id.clone();
        s.view = self.store.settings.client_view.clone();
        (s.presenting, s.working) = (self.client.presenting, !self.client.presenting);
        (s.has, s.none) = (d.keys > 0, d.keys == 0);
        s.average_title = self.word(say::client_average());
        s.average = self.word(say::cents_size(number(d.away.1, 1)));
        s.within = self.word(say::part_of(d.in_tune.1, d.keys));
        s.clean = self.word(Say::Count(d.clean.1));
        if d.has_after {
            s.average_detail = self.word(say::client_average_was(number(d.away.0, 1)));
            s.within_detail = self.word(say::client_within_was(exactly(IN_TUNE), d.in_tune.0));
            s.clean_detail = self.word(say::client_clean_was(d.clean.0));
        } else {
            s.average_detail = self.word(say::client_average_before());
            s.within_detail = self.word(say::client_within(exactly(IN_TUNE)));
            s.clean_detail = self.word(say::client_clean());
        }
        s.play_title = self.word(if self.client.all { say::client_stop() } else { say::client_play_all() });
        s.play_icon = if self.client.all { Icon::Stop } else { Icon::Play };
        s.playing = self.word(match self.client.heard {
            None => say::client_tap(),
            Some(n) => {
                let keys = self.store.by_key(&id);
                let off = |s: Option<&Strike>| s.map(|s| cents(self.curves.off(s)));
                match keys.get(&n).map(|k| (off(k.before), off(k.after))) {
                    Some((Some(b), Some(a))) => say::client_key_both(n, b, a),
                    Some((Some(b), None)) => say::client_key_before(n, b),
                    Some((None, Some(a))) => say::client_key_after(n, a),
                    _ => say::client_key_none(n),
                }
            }
        });
        self.view_self_check(s);
    }
    /// How a key looks on the client's keyboard.
    pub(crate) fn client_tone(&self, k: &KeyStrikes) -> Option<Tone> {
        let s = match self.store.settings.client_view.as_str() {
            "before" => k.before,
            "after" => k.after,
            _ => k.best(),
        };
        s.map(|s| curves::tone(self.curves.off(s)))
    }
}
