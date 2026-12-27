//! Guided recordings to train and test the strike check with: continuous sound of real pianos, each take labelled with the key
//! that was asked for.
//!
//! The app asks for a key, and a take counts only when it reads as that key better than as its neighbours. Refused takes are
//! kept too, marked with the reason. Every sixth key is only for testing, in every part.

use crate::export::{Export, file_name};
use crate::generated::{RecordingState, Row, Tone};
use crate::store::read_record;
use crate::words::{Say, number, say};
use crate::{Core, Record};
use openpianotuner_dsp::{Segment, Stage, StrikeReading};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Recordings are kept at this rate, which holds the first three partials of C8.
const RATE: f64 = 32_000.0;
/// Samples in one saved piece: three seconds.
const PIECE: usize = 96_000;
// words-ok: only the export says it
const WRONG: &str = "not the key asked for";
/// After another key, this long in milliseconds for the right one to come before the take is given up. People often start from
/// the key before, or slip and strike again at once.
const SECOND_CHANCE: f64 = 2000.0;
/// Cents a take may read off and still be the key asked for.
const REACH: f64 = 55.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Silence,
    Talk,
    Strike,
    Pair,
    Release,
    Noise,
    Pin,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Item {
    act: Act,
    keys: [u8; 2],
    /// How hard, which strings, which sound or which interval, as takes and exports have it: always in English.
    how: &'static str,
    seconds: f64,
    waits_for_ready: bool,
}
impl Item {
    const fn new(act: Act, keys: [u8; 2], how: &'static str) -> Item {
        let seconds = match act {
            Act::Silence => 20.0,
            Act::Talk => 8.0,
            Act::Strike => 2.4,
            Act::Pair => 3.5,
            Act::Release => 7.0,
            Act::Noise => 6.5,
            Act::Pin => 40.0,
        };
        Item { act, keys, how, seconds, waits_for_ready: false }
    }
    const fn after_ready(self) -> Item {
        Item { waits_for_ready: true, ..self }
    }
    fn keys(&self) -> &[u8] {
        match self.act {
            Act::Silence | Act::Talk => &[],
            Act::Pair => &self.keys,
            _ => &self.keys[..1],
        }
    }
    fn names(&self) -> Vec<Say> {
        self.keys().iter().map(|k| Say::Key(*k)).collect()
    }
}
struct Part {
    id: &'static str,
    /// What exports call it, always in English.
    title: &'static str,
    items: Vec<Item>,
}

/// What the screen calls a part, and what it is for.
fn named(id: &str) -> (Say, Say) {
    match id {
        "sweep" => (say::recording_sweep(), say::recording_sweep_about()),
        "room" => (say::recording_room(), say::recording_room_about()),
        "ends" => (say::recording_ends(), say::recording_ends_about()),
        "octaves" => (say::recording_octaves(), say::recording_octaves_about()),
        "release" => (say::recording_release(), say::recording_release_about()),
        "noise" => (say::recording_noise(), say::recording_noise_about()),
        "checks" => (say::recording_checks(), say::recording_checks_about()),
        "unisons" => (say::recording_unisons(), say::recording_unisons_about()),
        _ => (say::recording_pins(), say::recording_pins_about()),
    }
}
// words-ok below: the export says these, in English in every language
fn parts() -> Vec<Part> {
    let one = |act, n: u8, how| Item::new(act, [n, 0], how);
    let ends = (1..=15).chain(76..=88);
    let intervals = [(4, "major third"), (5, "fourth"), (7, "fifth"), (9, "major sixth"), (16, "major tenth"), (28, "major seventeenth")];
    vec![
        Part { id: "sweep", title: "Every key once", items: (1..=88).map(|n| one(Act::Strike, n, "at a medium level")).collect() },
        Part { id: "room", title: "The room", items: vec![one(Act::Silence, 0, "")] },
        Part { id: "ends", title: "Bottom and top, soft and loud", items: ends.flat_map(|n| [one(Act::Strike, n, "softly"), one(Act::Strike, n, "loudly")]).collect() },
        Part { id: "octaves", title: "Octaves together", items: (0..13).map(|i| Item::new(Act::Pair, [4 + 6 * i, 16 + 6 * i], "octave")).collect() },
        Part { id: "release", title: "Hold, then let go", items: [4, 16, 28, 40, 49, 52, 64, 76].map(|n| one(Act::Release, n, "")).into() },
        Part {
            id: "noise",
            title: "Room sounds over a note",
            items: vec![one(Act::Noise, 16, "talk in a normal voice"), one(Act::Noise, 37, "clap your hands twice"), one(Act::Noise, 52, "knock on the case"), one(Act::Noise, 64, "rustle paper or jingle keys"), one(Act::Talk, 0, "")],
        },
        Part { id: "checks", title: "Check intervals", items: [33, 38].iter().flat_map(|lo| intervals.map(|(up, name)| Item::new(Act::Pair, [*lo, lo + up], name))).collect() },
        Part {
            id: "unisons",
            title: "One string, then all",
            items: [28, 49, 52, 64].iter().flat_map(|n| [one(Act::Strike, *n, "one string").after_ready(), one(Act::Strike, *n, "all strings").after_ready()]).collect(),
        },
        Part { id: "pins", title: "Turning a pin", items: [28, 49, 64, 76].map(|n| one(Act::Pin, n, "").after_ready()).into() },
    ]
}

/// One attempt at one item. Positions count samples from the start of the part's recording.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Take {
    item: usize,
    keys: Vec<u8>,
    how: String,
    /// `ok`, `unsure`, `again` or `skipped`, and why.
    status: String,
    why: String,
    from: usize,
    onset: Option<i64>,
    let_go: Option<usize>,
    to: usize,
    at: f64,
    source: String,
    /// `test` or `train`.
    split: String,
    /// What the engine read at the time.
    read: Value,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct PartState {
    next: usize,
    samples: usize,
    /// The recording itself, one piece after another: the id of each sound, and its samples.
    sounds: Vec<(String, usize)>,
    takes: Vec<Take>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Session {
    id: String,
    piano: String,
    began: f64,
    condition: String,
    app: String,
    a4: f64,
    targets: String,
    new_detector: bool,
    parts: BTreeMap<String, PartState>,
    changed: f64,
}
impl Session {
    fn sounds(&self) -> Vec<String> {
        self.parts.values().flat_map(|p| &p.sounds).map(|s| s.0.clone()).collect()
    }
}
/// A piece as versions before files were shared saved it: a record of its own with the sound in it. The session holds the list now, and the sounds are
/// files like all others (sounds.rs).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Piece {
    session: String,
    part: String,
    number: usize,
    #[serde(skip)]
    samples: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Ready,
    Go,
    Hold,
    LetGo,
    Noise,
}
struct Running {
    part: Part,
    at: usize,
    phase: Phase,
    /// When the current phase ends by itself.
    until: Option<f64>,
    tries: usize,
    /// Where this item starts in the recording.
    from: usize,
    resampler: Resampler,
    written: Vec<i16>,
    /// Samples recorded in this part, and where the stream stood when it was at some position of the engine's.
    recorded: usize,
    aligned: Option<(usize, i64, f64)>,
    /// The last three seconds, for the release check.
    recent: Vec<i16>,
    /// A strike that waits for the release or the room sound to finish.
    open: Option<Take>,
    /// Another key was struck. The take still counts if the right one follows before this time.
    wrong: Option<(Take, f64)>,
    let_go: Option<usize>,
    last: Option<(Vec<u8>, f64)>,
    message: (Say, Tone),
}

#[derive(Default)]
pub struct Recording {
    sessions: Vec<Session>,
    old: Vec<Piece>,
    now: Option<Running>,
}
impl Recording {
    pub fn is_running(&self) -> bool {
        self.now.is_some()
    }
    /// The first key of the item asked for.
    pub fn key(&self) -> Option<u8> {
        let r = self.now.as_ref()?;
        r.part.items.get(r.at)?.keys().first().copied()
    }
    pub fn restore(&mut self, r: &Record) {
        if r.key.starts_with("session/") {
            self.sessions.extend(read_record::<Session>(&r.text));
        } else if r.key.starts_with("piece/")
            && let Some(p) = read_record::<Piece>(&r.text)
        {
            self.old.push(Piece { samples: r.blob.len() / 2, ..p });
        }
    }
}

/// What the texts know a room sound by.
// words-ok below: as the export has them
fn noise(how: &str) -> &'static str {
    match how {
        "talk in a normal voice" => "talk",
        "clap your hands twice" => "clap",
        "knock on the case" => "knock",
        _ => "rustle",
    }
}
/// What the texts know the two keys of a pair by.
// words-ok below: as the export has them
fn interval(how: &'static str) -> &'static str {
    match how {
        "major third" => "third",
        "major sixth" => "sixth",
        "major tenth" => "tenth",
        "major seventeenth" => "seventeenth",
        same => same,
    }
}
fn loudness(sound: &[i16]) -> f64 {
    let energy: f64 = sound.iter().map(|v| (f64::from(*v) / 32768.0).powi(2)).sum();
    10.0 * (energy / sound.len().max(1) as f64 + 1e-12).log10()
}

impl Core {
    /// Puts the pieces of an earlier version into the lists of their sessions.
    pub(crate) fn recording_begin_list(&mut self) {
        let mut old = std::mem::take(&mut self.recording.old);
        old.sort_by_key(|p| p.number);
        let mut changed = std::collections::BTreeSet::new();
        for p in old {
            let id = format!("{}.{}.{}", p.session, p.part, p.number);
            let Some(state) = self.recording.sessions.iter_mut().find(|s| s.id == p.session).and_then(|s| s.parts.get_mut(&p.part)) else { continue };
            if !state.sounds.iter().any(|s| s.0 == id) {
                state.sounds.push((id, p.samples));
                changed.insert(p.session);
            }
        }
        for id in changed {
            self.save_session_by_id(&id);
        }
    }
    /// Another device may have gone on with a session.
    pub(crate) fn recordings_changed(&mut self) {
        let mut all: Vec<Session> = self.store.others("session").filter_map(read_record).collect();
        all.sort_by(|a, b| a.began.total_cmp(&b.began));
        self.recording.sessions = all;
    }
    fn save_session_by_id(&mut self, id: &str) {
        let key = format!("session/{id}");
        let now = self.store.stamp(&key);
        let Some(session) = self.recording.sessions.iter_mut().find(|s| s.id == id) else { return };
        session.changed = now;
        let session = session.clone();
        self.store.save_record(key, &session, Vec::new());
    }
    fn session(&mut self) -> &mut Session {
        let piano = self.store.piano().id.clone();
        let at = self.recording.sessions.iter().rposition(|s| s.piano == piano).unwrap_or_else(|| {
            self.recording_new_session();
            self.recording.sessions.len() - 1
        });
        &mut self.recording.sessions[at]
    }
    fn known_session(&self) -> Option<&Session> {
        let piano = &self.store.piano().id;
        self.recording.sessions.iter().rfind(|s| s.piano == *piano)
    }
    pub(crate) fn recording_new_session(&mut self) {
        self.store.change_this_piano(|_| {}); // a piano with recordings isn't an untouched one
        let set = self.store.settings.clone();
        let session = Session {
            id: self.store.new_id(),
            piano: set.piano,
            began: self.now,
            condition: "unknown".into(),
            app: self.device.app.clone(),
            a4: self.store.aims().a4,
            targets: crate::curves::Table::from_id(&self.store.aims().curve).map_or("measured", |t| t.id()).into(),
            new_detector: !set.old_detector,
            ..Session::default()
        };
        self.recording.sessions.push(session);
        self.save_session();
    }
    fn save_session(&mut self) {
        let id = self.session().id.clone();
        self.save_session_by_id(&id);
    }
    pub(crate) fn recording_condition(&mut self, value: String) {
        self.session().condition = value;
        self.save_session();
    }
    pub(crate) fn recording_start(&mut self, id: &str) {
        let Some(part) = parts().into_iter().find(|p| p.id == id) else { return };
        self.recording_pause();
        self.stop_following();
        self.stop_clips();
        let state = self.session().parts.entry(id.to_owned()).or_default().clone();
        // a finished part starts again from the top; what it has stays
        let at = if state.next >= part.items.len() { 0 } else { state.next };
        self.recording.now = Some(Running {
            part,
            at,
            phase: Phase::Go,
            until: None,
            tries: 0,
            from: state.samples,
            resampler: Resampler::new(self.ear.rate),
            written: Vec::with_capacity(PIECE),
            recorded: state.samples,
            aligned: None,
            recent: Vec::new(),
            open: None,
            wrong: None,
            let_go: None,
            last: None,
            message: (Say::Nothing, Tone::Secondary),
        });
        self.recording_begin();
    }
    /// Stops for now; the part goes on from here later.
    pub(crate) fn recording_pause(&mut self) {
        if self.recording.now.is_none() {
            return;
        }
        self.write_piece();
        let Some(r) = self.recording.now.take() else { return };
        self.session().parts.entry(r.part.id.to_owned()).or_default().next = r.at;
        self.save_session();
    }
    fn write_piece(&mut self) {
        let Some(r) = &mut self.recording.now else { return };
        if r.written.is_empty() {
            return;
        }
        let sound: Vec<u8> = r.written.drain(..).flat_map(i16::to_le_bytes).collect();
        let (id, n) = (r.part.id.to_owned(), sound.len() / 2);
        let piece = self.store.new_id();
        self.store.keep_sound(&piece, &sound, RATE);
        let state = self.session().parts.entry(id).or_default();
        state.sounds.push((piece, n));
        state.samples += n;
        self.save_session();
    }
    /// Records sound, just before the engine hears it.
    pub(crate) fn record_sound(&mut self, samples: &[f32], rate: f64) {
        let position = self.ear.detector.ring().position();
        let Some(r) = &mut self.recording.now else { return };
        if (r.resampler.rate - rate).abs() > 0.5 {
            r.resampler = Resampler::new(rate);
            r.aligned = None;
        }
        r.aligned.get_or_insert((r.recorded, position, rate));
        let first = r.written.len();
        r.resampler.push(samples, &mut r.written);
        r.recorded += r.written.len() - first;
        r.recent.extend_from_slice(&r.written[first..]);
        let extra = r.recent.len().saturating_sub(PIECE);
        r.recent.drain(..extra);
        if r.written.len() >= PIECE {
            self.write_piece();
        }
    }

    fn recording_begin(&mut self) {
        let Some(r) = &mut self.recording.now else { return };
        let Some(item) = r.part.items.get(r.at) else {
            let title = named(r.part.id).0;
            self.recording_pause();
            self.notice = Some(say::recording_all(title));
            return;
        };
        r.phase = if item.waits_for_ready { Phase::Ready } else { Phase::Go };
        r.until = None;
        if !item.waits_for_ready {
            self.recording_go();
        }
        self.test_follows_screen();
    }
    fn recording_go(&mut self) {
        let now = self.now;
        let Some(r) = &mut self.recording.now else { return };
        let item = r.part.items[r.at];
        r.phase = Phase::Go;
        if item.waits_for_ready || !matches!(item.act, Act::Strike | Act::Pair) {
            r.from = r.recorded;
        }
        r.until = matches!(item.act, Act::Silence | Act::Talk | Act::Pin).then_some(now + 1000.0 * item.seconds);
    }
    pub(crate) fn recording_ready(&mut self) {
        if self.recording.now.as_ref().is_some_and(|r| r.phase == Phase::Ready) {
            self.recording_go();
        }
    }
    pub(crate) fn recording_done(&mut self) {
        let pinning = self.recording.now.as_ref().is_some_and(|r| r.phase == Phase::Go && r.part.items[r.at].act == Act::Pin);
        if pinning {
            self.finish_take(Take { status: "ok".into(), ..Take::default() });
        }
    }
    pub(crate) fn recording_skip(&mut self) {
        self.finish_take(Take { status: "skipped".into(), ..Take::default() });
    }
    /// Writes a take down, and asks for the next item or for the same one again.
    fn finish_take(&mut self, take: Take) {
        // words-ok: as the export says it in every language
        let (now, source) = (self.now, if self.ear.mic_on { "microphone" } else { "test piano" });
        let Some(r) = &mut self.recording.now else { return };
        r.wrong = None;
        let Some(item) = r.part.items.get(r.at) else { return };
        let keys = item.keys().to_vec();
        let split = if keys.is_empty() { "halves" } else if keys[0] % 6 == 3 { "test" } else { "train" };
        let take = Take { item: r.at, how: item.how.into(), from: r.from, to: r.recorded, at: now, source: source.into(), split: split.into(), keys, ..take };
        let again = take.status == "again";
        if again {
            r.tries += 1;
            r.from = r.recorded;
        } else {
            r.at += 1;
            r.tries = 0;
            // the next strike may already have come while this one was read
            let quick = take.onset.filter(|_| matches!(item.act, Act::Strike | Act::Pair));
            r.from = quick.map_or(r.recorded, |on| (on.max(0) as usize + (0.25 * RATE) as usize).min(r.recorded));
        }
        let (id, next) = (r.part.id.to_owned(), r.at);
        let state = self.session().parts.entry(id).or_default();
        state.next = next;
        state.takes.push(take);
        self.save_session();
        if again { self.recording_go() } else { self.recording_begin() }
    }
    pub(crate) fn recording_tick(&mut self) {
        let now = self.now;
        let Some(r) = &mut self.recording.now else { return };
        if let Some((take, _)) = r.wrong.take_if(|w| now >= w.1) {
            self.stale = true;
            return self.finish_take(take);
        }
        if r.until.is_none_or(|t| now < t) {
            return;
        }
        r.until = None;
        self.stale = true;
        match r.phase {
            Phase::Hold => {
                r.phase = Phase::LetGo;
                r.let_go = Some(r.recorded);
                r.until = Some(now + 1500.0);
            }
            Phase::LetGo => {
                let let_go = r.let_go.unwrap_or(r.recorded);
                let part = |from: f64, to: f64| {
                    let at = |s: f64| {
                        let sample = let_go as f64 + s * RATE;
                        (r.recent.len() as f64 - (r.recorded as f64 - sample)).clamp(0.0, r.recent.len() as f64) as usize
                    };
                    loudness(&r.recent[at(from)..at(to)])
                };
                let drop = part(-0.45, -0.1) - part(0.6, 1.1);
                let mut take = r.open.take().unwrap_or_default();
                take.let_go = Some(let_go);
                if drop < 6.0 {
                    // words-ok: as the export says it in every language
                    take.why = format!("the dampers were not heard, {drop:.1} dB");
                    take.status = if r.tries < 1 { "again".into() } else { "unsure".into() };
                    r.message = (say::recording_no_dampers(), Tone::Near);
                }
                self.finish_take(take);
            }
            Phase::Noise => {
                let take = r.open.take().unwrap_or_default();
                self.finish_take(take);
            }
            Phase::Go | Phase::Ready => self.finish_take(Take { status: "ok".into(), ..Take::default() }),
        }
    }

    /// Reads a take as a key; good only when the key fits better than both its neighbours.
    fn read_take(&mut self, segment: &Segment, n: u8, alone: bool) -> (Option<StrikeReading>, bool) {
        let mut read = |n: i32| u8::try_from(n).ok().filter(|n| (1..=88).contains(n)).and_then(|n| self.read_as(segment, n));
        let r = read(i32::from(n));
        let off = |r: &Option<StrikeReading>| r.as_ref().map_or(999.0, |r| r.cents.abs());
        let own = off(&r);
        let good = own < REACH && (!alone || (own < off(&read(i32::from(n) - 1)) && own < off(&read(i32::from(n) + 1))));
        (r, good)
    }
    pub(crate) fn recording_strike(&mut self, strike: openpianotuner_dsp::Strike) {
        let segment = &strike.segment;
        let now = self.now;
        let Some(r) = &self.recording.now else { return };
        let Some(&item) = r.part.items.get(r.at) else { return };
        if segment.info.stage == Stage::Early || r.phase != Phase::Go || matches!(item.act, Act::Silence | Act::Talk | Act::Pin) {
            return;
        }
        let onset = r.aligned.map_or(r.recorded as i64, |(out, position, rate)| out as i64 + ((segment.info.onset - position) as f64 * RATE / rate).round() as i64);
        if onset < r.from as i64 - (0.05 * RATE) as i64 {
            return; // struck before this item was asked for
        }
        let (tries, last) = (r.tries, r.last.clone());
        let peak = segment.audio.iter().fold(0f32, |p, v| p.max(v.abs()));
        let judged = strike.analysis.judgement.as_ref().map(|j| (j.key.number() as u8, j.probability));
        let sure = judged.map_or(0.0, |j| j.1);
        if sure < 0.3 && peak < 0.01 {
            return; // a bump, or the tail of a ring
        }
        let reads: Vec<(Option<StrikeReading>, bool)> = item.keys().iter().map(|n| self.read_take(segment, *n, item.act != Act::Pair)).collect();
        let good = reads.iter().all(|r| r.1);
        let near = reads.iter().all(|r| r.0.as_ref().is_some_and(|r| r.cents.abs() < REACH));
        if !good && judged.zip(last).is_some_and(|((n, _), (keys, at))| keys.contains(&n) && now - at < 4000.0) {
            return; // the key before, still ringing
        }
        let read: Vec<Value> = reads.iter().map(|(r, good)| r.as_ref().map_or(Value::Null, |r| json!({ "cents": r.cents, "sigma": r.sigma, "good": good }))).collect();
        let read = json!({ "heard": judged.map(|j| j.0), "sure": sure, "as": read, "peak": peak });
        let take = |status: &str, why: &str| Take { status: status.into(), why: why.into(), onset: Some(onset), read: read.clone(), ..Take::default() };
        let heard = judged.filter(|j| strike.analysis.is_accepted() && !item.keys().contains(&j.0) && j.1 >= 0.9).map(|j| j.0);
        // The reading alone can't tell: a key an octave or a fifth away lands on the partials of the key asked for. Two keys
        // together do sound like one far below, so there it says nothing.
        let good = good && !(tries < 2 && item.act != Act::Pair && heard.is_some());
        // Hearing the key asked for settles it, even where its reading is off, as in the lowest and highest octaves of an untuned
        // piano. Less than sure, or with only one of two keys read, it is taken the second time.
        let right = judged.is_some_and(|j| item.keys().contains(&j.0)) && (item.act != Act::Pair || reads.iter().any(|r| r.1));
        let good = good || right && item.act != Act::Pair && sure >= 0.9;
        if !right && !near && peak < 0.01 {
            return; // a noise in the room
        }
        let refused = if peak >= 0.98 {
            Some(("clipped", say::recording_too_loud()))
        } else if (good || right) && peak < 0.004 {
            // words-ok: as the export says it in every language
            Some(("too quiet", say::recording_too_quiet()))
        } else if good || right && tries >= 1 {
            None
        } else if heard.is_none() && sure < 0.5 && !near {
            return;
        } else if tries >= 2 && near && heard.is_none() {
            None
        } else {
            Some((WRONG, heard.map_or_else(|| say::recording_not_clear(item.names()), |h| say::recording_other_key(h, item.names()))))
        };
        if let Some((why, message)) = refused {
            let take = take("again", why);
            if let Some(r) = &mut self.recording.now {
                r.message = (message, Tone::Near);
                if why == WRONG {
                    self.stale = true;
                    r.wrong = Some((take, now + SECOND_CHANCE));
                    return;
                }
            }
            return self.finish_take(take);
        }
        let mut take = take(if good { "ok" } else { "unsure" }, "");
        let Some(r) = &mut self.recording.now else { return };
        if r.wrong.take().is_some() {
            // what came before belongs to the other key
            // words-ok: as the export says it in every language
            take.why = "another key came first".into();
            r.from = r.from.max((onset - (0.1 * RATE) as i64).max(0) as usize);
        }
        r.last = Some((item.keys().to_vec(), now));
        r.message = if good { (say::recording_got(item.names()), Tone::Good) } else { (say::recording_got_unsure(item.names()), Tone::Near) };
        match item.act {
            Act::Release => (r.phase, r.until, r.open) = (Phase::Hold, Some(now + 4000.0 - 1000.0 * segment.audio.len() as f64 / self.ear.rate), Some(take)),
            Act::Noise => (r.phase, r.until, r.open) = (Phase::Noise, Some(now + 4500.0), Some(take)),
            _ => self.finish_take(take),
        }
    }

    pub(crate) fn recording_export(&mut self) {
        self.write_piece();
        let Some(session) = self.known_session() else { return };
        let ids = session.sounds();
        self.gather(Export::Recording, ids);
    }
    pub(crate) fn hand_over_recording(&mut self) {
        let Some(session) = self.known_session().cloned() else { return };
        let mut sound = Vec::new();
        for (part, state) in &session.parts {
            let mut from = 0;
            for (number, (id, samples)) in state.sounds.iter().enumerate() {
                sound.push(json!({ "part": part, "number": number, "from": from, "samples": self.gathered(id) }));
                from += samples;
            }
        }
        let protocol: Vec<Value> = parts().iter().map(|p| json!({ "id": p.id, "title": p.title, "items": p.items.iter().map(|i| json!({ "act": format!("{:?}", i.act), "keys": i.keys(), "how": i.how })).collect::<Vec<_>>() })).collect();
        let about = json!({
            "format": "open-piano-tuner-recordings", "version": 1, "app": self.device.app, "exported": self.now,
            // words-ok: for whoever reads the file
            "sound": { "rate": RATE, "samples": "16-bit, low byte first, base64" },
            // words-ok: the same
            "split": "Takes whose first key leaves 3 when divided by 6 are for testing; of the room, the second half is.",
            "protocol": protocol, "session": session,
        });
        let name = file_name("recordings", &self.store.piano().name, &crate::words::stamp(self.now, self.device.minutes_from_utc));
        self.hand_over(&name, &about, vec![("pieces", sound)]);
    }

    pub(crate) fn view_recording(&self, s: &mut RecordingState) {
        let session = self.known_session();
        let all = parts();
        let done = |p: &Part| {
            let takes = session.and_then(|s| s.parts.get(p.id)).map_or(&[][..], |p| &p.takes);
            takes.iter().filter(|t| t.status == "ok" || t.status == "unsure").map(|t| t.item).collect::<std::collections::BTreeSet<_>>().len()
        };
        let finished = all.iter().filter(|p| done(p) >= p.items.len()).count();
        s.session = self.word(session.map_or_else(say::recording_no_session, |x| say::recording_session(x.began, finished, all.len())));
        s.condition = session.map_or("unknown".into(), |x| x.condition.clone());
        s.parts = all
            .iter()
            .map(|p| {
                let (n, of) = (done(p), p.items.len());
                let seconds: f64 = p.items.iter().map(|i| i.seconds).sum();
                let (title, about) = named(p.id);
                let detail = if seconds < 60.0 { say::recording_part_seconds(seconds.round() as usize, about) } else { say::recording_part_minutes((seconds / 60.0).ceil() as usize, about) };
                Row {
                    id: p.id.into(),
                    title: self.word(title),
                    detail: self.word(detail),
                    trailing: self.word(say::part_of(n, of)),
                    tone: if n >= of { Tone::Good } else { Tone::Plain },
                    badge: if n >= of { self.word(say::recording_part_done()) } else { String::new() },
                    selected: false,
                    heading: false,
                }
            })
            .collect();
        let takes = session.map_or(0, |x| x.parts.values().map(|p| p.takes.len()).sum());
        let bytes = session.and_then(|x| self.store.sound_bytes_of(&x.sounds()));
        s.total = self.word(match bytes {
            _ if takes == 0 => say::recording_start(),
            Some(bytes) => say::two_facts(say::takes(takes), crate::pianos::megabytes(bytes)),
            None => say::takes(takes), // recorded on another device
        });
        let r = self.recording.now.as_ref();
        (s.running, s.idle) = (r.is_some(), r.is_none());
        let Some((r, item)) = r.and_then(|r| Some((r, r.part.items.get(r.at)?))) else {
            for words in [&mut s.big, &mut s.how, &mut s.progress, &mut s.message] {
                words.clear();
            }
            (s.message_tone, s.needs_ready, s.needs_done) = (Tone::Secondary, false, false);
            return;
        };
        let left: f64 = r.part.items[r.at..].iter().map(|i| i.seconds).sum();
        let (title, n, of) = (named(r.part.id).0, r.at + 1, r.part.items.len());
        s.progress = self.word(if left < 60.0 { say::recording_left_seconds(title, n, of, number(left, 0)) } else { say::recording_left_minutes(title, n, of, number((left / 60.0).ceil(), 0)) });
        s.big = self.word(match item.act {
            Act::Silence => say::recording_quiet(),
            Act::Talk => say::recording_talk(),
            _ => Say::List(item.names()),
        });
        let key = item.keys[0];
        s.how = self.word(match (item.act, r.phase) {
            (Act::Silence, _) => say::recording_do_quiet(),
            (Act::Talk, _) => say::recording_do_talk(),
            (Act::Strike, _) if item.how == "one string" => say::recording_do_one_string(key), // words-ok: as the export says it in every language
            (Act::Strike, _) if item.how == "all strings" => say::recording_do_all_strings(key),
            (Act::Strike, _) => say::recording_do_strike(match item.how {
                "softly" => "softly",
                "loudly" => "loudly",
                _ => "medium",
            }),
            (Act::Pair, _) => say::recording_do_pair(interval(item.how)),
            (Act::Release, Phase::Hold) => say::recording_do_hold(),
            (Act::Release, Phase::LetGo) => say::recording_do_let_go(),
            (Act::Release, _) => say::recording_do_release(),
            (Act::Noise, Phase::Noise) => say::recording_do_noise_now(noise(item.how)),
            (Act::Noise, _) => say::recording_do_noise(noise(item.how)),
            (Act::Pin, Phase::Ready) => say::recording_do_pin_ready(key),
            (Act::Pin, _) => say::recording_do_pin(),
        });
        let (message, tone) = match (r.until, item.act) {
            _ if !self.ear.is_open() => (say::recording_listen(), Tone::Accent),
            (Some(until), Act::Silence | Act::Talk | Act::Pin) => (say::recording_countdown(number(((until - self.now) / 1000.0).ceil().max(0.0), 0)), Tone::Secondary),
            _ => r.message.clone(),
        };
        (s.message, s.message_tone) = (self.word(message), tone);
        s.needs_ready = r.phase == Phase::Ready;
        s.needs_done = item.act == Act::Pin && r.phase == Phase::Go;
    }
}

/// Changes the sample rate with a windowed sinc over 32 samples.
struct Resampler {
    rate: f64,
    table: Vec<f32>,
    held: Vec<f32>,
    /// Where the next output sample falls in `held`.
    at: f64,
}
impl Resampler {
    const REACH: usize = 16;
    const PHASES: usize = 256;

    fn new(rate: f64) -> Resampler {
        let cut = (RATE / rate).min(1.0) * 0.9;
        let width = 2 * Resampler::REACH;
        let table = (0..Resampler::PHASES * width)
            .map(|i| {
                let (phase, k) = (i / width, i % width);
                let d = k as f64 - Resampler::REACH as f64 + 1.0 - phase as f64 / Resampler::PHASES as f64;
                let x = std::f64::consts::PI * d;
                let window = 0.5 + 0.5 * (x / Resampler::REACH as f64).cos();
                let sinc = if d.abs() < 1e-9 { 1.0 } else { (cut * x).sin() / (cut * x) };
                if d.abs() >= Resampler::REACH as f64 { 0.0 } else { (cut * sinc * window) as f32 }
            })
            .collect();
        Resampler { rate, table, held: vec![0.0; width], at: width as f64 }
    }
    fn push(&mut self, x: &[f32], out: &mut Vec<i16>) {
        self.held.extend_from_slice(x);
        let width = 2 * Resampler::REACH;
        while self.at as usize + Resampler::REACH < self.held.len() {
            let i = self.at as usize;
            let phase = (((self.at - i as f64) * Resampler::PHASES as f64).round() as usize).min(Resampler::PHASES - 1);
            let from = i + 1 - Resampler::REACH;
            let v: f32 = self.held[from..from + width].iter().zip(&self.table[phase * width..]).map(|(a, b)| a * b).sum();
            out.push((v.clamp(-1.0, 1.0) * 32767.0) as i16);
            self.at += self.rate / RATE;
        }
        let gone = self.held.len() - width;
        self.held.drain(..gone);
        self.at -= gone as f64;
    }
}
