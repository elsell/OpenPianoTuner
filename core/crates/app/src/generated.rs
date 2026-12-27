// Generated from design/. Change it there, then run `npm run generate`.
#![cfg_attr(rustfmt, rustfmt_skip)]
//! The live state every screen can show, and every action a control can ask for.

use crate::json::{Args, Object, write_value};

/// What a value means, which is the only way to give it a colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tone {
    #[default]
    Plain,
    Secondary,
    Muted,
    Accent,
    Good,
    Near,
    Off,
}
impl Tone {
    pub const ALL: [Tone; 7] = [Tone::Plain, Tone::Secondary, Tone::Muted, Tone::Accent, Tone::Good, Tone::Near, Tone::Off];
    pub fn word(self) -> &'static str {
        match self {
            Tone::Plain => "plain",
            Tone::Secondary => "secondary",
            Tone::Muted => "muted",
            Tone::Accent => "accent",
            Tone::Good => "good",
            Tone::Near => "near",
            Tone::Off => "off",
        }
    }
    pub fn from_word(word: &str) -> Option<Tone> {
        Tone::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// The icons a control can carry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Icon {
    #[default]
    Sweep,
    Tune,
    Check,
    Octave,
    Client,
    Settings,
    Piano,
    Previous,
    Next,
    Mic,
    MicOff,
    Lock,
    Unlock,
    Play,
    Stop,
    Add,
    Share,
    More,
    Restart,
    Close,
    Down,
    CheckMark,
    Warning,
    Info,
    Methods,
    Plan,
    History,
    Test,
    Larger,
    Smaller,
    Whole,
    Gift,
    Account,
}
impl Icon {
    pub const ALL: [Icon; 33] = [Icon::Sweep, Icon::Tune, Icon::Check, Icon::Octave, Icon::Client, Icon::Settings, Icon::Piano, Icon::Previous, Icon::Next, Icon::Mic, Icon::MicOff, Icon::Lock, Icon::Unlock, Icon::Play, Icon::Stop, Icon::Add, Icon::Share, Icon::More, Icon::Restart, Icon::Close, Icon::Down, Icon::CheckMark, Icon::Warning, Icon::Info, Icon::Methods, Icon::Plan, Icon::History, Icon::Test, Icon::Larger, Icon::Smaller, Icon::Whole, Icon::Gift, Icon::Account];
    pub fn word(self) -> &'static str {
        match self {
            Icon::Sweep => "sweep",
            Icon::Tune => "tune",
            Icon::Check => "check",
            Icon::Octave => "octave",
            Icon::Client => "client",
            Icon::Settings => "settings",
            Icon::Piano => "piano",
            Icon::Previous => "previous",
            Icon::Next => "next",
            Icon::Mic => "mic",
            Icon::MicOff => "micOff",
            Icon::Lock => "lock",
            Icon::Unlock => "unlock",
            Icon::Play => "play",
            Icon::Stop => "stop",
            Icon::Add => "add",
            Icon::Share => "share",
            Icon::More => "more",
            Icon::Restart => "restart",
            Icon::Close => "close",
            Icon::Down => "down",
            Icon::CheckMark => "check_mark",
            Icon::Warning => "warning",
            Icon::Info => "info",
            Icon::Methods => "methods",
            Icon::Plan => "plan",
            Icon::History => "history",
            Icon::Test => "test",
            Icon::Larger => "larger",
            Icon::Smaller => "smaller",
            Icon::Whole => "whole",
            Icon::Gift => "gift",
            Icon::Account => "account",
        }
    }
    pub fn from_word(word: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// Every screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Screen {
    #[default]
    Account,
    Advanced,
    Check,
    Checks,
    Client,
    LastTuning,
    Methods,
    MoveStrikes,
    NewPiano,
    NewPianos,
    News,
    Octave,
    Piano,
    PianoSettings,
    PitchRaise,
    Plan,
    Recording,
    SelfCheck,
    Settings,
    Steps,
    Stiffness,
    Sweep,
    Temperament,
    TestPiano,
    Tune,
}
impl Screen {
    pub const ALL: [Screen; 25] = [Screen::Account, Screen::Advanced, Screen::Check, Screen::Checks, Screen::Client, Screen::LastTuning, Screen::Methods, Screen::MoveStrikes, Screen::NewPiano, Screen::NewPianos, Screen::News, Screen::Octave, Screen::Piano, Screen::PianoSettings, Screen::PitchRaise, Screen::Plan, Screen::Recording, Screen::SelfCheck, Screen::Settings, Screen::Steps, Screen::Stiffness, Screen::Sweep, Screen::Temperament, Screen::TestPiano, Screen::Tune];
    pub fn word(self) -> &'static str {
        match self {
            Screen::Account => "account",
            Screen::Advanced => "advanced",
            Screen::Check => "check",
            Screen::Checks => "checks",
            Screen::Client => "client",
            Screen::LastTuning => "lastTuning",
            Screen::Methods => "methods",
            Screen::MoveStrikes => "moveStrikes",
            Screen::NewPiano => "newPiano",
            Screen::NewPianos => "newPianos",
            Screen::News => "news",
            Screen::Octave => "octave",
            Screen::Piano => "piano",
            Screen::PianoSettings => "pianoSettings",
            Screen::PitchRaise => "pitchRaise",
            Screen::Plan => "plan",
            Screen::Recording => "recording",
            Screen::SelfCheck => "selfCheck",
            Screen::Settings => "settings",
            Screen::Steps => "steps",
            Screen::Stiffness => "stiffness",
            Screen::Sweep => "sweep",
            Screen::Temperament => "temperament",
            Screen::TestPiano => "testPiano",
            Screen::Tune => "tune",
        }
    }
    pub fn from_word(word: &str) -> Option<Screen> {
        Screen::ALL.into_iter().find(|v| v.word() == word)
    }
}
impl Screen {
    /// It listens to the piano, so it only ever changes with the app.
    pub fn is_live(self) -> bool {
        matches!(self, Screen::Check | Screen::Client | Screen::Octave | Screen::Recording | Screen::SelfCheck | Screen::Sweep | Screen::Tune)
    }
}
/// What a pack of newer screens has to say to be for this app, and what the screens and words are that it came with (design/src/pack.ts).
pub const FITS: &str = "dbc571052e880c40";
pub const HASH: &str = "a66c8ece3eea2285";
/// What a screen can name: components, actions and live values, by the field that names them.
pub const NAMES: [(&str, &[&str]); 3] = [
    ("type", &["row", "split", "panel", "section", "text", "stat", "badge", "banner", "empty", "button", "choice", "toggle", "slider", "numberField", "textField", "link", "list", "status", "reading", "graphs", "graph", "drawing"]),
    ("do", &["app.open", "app.close", "app.tab", "app.toggleMic", "app.showWrongPiano", "app.clearNotice", "piano.open", "piano.setNewName", "piano.setNewPlainLow", "piano.add", "piano.setName", "piano.setPlainLow", "piano.setA4", "piano.export", "piano.askNewVisit", "piano.cancelNewVisit", "piano.startVisit", "piano.toggleMoveGroup", "piano.setMoveTo", "piano.move", "piano.keepStrikes", "tune.step", "tune.toggleLock", "tune.stopFollowing", "tune.setWave", "tune.skipSweep", "tune.sweepFirst", "tune.check", "tune.pickKey", "tune.slideKey", "tune.playStrike", "tune.banner", "tune.nextStep", "tune.previousStep", "tune.showGraph", "tune.sizeGraph", "tune.tapGraph", "tune.zoomGraph", "tune.wholeGraph", "sweep.setPass", "sweep.pickKey", "sweep.slideKey", "sweep.restart", "sweep.redoWeak", "sweep.skip", "sweep.lockCurve", "sweep.unlockCurve", "check.step", "check.pickKey", "check.slideKey", "check.setInterval", "check.setOffBy", "check.strike", "check.play", "octave.setTestKey", "octave.setTestWidth", "octave.strike", "client.setVisit", "client.setView", "client.present", "client.stopPresenting", "client.pickKey", "client.pickPlot", "client.playAll", "client.startSelfCheck", "client.stopSelfCheck", "client.skipKey", "client.sendSelfCheck", "client.openSelfCheck", "methods.setCurve", "methods.setShowSweep", "methods.setKeyboardFit", "methods.setStringFit", "methods.reset", "plan.setTemperament", "plan.setRaise", "plan.setCap", "plan.setKind", "plan.setOrder", "plan.reset", "steps.go", "settings.setA4", "settings.setCurve", "settings.setTemperament", "settings.setTheme", "settings.setLanguage", "settings.setKeyNames", "settings.setTestPiano", "settings.setNewDetector", "settings.setServer", "settings.signIn", "settings.signOut", "settings.sync", "test.setKey", "test.setStrings", "test.setOff", "test.setSpread", "test.strike", "test.closer", "test.next", "test.noise", "test.stop", "recording.setCondition", "recording.newSession", "recording.start", "recording.pause", "recording.ready", "recording.done", "recording.skip", "recording.export"]),
    ("state", &["app.micOn", "app.micTitle", "app.micIcon", "app.notice", "app.hasNotice", "app.testPiano", "piano.name", "piano.visit", "piano.list", "piano.newName", "piano.newPlainLow", "piano.newPlainLowOptions", "piano.canAdd", "piano.rename", "piano.a4", "piano.strings", "piano.plainLow", "piano.plainLowOptions", "piano.visitInfo", "piano.askNewVisit", "piano.wrongPiano", "piano.hasWrongPiano", "piano.moveIntro", "piano.moveGroups", "piano.moveTo", "piano.moveToOptions", "piano.canMove", "tune.word", "tune.why", "tune.tone", "tune.strong", "tune.progress", "tune.letter", "tune.accidental", "tune.octave", "tune.noteTone", "tune.cents", "tune.centsTone", "tune.centsDetail", "tune.following", "tune.unison", "tune.unisonTone", "tune.target", "tune.ring", "tune.wave", "tune.waveDetail", "tune.isTrace", "tune.isBeats", "tune.locked", "tune.lockTitle", "tune.lockIcon", "tune.keysSummary", "tune.graph", "tune.graphBig", "tune.graphZoomed", "tune.curveDetail", "tune.keyDetail", "tune.timeDetail", "tune.spectrumDetail", "tune.partialsDetail", "tune.stiffnessDetail", "tune.soundDetail", "tune.filteredDetail", "tune.risesDetail", "tune.decisionsDetail", "tune.traceDetail", "tune.beatsDetail", "tune.history", "tune.banner", "tune.bannerButton", "tune.bannerTone", "tune.hasBanner", "tune.needsSweep", "tune.isOpen", "tune.sweepWhy", "tune.sweepButton", "tune.checkTitle", "tune.hasCheck", "tune.step", "tune.hasStep", "tune.decisions", "sweep.pass", "sweep.count", "sweep.time", "sweep.perKey", "sweep.key", "sweep.keyState", "sweep.keyTone", "sweep.partials", "sweep.stiffness", "sweep.fit", "sweep.tries", "sweep.message", "sweep.messageTone", "sweep.stiffnessTitle", "sweep.curveTitle", "sweep.curveState", "sweep.curveTone", "sweep.locked", "sweep.unlocked", "sweep.canLock", "sweep.hasWeak", "check.key", "check.keyDetail", "check.intervals", "check.interval", "check.title", "check.expected", "check.heard", "check.heardTone", "check.sure", "check.verdict", "check.verdictTone", "check.offBy", "check.offByShown", "check.saved", "octave.name", "octave.width", "octave.widthTone", "octave.widthDetail", "octave.stage", "octave.stageTone", "octave.verdict", "octave.pairs", "octave.guide", "octave.has", "octave.none", "octave.log", "octave.testKey", "octave.testWidth", "octave.testWidthShown", "client.title", "client.subtitle", "client.visit", "client.visits", "client.view", "client.presenting", "client.working", "client.averageTitle", "client.average", "client.averageDetail", "client.within", "client.withinDetail", "client.clean", "client.cleanDetail", "client.has", "client.none", "client.playing", "client.playTitle", "client.playIcon", "client.selfTitle", "client.selfProgress", "client.selfKey", "client.selfWhere", "client.selfMessage", "client.selfTone", "client.selfRunning", "client.selfDone", "client.selfResults", "client.selfCanSend", "methods.curve", "methods.curveOptions", "methods.curveText", "methods.keyboardFit", "methods.keyboardFitOptions", "methods.keyboardFitText", "methods.stringFit", "methods.stringFitOptions", "methods.stringFitText", "methods.showSweep", "methods.hasSweep", "methods.sweepDetail", "methods.curveName", "methods.changed", "plan.temperament", "plan.temperamentOptions", "plan.temperamentName", "plan.temperamentText", "plan.temperamentGraph", "plan.temperamentCents", "plan.raise", "plan.raiseOptions", "plan.raiseName", "plan.raiseText", "plan.raiseGraph", "plan.raiseOn", "plan.cap", "plan.kind", "plan.raiseWarning", "plan.hasRaiseWarning", "plan.order", "plan.orderOptions", "plan.orderText", "plan.changed", "steps.title", "steps.list", "last.headline", "last.summary", "last.has", "last.none", "last.methods", "settings.a4", "settings.curve", "settings.temperament", "settings.temperamentOptions", "settings.theme", "settings.language", "settings.languageOptions", "settings.hasLanguages", "settings.keyNames", "settings.keyNamesOptions", "settings.newDetector", "settings.newPianos", "settings.storage", "settings.version", "settings.screens", "settings.server", "settings.accountTitle", "settings.accountText", "settings.signedIn", "settings.signedOut", "settings.canSignIn", "settings.canSync", "test.key", "test.keyOptions", "test.strings", "test.off", "test.offShown", "test.spread", "test.spreadShown", "recording.session", "recording.condition", "recording.parts", "recording.total", "recording.running", "recording.idle", "recording.big", "recording.how", "recording.progress", "recording.message", "recording.messageTone", "recording.needsReady", "recording.needsDone", "news.unread", "news.list"]),
];
/// Every picture the core draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Drawing {
    #[default]
    Meter,
    Trace,
    BeatWave,
    TraceBig,
    BeatWaveBig,
    Stiffness,
    Keyboard,
    TuneCurve,
    TimeChart,
    SweepKeyboard,
    Inharmonicity,
    SweepCurve,
    CheckWave,
    CheckGauge,
    CheckChart,
    OctaveScale,
    OctaveWave,
    OctaveKeys,
    ClientPlot,
    ClientKeyboard,
    MethodCurves,
    TemperamentCurves,
    RaiseCurves,
    LastTuning,
    Level,
    Waveform,
    Filtered,
    Spectrum,
    Spectrogram,
    Partials,
    Onsets,
    SelfCheckKeyboard,
}
impl Drawing {
    pub const ALL: [Drawing; 32] = [Drawing::Meter, Drawing::Trace, Drawing::BeatWave, Drawing::TraceBig, Drawing::BeatWaveBig, Drawing::Stiffness, Drawing::Keyboard, Drawing::TuneCurve, Drawing::TimeChart, Drawing::SweepKeyboard, Drawing::Inharmonicity, Drawing::SweepCurve, Drawing::CheckWave, Drawing::CheckGauge, Drawing::CheckChart, Drawing::OctaveScale, Drawing::OctaveWave, Drawing::OctaveKeys, Drawing::ClientPlot, Drawing::ClientKeyboard, Drawing::MethodCurves, Drawing::TemperamentCurves, Drawing::RaiseCurves, Drawing::LastTuning, Drawing::Level, Drawing::Waveform, Drawing::Filtered, Drawing::Spectrum, Drawing::Spectrogram, Drawing::Partials, Drawing::Onsets, Drawing::SelfCheckKeyboard];
    pub fn word(self) -> &'static str {
        match self {
            Drawing::Meter => "meter",
            Drawing::Trace => "trace",
            Drawing::BeatWave => "beatWave",
            Drawing::TraceBig => "traceBig",
            Drawing::BeatWaveBig => "beatWaveBig",
            Drawing::Stiffness => "stiffness",
            Drawing::Keyboard => "keyboard",
            Drawing::TuneCurve => "tuneCurve",
            Drawing::TimeChart => "timeChart",
            Drawing::SweepKeyboard => "sweepKeyboard",
            Drawing::Inharmonicity => "inharmonicity",
            Drawing::SweepCurve => "sweepCurve",
            Drawing::CheckWave => "checkWave",
            Drawing::CheckGauge => "checkGauge",
            Drawing::CheckChart => "checkChart",
            Drawing::OctaveScale => "octaveScale",
            Drawing::OctaveWave => "octaveWave",
            Drawing::OctaveKeys => "octaveKeys",
            Drawing::ClientPlot => "clientPlot",
            Drawing::ClientKeyboard => "clientKeyboard",
            Drawing::MethodCurves => "methodCurves",
            Drawing::TemperamentCurves => "temperamentCurves",
            Drawing::RaiseCurves => "raiseCurves",
            Drawing::LastTuning => "lastTuning",
            Drawing::Level => "level",
            Drawing::Waveform => "waveform",
            Drawing::Filtered => "filtered",
            Drawing::Spectrum => "spectrum",
            Drawing::Spectrogram => "spectrogram",
            Drawing::Partials => "partials",
            Drawing::Onsets => "onsets",
            Drawing::SelfCheckKeyboard => "selfCheckKeyboard",
        }
    }
    pub fn from_word(word: &str) -> Option<Drawing> {
        Drawing::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// The colours a drawing can use, in the order the apps know them by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ink {
    #[default]
    Background,
    Surface,
    SurfaceSunken,
    Line,
    Text,
    TextSecondary,
    TextMuted,
    Accent,
    OnAccent,
    Good,
    Near,
    Off,
    Inverse,
    Scrim,
    OnInverse,
    Heat0,
    Heat1,
    Heat2,
    Heat3,
    Heat4,
}
impl Ink {
    pub const ALL: [Ink; 20] = [Ink::Background, Ink::Surface, Ink::SurfaceSunken, Ink::Line, Ink::Text, Ink::TextSecondary, Ink::TextMuted, Ink::Accent, Ink::OnAccent, Ink::Good, Ink::Near, Ink::Off, Ink::Inverse, Ink::Scrim, Ink::OnInverse, Ink::Heat0, Ink::Heat1, Ink::Heat2, Ink::Heat3, Ink::Heat4];
    pub fn word(self) -> &'static str {
        match self {
            Ink::Background => "background",
            Ink::Surface => "surface",
            Ink::SurfaceSunken => "surfaceSunken",
            Ink::Line => "line",
            Ink::Text => "text",
            Ink::TextSecondary => "textSecondary",
            Ink::TextMuted => "textMuted",
            Ink::Accent => "accent",
            Ink::OnAccent => "onAccent",
            Ink::Good => "good",
            Ink::Near => "near",
            Ink::Off => "off",
            Ink::Inverse => "inverse",
            Ink::Scrim => "scrim",
            Ink::OnInverse => "onInverse",
            Ink::Heat0 => "heat0",
            Ink::Heat1 => "heat1",
            Ink::Heat2 => "heat2",
            Ink::Heat3 => "heat3",
            Ink::Heat4 => "heat4",
        }
    }
    pub fn from_word(word: &str) -> Option<Ink> {
        Ink::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// The text roles a drawing can use, in the order the apps know them by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TypeRole {
    #[default]
    Note,
    Reading,
    Title,
    Headline,
    Value,
    Body,
    Detail,
    Label,
    Chart,
}
impl TypeRole {
    pub const ALL: [TypeRole; 9] = [TypeRole::Note, TypeRole::Reading, TypeRole::Title, TypeRole::Headline, TypeRole::Value, TypeRole::Body, TypeRole::Detail, TypeRole::Label, TypeRole::Chart];
    pub fn word(self) -> &'static str {
        match self {
            TypeRole::Note => "note",
            TypeRole::Reading => "reading",
            TypeRole::Title => "title",
            TypeRole::Headline => "headline",
            TypeRole::Value => "value",
            TypeRole::Body => "body",
            TypeRole::Detail => "detail",
            TypeRole::Label => "label",
            TypeRole::Chart => "chart",
        }
    }
    pub fn from_word(word: &str) -> Option<TypeRole> {
        TypeRole::ALL.into_iter().find(|v| v.word() == word)
    }
}
impl TypeRole {
    /// The size the role is drawn at, in points.
    pub fn points(self) -> f32 {
        match self {
            TypeRole::Note => 144.0,
            TypeRole::Reading => 96.0,
            TypeRole::Title => 22.0,
            TypeRole::Headline => 17.0,
            TypeRole::Value => 17.0,
            TypeRole::Body => 16.0,
            TypeRole::Detail => 14.0,
            TypeRole::Label => 12.0,
            TypeRole::Chart => 11.0,
        }
    }
}

/// A row of a list. `id` comes back with the action when the row is tapped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub trailing: String,
    pub tone: Tone,
    pub badge: String,
    pub selected: bool,
}
/// One option of a choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub id: String,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppState {
    pub mic_on: bool,
    pub mic_title: String,
    pub mic_icon: Icon,
    pub notice: String,
    pub has_notice: bool,
    pub test_piano: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PianoState {
    pub name: String,
    pub visit: String,
    pub list: Vec<Row>,
    pub new_name: String,
    pub new_plain_low: String,
    pub new_plain_low_options: Vec<Choice>,
    pub can_add: bool,
    pub rename: String,
    pub a4: f64,
    pub strings: String,
    pub plain_low: String,
    pub plain_low_options: Vec<Choice>,
    pub visit_info: String,
    pub ask_new_visit: bool,
    pub wrong_piano: String,
    pub has_wrong_piano: bool,
    pub move_intro: String,
    pub move_groups: Vec<Row>,
    pub move_to: String,
    pub move_to_options: Vec<Choice>,
    pub can_move: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TuneState {
    pub word: String,
    pub why: String,
    pub tone: Tone,
    pub strong: bool,
    pub progress: f64,
    pub letter: String,
    pub accidental: String,
    pub octave: String,
    pub note_tone: Tone,
    pub cents: String,
    pub cents_tone: Tone,
    pub cents_detail: String,
    pub following: bool,
    pub unison: String,
    pub unison_tone: Tone,
    pub target: String,
    pub ring: String,
    pub wave: String,
    pub wave_detail: String,
    pub is_trace: bool,
    pub is_beats: bool,
    pub locked: bool,
    pub lock_title: String,
    pub lock_icon: Icon,
    pub keys_summary: String,
    pub graph: String,
    pub graph_big: bool,
    pub graph_zoomed: String,
    pub curve_detail: String,
    pub key_detail: String,
    pub time_detail: String,
    pub spectrum_detail: String,
    pub partials_detail: String,
    pub stiffness_detail: String,
    pub sound_detail: String,
    pub filtered_detail: String,
    pub rises_detail: String,
    pub decisions_detail: String,
    pub trace_detail: String,
    pub beats_detail: String,
    pub history: Vec<Row>,
    pub banner: String,
    pub banner_button: String,
    pub banner_tone: Tone,
    pub has_banner: bool,
    pub needs_sweep: bool,
    pub is_open: bool,
    pub sweep_why: String,
    pub sweep_button: String,
    pub check_title: String,
    pub has_check: bool,
    pub step: String,
    pub has_step: bool,
    pub decisions: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweepState {
    pub pass: String,
    pub count: String,
    pub time: String,
    pub per_key: String,
    pub key: String,
    pub key_state: String,
    pub key_tone: Tone,
    pub partials: String,
    pub stiffness: String,
    pub fit: String,
    pub tries: String,
    pub message: String,
    pub message_tone: Tone,
    pub stiffness_title: String,
    pub curve_title: String,
    pub curve_state: String,
    pub curve_tone: Tone,
    pub locked: bool,
    pub unlocked: bool,
    pub can_lock: bool,
    pub has_weak: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckState {
    pub key: String,
    pub key_detail: String,
    pub intervals: Vec<Choice>,
    pub interval: String,
    pub title: String,
    pub expected: String,
    pub heard: String,
    pub heard_tone: Tone,
    pub sure: String,
    pub verdict: String,
    pub verdict_tone: Tone,
    pub off_by: f64,
    pub off_by_shown: String,
    pub saved: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OctaveState {
    pub name: String,
    pub width: String,
    pub width_tone: Tone,
    pub width_detail: String,
    pub stage: String,
    pub stage_tone: Tone,
    pub verdict: String,
    pub pairs: Vec<Row>,
    pub guide: Vec<Row>,
    pub has: bool,
    pub none: bool,
    pub log: Vec<Row>,
    pub test_key: String,
    pub test_width: f64,
    pub test_width_shown: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClientState {
    pub title: String,
    pub subtitle: String,
    pub visit: String,
    pub visits: Vec<Choice>,
    pub view: String,
    pub presenting: bool,
    pub working: bool,
    pub average_title: String,
    pub average: String,
    pub average_detail: String,
    pub within: String,
    pub within_detail: String,
    pub clean: String,
    pub clean_detail: String,
    pub has: bool,
    pub none: bool,
    pub playing: String,
    pub play_title: String,
    pub play_icon: Icon,
    pub self_title: String,
    pub self_progress: String,
    pub self_key: String,
    pub self_where: String,
    pub self_message: String,
    pub self_tone: Tone,
    pub self_running: bool,
    pub self_done: bool,
    pub self_results: Vec<Row>,
    pub self_can_send: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MethodsState {
    pub curve: String,
    pub curve_options: Vec<Choice>,
    pub curve_text: String,
    pub keyboard_fit: String,
    pub keyboard_fit_options: Vec<Choice>,
    pub keyboard_fit_text: String,
    pub string_fit: String,
    pub string_fit_options: Vec<Choice>,
    pub string_fit_text: String,
    pub show_sweep: bool,
    pub has_sweep: bool,
    pub sweep_detail: String,
    pub curve_name: String,
    pub changed: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanState {
    pub temperament: String,
    pub temperament_options: Vec<Choice>,
    pub temperament_name: String,
    pub temperament_text: String,
    pub temperament_graph: String,
    pub temperament_cents: String,
    pub raise: String,
    pub raise_options: Vec<Choice>,
    pub raise_name: String,
    pub raise_text: String,
    pub raise_graph: String,
    pub raise_on: bool,
    pub cap: String,
    pub kind: String,
    pub raise_warning: String,
    pub has_raise_warning: bool,
    pub order: String,
    pub order_options: Vec<Choice>,
    pub order_text: String,
    pub changed: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepsState {
    pub title: String,
    pub list: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastState {
    pub headline: String,
    pub summary: String,
    pub has: bool,
    pub none: bool,
    pub methods: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsState {
    pub a4: f64,
    pub curve: String,
    pub temperament: String,
    pub temperament_options: Vec<Choice>,
    pub theme: String,
    pub language: String,
    pub language_options: Vec<Choice>,
    pub has_languages: bool,
    pub key_names: String,
    pub key_names_options: Vec<Choice>,
    pub new_detector: bool,
    pub new_pianos: String,
    pub storage: String,
    pub version: String,
    pub screens: String,
    pub server: String,
    pub account_title: String,
    pub account_text: String,
    pub signed_in: bool,
    pub signed_out: bool,
    pub can_sign_in: bool,
    pub can_sync: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestState {
    pub key: String,
    pub key_options: Vec<Choice>,
    pub strings: String,
    pub off: f64,
    pub off_shown: String,
    pub spread: f64,
    pub spread_shown: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingState {
    pub session: String,
    pub condition: String,
    pub parts: Vec<Row>,
    pub total: String,
    pub running: bool,
    pub idle: bool,
    pub big: String,
    pub how: String,
    pub progress: String,
    pub message: String,
    pub message_tone: Tone,
    pub needs_ready: bool,
    pub needs_done: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewsState {
    pub unread: bool,
    pub list: Vec<Row>,
}

/// Everything the apps can show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub app: AppState,
    pub piano: PianoState,
    pub tune: TuneState,
    pub sweep: SweepState,
    pub check: CheckState,
    pub octave: OctaveState,
    pub client: ClientState,
    pub methods: MethodsState,
    pub plan: PlanState,
    pub steps: StepsState,
    pub last: LastState,
    pub settings: SettingsState,
    pub test: TestState,
    pub recording: RecordingState,
    pub news: NewsState,
}
impl State {
    /// Writes the values that differ from `shown`, all of them when there is nothing shown yet.
    pub fn changes(&self, shown: Option<&State>, out: &mut Object) {
        if shown.is_none_or(|s| s.app.mic_on != self.app.mic_on) { write_value(out, "app.micOn", &self.app.mic_on); }
        if shown.is_none_or(|s| s.app.mic_title != self.app.mic_title) { write_value(out, "app.micTitle", &self.app.mic_title); }
        if shown.is_none_or(|s| s.app.mic_icon != self.app.mic_icon) { write_value(out, "app.micIcon", &self.app.mic_icon); }
        if shown.is_none_or(|s| s.app.notice != self.app.notice) { write_value(out, "app.notice", &self.app.notice); }
        if shown.is_none_or(|s| s.app.has_notice != self.app.has_notice) { write_value(out, "app.hasNotice", &self.app.has_notice); }
        if shown.is_none_or(|s| s.app.test_piano != self.app.test_piano) { write_value(out, "app.testPiano", &self.app.test_piano); }
        if shown.is_none_or(|s| s.piano.name != self.piano.name) { write_value(out, "piano.name", &self.piano.name); }
        if shown.is_none_or(|s| s.piano.visit != self.piano.visit) { write_value(out, "piano.visit", &self.piano.visit); }
        if shown.is_none_or(|s| s.piano.list != self.piano.list) { write_value(out, "piano.list", &self.piano.list); }
        if shown.is_none_or(|s| s.piano.new_name != self.piano.new_name) { write_value(out, "piano.newName", &self.piano.new_name); }
        if shown.is_none_or(|s| s.piano.new_plain_low != self.piano.new_plain_low) { write_value(out, "piano.newPlainLow", &self.piano.new_plain_low); }
        if shown.is_none_or(|s| s.piano.new_plain_low_options != self.piano.new_plain_low_options) { write_value(out, "piano.newPlainLowOptions", &self.piano.new_plain_low_options); }
        if shown.is_none_or(|s| s.piano.can_add != self.piano.can_add) { write_value(out, "piano.canAdd", &self.piano.can_add); }
        if shown.is_none_or(|s| s.piano.rename != self.piano.rename) { write_value(out, "piano.rename", &self.piano.rename); }
        if shown.is_none_or(|s| s.piano.a4 != self.piano.a4) { write_value(out, "piano.a4", &self.piano.a4); }
        if shown.is_none_or(|s| s.piano.strings != self.piano.strings) { write_value(out, "piano.strings", &self.piano.strings); }
        if shown.is_none_or(|s| s.piano.plain_low != self.piano.plain_low) { write_value(out, "piano.plainLow", &self.piano.plain_low); }
        if shown.is_none_or(|s| s.piano.plain_low_options != self.piano.plain_low_options) { write_value(out, "piano.plainLowOptions", &self.piano.plain_low_options); }
        if shown.is_none_or(|s| s.piano.visit_info != self.piano.visit_info) { write_value(out, "piano.visitInfo", &self.piano.visit_info); }
        if shown.is_none_or(|s| s.piano.ask_new_visit != self.piano.ask_new_visit) { write_value(out, "piano.askNewVisit", &self.piano.ask_new_visit); }
        if shown.is_none_or(|s| s.piano.wrong_piano != self.piano.wrong_piano) { write_value(out, "piano.wrongPiano", &self.piano.wrong_piano); }
        if shown.is_none_or(|s| s.piano.has_wrong_piano != self.piano.has_wrong_piano) { write_value(out, "piano.hasWrongPiano", &self.piano.has_wrong_piano); }
        if shown.is_none_or(|s| s.piano.move_intro != self.piano.move_intro) { write_value(out, "piano.moveIntro", &self.piano.move_intro); }
        if shown.is_none_or(|s| s.piano.move_groups != self.piano.move_groups) { write_value(out, "piano.moveGroups", &self.piano.move_groups); }
        if shown.is_none_or(|s| s.piano.move_to != self.piano.move_to) { write_value(out, "piano.moveTo", &self.piano.move_to); }
        if shown.is_none_or(|s| s.piano.move_to_options != self.piano.move_to_options) { write_value(out, "piano.moveToOptions", &self.piano.move_to_options); }
        if shown.is_none_or(|s| s.piano.can_move != self.piano.can_move) { write_value(out, "piano.canMove", &self.piano.can_move); }
        if shown.is_none_or(|s| s.tune.word != self.tune.word) { write_value(out, "tune.word", &self.tune.word); }
        if shown.is_none_or(|s| s.tune.why != self.tune.why) { write_value(out, "tune.why", &self.tune.why); }
        if shown.is_none_or(|s| s.tune.tone != self.tune.tone) { write_value(out, "tune.tone", &self.tune.tone); }
        if shown.is_none_or(|s| s.tune.strong != self.tune.strong) { write_value(out, "tune.strong", &self.tune.strong); }
        if shown.is_none_or(|s| s.tune.progress != self.tune.progress) { write_value(out, "tune.progress", &self.tune.progress); }
        if shown.is_none_or(|s| s.tune.letter != self.tune.letter) { write_value(out, "tune.letter", &self.tune.letter); }
        if shown.is_none_or(|s| s.tune.accidental != self.tune.accidental) { write_value(out, "tune.accidental", &self.tune.accidental); }
        if shown.is_none_or(|s| s.tune.octave != self.tune.octave) { write_value(out, "tune.octave", &self.tune.octave); }
        if shown.is_none_or(|s| s.tune.note_tone != self.tune.note_tone) { write_value(out, "tune.noteTone", &self.tune.note_tone); }
        if shown.is_none_or(|s| s.tune.cents != self.tune.cents) { write_value(out, "tune.cents", &self.tune.cents); }
        if shown.is_none_or(|s| s.tune.cents_tone != self.tune.cents_tone) { write_value(out, "tune.centsTone", &self.tune.cents_tone); }
        if shown.is_none_or(|s| s.tune.cents_detail != self.tune.cents_detail) { write_value(out, "tune.centsDetail", &self.tune.cents_detail); }
        if shown.is_none_or(|s| s.tune.following != self.tune.following) { write_value(out, "tune.following", &self.tune.following); }
        if shown.is_none_or(|s| s.tune.unison != self.tune.unison) { write_value(out, "tune.unison", &self.tune.unison); }
        if shown.is_none_or(|s| s.tune.unison_tone != self.tune.unison_tone) { write_value(out, "tune.unisonTone", &self.tune.unison_tone); }
        if shown.is_none_or(|s| s.tune.target != self.tune.target) { write_value(out, "tune.target", &self.tune.target); }
        if shown.is_none_or(|s| s.tune.ring != self.tune.ring) { write_value(out, "tune.ring", &self.tune.ring); }
        if shown.is_none_or(|s| s.tune.wave != self.tune.wave) { write_value(out, "tune.wave", &self.tune.wave); }
        if shown.is_none_or(|s| s.tune.wave_detail != self.tune.wave_detail) { write_value(out, "tune.waveDetail", &self.tune.wave_detail); }
        if shown.is_none_or(|s| s.tune.is_trace != self.tune.is_trace) { write_value(out, "tune.isTrace", &self.tune.is_trace); }
        if shown.is_none_or(|s| s.tune.is_beats != self.tune.is_beats) { write_value(out, "tune.isBeats", &self.tune.is_beats); }
        if shown.is_none_or(|s| s.tune.locked != self.tune.locked) { write_value(out, "tune.locked", &self.tune.locked); }
        if shown.is_none_or(|s| s.tune.lock_title != self.tune.lock_title) { write_value(out, "tune.lockTitle", &self.tune.lock_title); }
        if shown.is_none_or(|s| s.tune.lock_icon != self.tune.lock_icon) { write_value(out, "tune.lockIcon", &self.tune.lock_icon); }
        if shown.is_none_or(|s| s.tune.keys_summary != self.tune.keys_summary) { write_value(out, "tune.keysSummary", &self.tune.keys_summary); }
        if shown.is_none_or(|s| s.tune.graph != self.tune.graph) { write_value(out, "tune.graph", &self.tune.graph); }
        if shown.is_none_or(|s| s.tune.graph_big != self.tune.graph_big) { write_value(out, "tune.graphBig", &self.tune.graph_big); }
        if shown.is_none_or(|s| s.tune.graph_zoomed != self.tune.graph_zoomed) { write_value(out, "tune.graphZoomed", &self.tune.graph_zoomed); }
        if shown.is_none_or(|s| s.tune.curve_detail != self.tune.curve_detail) { write_value(out, "tune.curveDetail", &self.tune.curve_detail); }
        if shown.is_none_or(|s| s.tune.key_detail != self.tune.key_detail) { write_value(out, "tune.keyDetail", &self.tune.key_detail); }
        if shown.is_none_or(|s| s.tune.time_detail != self.tune.time_detail) { write_value(out, "tune.timeDetail", &self.tune.time_detail); }
        if shown.is_none_or(|s| s.tune.spectrum_detail != self.tune.spectrum_detail) { write_value(out, "tune.spectrumDetail", &self.tune.spectrum_detail); }
        if shown.is_none_or(|s| s.tune.partials_detail != self.tune.partials_detail) { write_value(out, "tune.partialsDetail", &self.tune.partials_detail); }
        if shown.is_none_or(|s| s.tune.stiffness_detail != self.tune.stiffness_detail) { write_value(out, "tune.stiffnessDetail", &self.tune.stiffness_detail); }
        if shown.is_none_or(|s| s.tune.sound_detail != self.tune.sound_detail) { write_value(out, "tune.soundDetail", &self.tune.sound_detail); }
        if shown.is_none_or(|s| s.tune.filtered_detail != self.tune.filtered_detail) { write_value(out, "tune.filteredDetail", &self.tune.filtered_detail); }
        if shown.is_none_or(|s| s.tune.rises_detail != self.tune.rises_detail) { write_value(out, "tune.risesDetail", &self.tune.rises_detail); }
        if shown.is_none_or(|s| s.tune.decisions_detail != self.tune.decisions_detail) { write_value(out, "tune.decisionsDetail", &self.tune.decisions_detail); }
        if shown.is_none_or(|s| s.tune.trace_detail != self.tune.trace_detail) { write_value(out, "tune.traceDetail", &self.tune.trace_detail); }
        if shown.is_none_or(|s| s.tune.beats_detail != self.tune.beats_detail) { write_value(out, "tune.beatsDetail", &self.tune.beats_detail); }
        if shown.is_none_or(|s| s.tune.history != self.tune.history) { write_value(out, "tune.history", &self.tune.history); }
        if shown.is_none_or(|s| s.tune.banner != self.tune.banner) { write_value(out, "tune.banner", &self.tune.banner); }
        if shown.is_none_or(|s| s.tune.banner_button != self.tune.banner_button) { write_value(out, "tune.bannerButton", &self.tune.banner_button); }
        if shown.is_none_or(|s| s.tune.banner_tone != self.tune.banner_tone) { write_value(out, "tune.bannerTone", &self.tune.banner_tone); }
        if shown.is_none_or(|s| s.tune.has_banner != self.tune.has_banner) { write_value(out, "tune.hasBanner", &self.tune.has_banner); }
        if shown.is_none_or(|s| s.tune.needs_sweep != self.tune.needs_sweep) { write_value(out, "tune.needsSweep", &self.tune.needs_sweep); }
        if shown.is_none_or(|s| s.tune.is_open != self.tune.is_open) { write_value(out, "tune.isOpen", &self.tune.is_open); }
        if shown.is_none_or(|s| s.tune.sweep_why != self.tune.sweep_why) { write_value(out, "tune.sweepWhy", &self.tune.sweep_why); }
        if shown.is_none_or(|s| s.tune.sweep_button != self.tune.sweep_button) { write_value(out, "tune.sweepButton", &self.tune.sweep_button); }
        if shown.is_none_or(|s| s.tune.check_title != self.tune.check_title) { write_value(out, "tune.checkTitle", &self.tune.check_title); }
        if shown.is_none_or(|s| s.tune.has_check != self.tune.has_check) { write_value(out, "tune.hasCheck", &self.tune.has_check); }
        if shown.is_none_or(|s| s.tune.step != self.tune.step) { write_value(out, "tune.step", &self.tune.step); }
        if shown.is_none_or(|s| s.tune.has_step != self.tune.has_step) { write_value(out, "tune.hasStep", &self.tune.has_step); }
        if shown.is_none_or(|s| s.tune.decisions != self.tune.decisions) { write_value(out, "tune.decisions", &self.tune.decisions); }
        if shown.is_none_or(|s| s.sweep.pass != self.sweep.pass) { write_value(out, "sweep.pass", &self.sweep.pass); }
        if shown.is_none_or(|s| s.sweep.count != self.sweep.count) { write_value(out, "sweep.count", &self.sweep.count); }
        if shown.is_none_or(|s| s.sweep.time != self.sweep.time) { write_value(out, "sweep.time", &self.sweep.time); }
        if shown.is_none_or(|s| s.sweep.per_key != self.sweep.per_key) { write_value(out, "sweep.perKey", &self.sweep.per_key); }
        if shown.is_none_or(|s| s.sweep.key != self.sweep.key) { write_value(out, "sweep.key", &self.sweep.key); }
        if shown.is_none_or(|s| s.sweep.key_state != self.sweep.key_state) { write_value(out, "sweep.keyState", &self.sweep.key_state); }
        if shown.is_none_or(|s| s.sweep.key_tone != self.sweep.key_tone) { write_value(out, "sweep.keyTone", &self.sweep.key_tone); }
        if shown.is_none_or(|s| s.sweep.partials != self.sweep.partials) { write_value(out, "sweep.partials", &self.sweep.partials); }
        if shown.is_none_or(|s| s.sweep.stiffness != self.sweep.stiffness) { write_value(out, "sweep.stiffness", &self.sweep.stiffness); }
        if shown.is_none_or(|s| s.sweep.fit != self.sweep.fit) { write_value(out, "sweep.fit", &self.sweep.fit); }
        if shown.is_none_or(|s| s.sweep.tries != self.sweep.tries) { write_value(out, "sweep.tries", &self.sweep.tries); }
        if shown.is_none_or(|s| s.sweep.message != self.sweep.message) { write_value(out, "sweep.message", &self.sweep.message); }
        if shown.is_none_or(|s| s.sweep.message_tone != self.sweep.message_tone) { write_value(out, "sweep.messageTone", &self.sweep.message_tone); }
        if shown.is_none_or(|s| s.sweep.stiffness_title != self.sweep.stiffness_title) { write_value(out, "sweep.stiffnessTitle", &self.sweep.stiffness_title); }
        if shown.is_none_or(|s| s.sweep.curve_title != self.sweep.curve_title) { write_value(out, "sweep.curveTitle", &self.sweep.curve_title); }
        if shown.is_none_or(|s| s.sweep.curve_state != self.sweep.curve_state) { write_value(out, "sweep.curveState", &self.sweep.curve_state); }
        if shown.is_none_or(|s| s.sweep.curve_tone != self.sweep.curve_tone) { write_value(out, "sweep.curveTone", &self.sweep.curve_tone); }
        if shown.is_none_or(|s| s.sweep.locked != self.sweep.locked) { write_value(out, "sweep.locked", &self.sweep.locked); }
        if shown.is_none_or(|s| s.sweep.unlocked != self.sweep.unlocked) { write_value(out, "sweep.unlocked", &self.sweep.unlocked); }
        if shown.is_none_or(|s| s.sweep.can_lock != self.sweep.can_lock) { write_value(out, "sweep.canLock", &self.sweep.can_lock); }
        if shown.is_none_or(|s| s.sweep.has_weak != self.sweep.has_weak) { write_value(out, "sweep.hasWeak", &self.sweep.has_weak); }
        if shown.is_none_or(|s| s.check.key != self.check.key) { write_value(out, "check.key", &self.check.key); }
        if shown.is_none_or(|s| s.check.key_detail != self.check.key_detail) { write_value(out, "check.keyDetail", &self.check.key_detail); }
        if shown.is_none_or(|s| s.check.intervals != self.check.intervals) { write_value(out, "check.intervals", &self.check.intervals); }
        if shown.is_none_or(|s| s.check.interval != self.check.interval) { write_value(out, "check.interval", &self.check.interval); }
        if shown.is_none_or(|s| s.check.title != self.check.title) { write_value(out, "check.title", &self.check.title); }
        if shown.is_none_or(|s| s.check.expected != self.check.expected) { write_value(out, "check.expected", &self.check.expected); }
        if shown.is_none_or(|s| s.check.heard != self.check.heard) { write_value(out, "check.heard", &self.check.heard); }
        if shown.is_none_or(|s| s.check.heard_tone != self.check.heard_tone) { write_value(out, "check.heardTone", &self.check.heard_tone); }
        if shown.is_none_or(|s| s.check.sure != self.check.sure) { write_value(out, "check.sure", &self.check.sure); }
        if shown.is_none_or(|s| s.check.verdict != self.check.verdict) { write_value(out, "check.verdict", &self.check.verdict); }
        if shown.is_none_or(|s| s.check.verdict_tone != self.check.verdict_tone) { write_value(out, "check.verdictTone", &self.check.verdict_tone); }
        if shown.is_none_or(|s| s.check.off_by != self.check.off_by) { write_value(out, "check.offBy", &self.check.off_by); }
        if shown.is_none_or(|s| s.check.off_by_shown != self.check.off_by_shown) { write_value(out, "check.offByShown", &self.check.off_by_shown); }
        if shown.is_none_or(|s| s.check.saved != self.check.saved) { write_value(out, "check.saved", &self.check.saved); }
        if shown.is_none_or(|s| s.octave.name != self.octave.name) { write_value(out, "octave.name", &self.octave.name); }
        if shown.is_none_or(|s| s.octave.width != self.octave.width) { write_value(out, "octave.width", &self.octave.width); }
        if shown.is_none_or(|s| s.octave.width_tone != self.octave.width_tone) { write_value(out, "octave.widthTone", &self.octave.width_tone); }
        if shown.is_none_or(|s| s.octave.width_detail != self.octave.width_detail) { write_value(out, "octave.widthDetail", &self.octave.width_detail); }
        if shown.is_none_or(|s| s.octave.stage != self.octave.stage) { write_value(out, "octave.stage", &self.octave.stage); }
        if shown.is_none_or(|s| s.octave.stage_tone != self.octave.stage_tone) { write_value(out, "octave.stageTone", &self.octave.stage_tone); }
        if shown.is_none_or(|s| s.octave.verdict != self.octave.verdict) { write_value(out, "octave.verdict", &self.octave.verdict); }
        if shown.is_none_or(|s| s.octave.pairs != self.octave.pairs) { write_value(out, "octave.pairs", &self.octave.pairs); }
        if shown.is_none_or(|s| s.octave.guide != self.octave.guide) { write_value(out, "octave.guide", &self.octave.guide); }
        if shown.is_none_or(|s| s.octave.has != self.octave.has) { write_value(out, "octave.has", &self.octave.has); }
        if shown.is_none_or(|s| s.octave.none != self.octave.none) { write_value(out, "octave.none", &self.octave.none); }
        if shown.is_none_or(|s| s.octave.log != self.octave.log) { write_value(out, "octave.log", &self.octave.log); }
        if shown.is_none_or(|s| s.octave.test_key != self.octave.test_key) { write_value(out, "octave.testKey", &self.octave.test_key); }
        if shown.is_none_or(|s| s.octave.test_width != self.octave.test_width) { write_value(out, "octave.testWidth", &self.octave.test_width); }
        if shown.is_none_or(|s| s.octave.test_width_shown != self.octave.test_width_shown) { write_value(out, "octave.testWidthShown", &self.octave.test_width_shown); }
        if shown.is_none_or(|s| s.client.title != self.client.title) { write_value(out, "client.title", &self.client.title); }
        if shown.is_none_or(|s| s.client.subtitle != self.client.subtitle) { write_value(out, "client.subtitle", &self.client.subtitle); }
        if shown.is_none_or(|s| s.client.visit != self.client.visit) { write_value(out, "client.visit", &self.client.visit); }
        if shown.is_none_or(|s| s.client.visits != self.client.visits) { write_value(out, "client.visits", &self.client.visits); }
        if shown.is_none_or(|s| s.client.view != self.client.view) { write_value(out, "client.view", &self.client.view); }
        if shown.is_none_or(|s| s.client.presenting != self.client.presenting) { write_value(out, "client.presenting", &self.client.presenting); }
        if shown.is_none_or(|s| s.client.working != self.client.working) { write_value(out, "client.working", &self.client.working); }
        if shown.is_none_or(|s| s.client.average_title != self.client.average_title) { write_value(out, "client.averageTitle", &self.client.average_title); }
        if shown.is_none_or(|s| s.client.average != self.client.average) { write_value(out, "client.average", &self.client.average); }
        if shown.is_none_or(|s| s.client.average_detail != self.client.average_detail) { write_value(out, "client.averageDetail", &self.client.average_detail); }
        if shown.is_none_or(|s| s.client.within != self.client.within) { write_value(out, "client.within", &self.client.within); }
        if shown.is_none_or(|s| s.client.within_detail != self.client.within_detail) { write_value(out, "client.withinDetail", &self.client.within_detail); }
        if shown.is_none_or(|s| s.client.clean != self.client.clean) { write_value(out, "client.clean", &self.client.clean); }
        if shown.is_none_or(|s| s.client.clean_detail != self.client.clean_detail) { write_value(out, "client.cleanDetail", &self.client.clean_detail); }
        if shown.is_none_or(|s| s.client.has != self.client.has) { write_value(out, "client.has", &self.client.has); }
        if shown.is_none_or(|s| s.client.none != self.client.none) { write_value(out, "client.none", &self.client.none); }
        if shown.is_none_or(|s| s.client.playing != self.client.playing) { write_value(out, "client.playing", &self.client.playing); }
        if shown.is_none_or(|s| s.client.play_title != self.client.play_title) { write_value(out, "client.playTitle", &self.client.play_title); }
        if shown.is_none_or(|s| s.client.play_icon != self.client.play_icon) { write_value(out, "client.playIcon", &self.client.play_icon); }
        if shown.is_none_or(|s| s.client.self_title != self.client.self_title) { write_value(out, "client.selfTitle", &self.client.self_title); }
        if shown.is_none_or(|s| s.client.self_progress != self.client.self_progress) { write_value(out, "client.selfProgress", &self.client.self_progress); }
        if shown.is_none_or(|s| s.client.self_key != self.client.self_key) { write_value(out, "client.selfKey", &self.client.self_key); }
        if shown.is_none_or(|s| s.client.self_where != self.client.self_where) { write_value(out, "client.selfWhere", &self.client.self_where); }
        if shown.is_none_or(|s| s.client.self_message != self.client.self_message) { write_value(out, "client.selfMessage", &self.client.self_message); }
        if shown.is_none_or(|s| s.client.self_tone != self.client.self_tone) { write_value(out, "client.selfTone", &self.client.self_tone); }
        if shown.is_none_or(|s| s.client.self_running != self.client.self_running) { write_value(out, "client.selfRunning", &self.client.self_running); }
        if shown.is_none_or(|s| s.client.self_done != self.client.self_done) { write_value(out, "client.selfDone", &self.client.self_done); }
        if shown.is_none_or(|s| s.client.self_results != self.client.self_results) { write_value(out, "client.selfResults", &self.client.self_results); }
        if shown.is_none_or(|s| s.client.self_can_send != self.client.self_can_send) { write_value(out, "client.selfCanSend", &self.client.self_can_send); }
        if shown.is_none_or(|s| s.methods.curve != self.methods.curve) { write_value(out, "methods.curve", &self.methods.curve); }
        if shown.is_none_or(|s| s.methods.curve_options != self.methods.curve_options) { write_value(out, "methods.curveOptions", &self.methods.curve_options); }
        if shown.is_none_or(|s| s.methods.curve_text != self.methods.curve_text) { write_value(out, "methods.curveText", &self.methods.curve_text); }
        if shown.is_none_or(|s| s.methods.keyboard_fit != self.methods.keyboard_fit) { write_value(out, "methods.keyboardFit", &self.methods.keyboard_fit); }
        if shown.is_none_or(|s| s.methods.keyboard_fit_options != self.methods.keyboard_fit_options) { write_value(out, "methods.keyboardFitOptions", &self.methods.keyboard_fit_options); }
        if shown.is_none_or(|s| s.methods.keyboard_fit_text != self.methods.keyboard_fit_text) { write_value(out, "methods.keyboardFitText", &self.methods.keyboard_fit_text); }
        if shown.is_none_or(|s| s.methods.string_fit != self.methods.string_fit) { write_value(out, "methods.stringFit", &self.methods.string_fit); }
        if shown.is_none_or(|s| s.methods.string_fit_options != self.methods.string_fit_options) { write_value(out, "methods.stringFitOptions", &self.methods.string_fit_options); }
        if shown.is_none_or(|s| s.methods.string_fit_text != self.methods.string_fit_text) { write_value(out, "methods.stringFitText", &self.methods.string_fit_text); }
        if shown.is_none_or(|s| s.methods.show_sweep != self.methods.show_sweep) { write_value(out, "methods.showSweep", &self.methods.show_sweep); }
        if shown.is_none_or(|s| s.methods.has_sweep != self.methods.has_sweep) { write_value(out, "methods.hasSweep", &self.methods.has_sweep); }
        if shown.is_none_or(|s| s.methods.sweep_detail != self.methods.sweep_detail) { write_value(out, "methods.sweepDetail", &self.methods.sweep_detail); }
        if shown.is_none_or(|s| s.methods.curve_name != self.methods.curve_name) { write_value(out, "methods.curveName", &self.methods.curve_name); }
        if shown.is_none_or(|s| s.methods.changed != self.methods.changed) { write_value(out, "methods.changed", &self.methods.changed); }
        if shown.is_none_or(|s| s.plan.temperament != self.plan.temperament) { write_value(out, "plan.temperament", &self.plan.temperament); }
        if shown.is_none_or(|s| s.plan.temperament_options != self.plan.temperament_options) { write_value(out, "plan.temperamentOptions", &self.plan.temperament_options); }
        if shown.is_none_or(|s| s.plan.temperament_name != self.plan.temperament_name) { write_value(out, "plan.temperamentName", &self.plan.temperament_name); }
        if shown.is_none_or(|s| s.plan.temperament_text != self.plan.temperament_text) { write_value(out, "plan.temperamentText", &self.plan.temperament_text); }
        if shown.is_none_or(|s| s.plan.temperament_graph != self.plan.temperament_graph) { write_value(out, "plan.temperamentGraph", &self.plan.temperament_graph); }
        if shown.is_none_or(|s| s.plan.temperament_cents != self.plan.temperament_cents) { write_value(out, "plan.temperamentCents", &self.plan.temperament_cents); }
        if shown.is_none_or(|s| s.plan.raise != self.plan.raise) { write_value(out, "plan.raise", &self.plan.raise); }
        if shown.is_none_or(|s| s.plan.raise_options != self.plan.raise_options) { write_value(out, "plan.raiseOptions", &self.plan.raise_options); }
        if shown.is_none_or(|s| s.plan.raise_name != self.plan.raise_name) { write_value(out, "plan.raiseName", &self.plan.raise_name); }
        if shown.is_none_or(|s| s.plan.raise_text != self.plan.raise_text) { write_value(out, "plan.raiseText", &self.plan.raise_text); }
        if shown.is_none_or(|s| s.plan.raise_graph != self.plan.raise_graph) { write_value(out, "plan.raiseGraph", &self.plan.raise_graph); }
        if shown.is_none_or(|s| s.plan.raise_on != self.plan.raise_on) { write_value(out, "plan.raiseOn", &self.plan.raise_on); }
        if shown.is_none_or(|s| s.plan.cap != self.plan.cap) { write_value(out, "plan.cap", &self.plan.cap); }
        if shown.is_none_or(|s| s.plan.kind != self.plan.kind) { write_value(out, "plan.kind", &self.plan.kind); }
        if shown.is_none_or(|s| s.plan.raise_warning != self.plan.raise_warning) { write_value(out, "plan.raiseWarning", &self.plan.raise_warning); }
        if shown.is_none_or(|s| s.plan.has_raise_warning != self.plan.has_raise_warning) { write_value(out, "plan.hasRaiseWarning", &self.plan.has_raise_warning); }
        if shown.is_none_or(|s| s.plan.order != self.plan.order) { write_value(out, "plan.order", &self.plan.order); }
        if shown.is_none_or(|s| s.plan.order_options != self.plan.order_options) { write_value(out, "plan.orderOptions", &self.plan.order_options); }
        if shown.is_none_or(|s| s.plan.order_text != self.plan.order_text) { write_value(out, "plan.orderText", &self.plan.order_text); }
        if shown.is_none_or(|s| s.plan.changed != self.plan.changed) { write_value(out, "plan.changed", &self.plan.changed); }
        if shown.is_none_or(|s| s.steps.title != self.steps.title) { write_value(out, "steps.title", &self.steps.title); }
        if shown.is_none_or(|s| s.steps.list != self.steps.list) { write_value(out, "steps.list", &self.steps.list); }
        if shown.is_none_or(|s| s.last.headline != self.last.headline) { write_value(out, "last.headline", &self.last.headline); }
        if shown.is_none_or(|s| s.last.summary != self.last.summary) { write_value(out, "last.summary", &self.last.summary); }
        if shown.is_none_or(|s| s.last.has != self.last.has) { write_value(out, "last.has", &self.last.has); }
        if shown.is_none_or(|s| s.last.none != self.last.none) { write_value(out, "last.none", &self.last.none); }
        if shown.is_none_or(|s| s.last.methods != self.last.methods) { write_value(out, "last.methods", &self.last.methods); }
        if shown.is_none_or(|s| s.settings.a4 != self.settings.a4) { write_value(out, "settings.a4", &self.settings.a4); }
        if shown.is_none_or(|s| s.settings.curve != self.settings.curve) { write_value(out, "settings.curve", &self.settings.curve); }
        if shown.is_none_or(|s| s.settings.temperament != self.settings.temperament) { write_value(out, "settings.temperament", &self.settings.temperament); }
        if shown.is_none_or(|s| s.settings.temperament_options != self.settings.temperament_options) { write_value(out, "settings.temperamentOptions", &self.settings.temperament_options); }
        if shown.is_none_or(|s| s.settings.theme != self.settings.theme) { write_value(out, "settings.theme", &self.settings.theme); }
        if shown.is_none_or(|s| s.settings.language != self.settings.language) { write_value(out, "settings.language", &self.settings.language); }
        if shown.is_none_or(|s| s.settings.language_options != self.settings.language_options) { write_value(out, "settings.languageOptions", &self.settings.language_options); }
        if shown.is_none_or(|s| s.settings.has_languages != self.settings.has_languages) { write_value(out, "settings.hasLanguages", &self.settings.has_languages); }
        if shown.is_none_or(|s| s.settings.key_names != self.settings.key_names) { write_value(out, "settings.keyNames", &self.settings.key_names); }
        if shown.is_none_or(|s| s.settings.key_names_options != self.settings.key_names_options) { write_value(out, "settings.keyNamesOptions", &self.settings.key_names_options); }
        if shown.is_none_or(|s| s.settings.new_detector != self.settings.new_detector) { write_value(out, "settings.newDetector", &self.settings.new_detector); }
        if shown.is_none_or(|s| s.settings.new_pianos != self.settings.new_pianos) { write_value(out, "settings.newPianos", &self.settings.new_pianos); }
        if shown.is_none_or(|s| s.settings.storage != self.settings.storage) { write_value(out, "settings.storage", &self.settings.storage); }
        if shown.is_none_or(|s| s.settings.version != self.settings.version) { write_value(out, "settings.version", &self.settings.version); }
        if shown.is_none_or(|s| s.settings.screens != self.settings.screens) { write_value(out, "settings.screens", &self.settings.screens); }
        if shown.is_none_or(|s| s.settings.server != self.settings.server) { write_value(out, "settings.server", &self.settings.server); }
        if shown.is_none_or(|s| s.settings.account_title != self.settings.account_title) { write_value(out, "settings.accountTitle", &self.settings.account_title); }
        if shown.is_none_or(|s| s.settings.account_text != self.settings.account_text) { write_value(out, "settings.accountText", &self.settings.account_text); }
        if shown.is_none_or(|s| s.settings.signed_in != self.settings.signed_in) { write_value(out, "settings.signedIn", &self.settings.signed_in); }
        if shown.is_none_or(|s| s.settings.signed_out != self.settings.signed_out) { write_value(out, "settings.signedOut", &self.settings.signed_out); }
        if shown.is_none_or(|s| s.settings.can_sign_in != self.settings.can_sign_in) { write_value(out, "settings.canSignIn", &self.settings.can_sign_in); }
        if shown.is_none_or(|s| s.settings.can_sync != self.settings.can_sync) { write_value(out, "settings.canSync", &self.settings.can_sync); }
        if shown.is_none_or(|s| s.test.key != self.test.key) { write_value(out, "test.key", &self.test.key); }
        if shown.is_none_or(|s| s.test.key_options != self.test.key_options) { write_value(out, "test.keyOptions", &self.test.key_options); }
        if shown.is_none_or(|s| s.test.strings != self.test.strings) { write_value(out, "test.strings", &self.test.strings); }
        if shown.is_none_or(|s| s.test.off != self.test.off) { write_value(out, "test.off", &self.test.off); }
        if shown.is_none_or(|s| s.test.off_shown != self.test.off_shown) { write_value(out, "test.offShown", &self.test.off_shown); }
        if shown.is_none_or(|s| s.test.spread != self.test.spread) { write_value(out, "test.spread", &self.test.spread); }
        if shown.is_none_or(|s| s.test.spread_shown != self.test.spread_shown) { write_value(out, "test.spreadShown", &self.test.spread_shown); }
        if shown.is_none_or(|s| s.recording.session != self.recording.session) { write_value(out, "recording.session", &self.recording.session); }
        if shown.is_none_or(|s| s.recording.condition != self.recording.condition) { write_value(out, "recording.condition", &self.recording.condition); }
        if shown.is_none_or(|s| s.recording.parts != self.recording.parts) { write_value(out, "recording.parts", &self.recording.parts); }
        if shown.is_none_or(|s| s.recording.total != self.recording.total) { write_value(out, "recording.total", &self.recording.total); }
        if shown.is_none_or(|s| s.recording.running != self.recording.running) { write_value(out, "recording.running", &self.recording.running); }
        if shown.is_none_or(|s| s.recording.idle != self.recording.idle) { write_value(out, "recording.idle", &self.recording.idle); }
        if shown.is_none_or(|s| s.recording.big != self.recording.big) { write_value(out, "recording.big", &self.recording.big); }
        if shown.is_none_or(|s| s.recording.how != self.recording.how) { write_value(out, "recording.how", &self.recording.how); }
        if shown.is_none_or(|s| s.recording.progress != self.recording.progress) { write_value(out, "recording.progress", &self.recording.progress); }
        if shown.is_none_or(|s| s.recording.message != self.recording.message) { write_value(out, "recording.message", &self.recording.message); }
        if shown.is_none_or(|s| s.recording.message_tone != self.recording.message_tone) { write_value(out, "recording.messageTone", &self.recording.message_tone); }
        if shown.is_none_or(|s| s.recording.needs_ready != self.recording.needs_ready) { write_value(out, "recording.needsReady", &self.recording.needs_ready); }
        if shown.is_none_or(|s| s.recording.needs_done != self.recording.needs_done) { write_value(out, "recording.needsDone", &self.recording.needs_done); }
        if shown.is_none_or(|s| s.news.unread != self.news.unread) { write_value(out, "news.unread", &self.news.unread); }
        if shown.is_none_or(|s| s.news.list != self.news.list) { write_value(out, "news.list", &self.news.list); }
    }
}

/// Everything a control can ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    AppOpen { screen: Screen },
    AppClose,
    AppTab { tab: String },
    AppToggleMic,
    AppShowWrongPiano,
    AppClearNotice,
    PianoOpen { id: String },
    PianoSetNewName { value: String },
    PianoSetNewPlainLow { value: String },
    PianoAdd,
    PianoSetName { value: String },
    PianoSetPlainLow { value: String },
    PianoSetA4 { value: f64 },
    PianoExport,
    PianoAskNewVisit,
    PianoCancelNewVisit,
    PianoStartVisit,
    PianoToggleMoveGroup { id: String },
    PianoSetMoveTo { value: String },
    PianoMove,
    PianoKeepStrikes,
    TuneStep { by: i64 },
    TuneToggleLock,
    TuneStopFollowing,
    TuneSetWave { value: String },
    TuneSkipSweep,
    TuneSweepFirst,
    TuneCheck,
    TunePickKey { x: f64, y: f64 },
    TuneSlideKey { x: f64 },
    TunePlayStrike { id: String },
    TuneBanner,
    TuneNextStep,
    TunePreviousStep,
    TuneShowGraph { value: String },
    TuneSizeGraph { value: String },
    TuneTapGraph { graph: String, x: f64, y: f64 },
    TuneZoomGraph { graph: String, by: f64, x: f64, y: f64, dx: f64, dy: f64 },
    TuneWholeGraph,
    SweepSetPass { value: String },
    SweepPickKey { x: f64, y: f64 },
    SweepSlideKey { x: f64 },
    SweepRestart,
    SweepRedoWeak,
    SweepSkip,
    SweepLockCurve,
    SweepUnlockCurve,
    CheckStep { by: i64 },
    CheckPickKey { x: f64, y: f64 },
    CheckSlideKey { x: f64 },
    CheckSetInterval { value: String },
    CheckSetOffBy { value: f64 },
    CheckStrike,
    CheckPlay { id: String },
    OctaveSetTestKey { value: String },
    OctaveSetTestWidth { value: f64 },
    OctaveStrike,
    ClientSetVisit { value: String },
    ClientSetView { value: String },
    ClientPresent,
    ClientStopPresenting,
    ClientPickKey { x: f64, y: f64 },
    ClientPickPlot { x: f64, y: f64 },
    ClientPlayAll,
    ClientStartSelfCheck,
    ClientStopSelfCheck,
    ClientSkipKey,
    ClientSendSelfCheck,
    ClientOpenSelfCheck,
    MethodsSetCurve { value: String },
    MethodsSetShowSweep { value: bool },
    MethodsSetKeyboardFit { value: String },
    MethodsSetStringFit { value: String },
    MethodsReset,
    PlanSetTemperament { value: String },
    PlanSetRaise { value: String },
    PlanSetCap { value: String },
    PlanSetKind { value: String },
    PlanSetOrder { value: String },
    PlanReset,
    StepsGo { id: String },
    SettingsSetA4 { value: f64 },
    SettingsSetCurve { value: String },
    SettingsSetTemperament { value: String },
    SettingsSetTheme { value: String },
    SettingsSetLanguage { value: String },
    SettingsSetKeyNames { value: String },
    SettingsSetTestPiano { value: bool },
    SettingsSetNewDetector { value: bool },
    SettingsSetServer { value: String },
    SettingsSignIn,
    SettingsSignOut,
    SettingsSync,
    TestSetKey { value: String },
    TestSetStrings { value: String },
    TestSetOff { value: f64 },
    TestSetSpread { value: f64 },
    TestStrike,
    TestCloser,
    TestNext,
    TestNoise { kind: String },
    TestStop,
    RecordingSetCondition { value: String },
    RecordingNewSession,
    RecordingStart { id: String },
    RecordingPause,
    RecordingReady,
    RecordingDone,
    RecordingSkip,
    RecordingExport,
}
impl Action {
    /// Reads `{"do": "tune.step", "by": 1}`.
    pub fn read(args: &Args) -> Option<Action> {
        Some(match args.name() {
            "app.open" => Action::AppOpen { screen: args.screen("screen")? },
            "app.close" => Action::AppClose,
            "app.tab" => Action::AppTab { tab: args.text("tab")? },
            "app.toggleMic" => Action::AppToggleMic,
            "app.showWrongPiano" => Action::AppShowWrongPiano,
            "app.clearNotice" => Action::AppClearNotice,
            "piano.open" => Action::PianoOpen { id: args.text("id")? },
            "piano.setNewName" => Action::PianoSetNewName { value: args.text("value")? },
            "piano.setNewPlainLow" => Action::PianoSetNewPlainLow { value: args.text("value")? },
            "piano.add" => Action::PianoAdd,
            "piano.setName" => Action::PianoSetName { value: args.text("value")? },
            "piano.setPlainLow" => Action::PianoSetPlainLow { value: args.text("value")? },
            "piano.setA4" => Action::PianoSetA4 { value: args.number("value")? },
            "piano.export" => Action::PianoExport,
            "piano.askNewVisit" => Action::PianoAskNewVisit,
            "piano.cancelNewVisit" => Action::PianoCancelNewVisit,
            "piano.startVisit" => Action::PianoStartVisit,
            "piano.toggleMoveGroup" => Action::PianoToggleMoveGroup { id: args.text("id")? },
            "piano.setMoveTo" => Action::PianoSetMoveTo { value: args.text("value")? },
            "piano.move" => Action::PianoMove,
            "piano.keepStrikes" => Action::PianoKeepStrikes,
            "tune.step" => Action::TuneStep { by: args.int("by")? },
            "tune.toggleLock" => Action::TuneToggleLock,
            "tune.stopFollowing" => Action::TuneStopFollowing,
            "tune.setWave" => Action::TuneSetWave { value: args.text("value")? },
            "tune.skipSweep" => Action::TuneSkipSweep,
            "tune.sweepFirst" => Action::TuneSweepFirst,
            "tune.check" => Action::TuneCheck,
            "tune.pickKey" => Action::TunePickKey { x: args.number("x")?, y: args.number("y")? },
            "tune.slideKey" => Action::TuneSlideKey { x: args.number("x")? },
            "tune.playStrike" => Action::TunePlayStrike { id: args.text("id")? },
            "tune.banner" => Action::TuneBanner,
            "tune.nextStep" => Action::TuneNextStep,
            "tune.previousStep" => Action::TunePreviousStep,
            "tune.showGraph" => Action::TuneShowGraph { value: args.text("value")? },
            "tune.sizeGraph" => Action::TuneSizeGraph { value: args.text("value")? },
            "tune.tapGraph" => Action::TuneTapGraph { graph: args.text("graph")?, x: args.number("x")?, y: args.number("y")? },
            "tune.zoomGraph" => Action::TuneZoomGraph { graph: args.text("graph")?, by: args.number("by")?, x: args.number("x")?, y: args.number("y")?, dx: args.number("dx")?, dy: args.number("dy")? },
            "tune.wholeGraph" => Action::TuneWholeGraph,
            "sweep.setPass" => Action::SweepSetPass { value: args.text("value")? },
            "sweep.pickKey" => Action::SweepPickKey { x: args.number("x")?, y: args.number("y")? },
            "sweep.slideKey" => Action::SweepSlideKey { x: args.number("x")? },
            "sweep.restart" => Action::SweepRestart,
            "sweep.redoWeak" => Action::SweepRedoWeak,
            "sweep.skip" => Action::SweepSkip,
            "sweep.lockCurve" => Action::SweepLockCurve,
            "sweep.unlockCurve" => Action::SweepUnlockCurve,
            "check.step" => Action::CheckStep { by: args.int("by")? },
            "check.pickKey" => Action::CheckPickKey { x: args.number("x")?, y: args.number("y")? },
            "check.slideKey" => Action::CheckSlideKey { x: args.number("x")? },
            "check.setInterval" => Action::CheckSetInterval { value: args.text("value")? },
            "check.setOffBy" => Action::CheckSetOffBy { value: args.number("value")? },
            "check.strike" => Action::CheckStrike,
            "check.play" => Action::CheckPlay { id: args.text("id")? },
            "octave.setTestKey" => Action::OctaveSetTestKey { value: args.text("value")? },
            "octave.setTestWidth" => Action::OctaveSetTestWidth { value: args.number("value")? },
            "octave.strike" => Action::OctaveStrike,
            "client.setVisit" => Action::ClientSetVisit { value: args.text("value")? },
            "client.setView" => Action::ClientSetView { value: args.text("value")? },
            "client.present" => Action::ClientPresent,
            "client.stopPresenting" => Action::ClientStopPresenting,
            "client.pickKey" => Action::ClientPickKey { x: args.number("x")?, y: args.number("y")? },
            "client.pickPlot" => Action::ClientPickPlot { x: args.number("x")?, y: args.number("y")? },
            "client.playAll" => Action::ClientPlayAll,
            "client.startSelfCheck" => Action::ClientStartSelfCheck,
            "client.stopSelfCheck" => Action::ClientStopSelfCheck,
            "client.skipKey" => Action::ClientSkipKey,
            "client.sendSelfCheck" => Action::ClientSendSelfCheck,
            "client.openSelfCheck" => Action::ClientOpenSelfCheck,
            "methods.setCurve" => Action::MethodsSetCurve { value: args.text("value")? },
            "methods.setShowSweep" => Action::MethodsSetShowSweep { value: args.boolean("value")? },
            "methods.setKeyboardFit" => Action::MethodsSetKeyboardFit { value: args.text("value")? },
            "methods.setStringFit" => Action::MethodsSetStringFit { value: args.text("value")? },
            "methods.reset" => Action::MethodsReset,
            "plan.setTemperament" => Action::PlanSetTemperament { value: args.text("value")? },
            "plan.setRaise" => Action::PlanSetRaise { value: args.text("value")? },
            "plan.setCap" => Action::PlanSetCap { value: args.text("value")? },
            "plan.setKind" => Action::PlanSetKind { value: args.text("value")? },
            "plan.setOrder" => Action::PlanSetOrder { value: args.text("value")? },
            "plan.reset" => Action::PlanReset,
            "steps.go" => Action::StepsGo { id: args.text("id")? },
            "settings.setA4" => Action::SettingsSetA4 { value: args.number("value")? },
            "settings.setCurve" => Action::SettingsSetCurve { value: args.text("value")? },
            "settings.setTemperament" => Action::SettingsSetTemperament { value: args.text("value")? },
            "settings.setTheme" => Action::SettingsSetTheme { value: args.text("value")? },
            "settings.setLanguage" => Action::SettingsSetLanguage { value: args.text("value")? },
            "settings.setKeyNames" => Action::SettingsSetKeyNames { value: args.text("value")? },
            "settings.setTestPiano" => Action::SettingsSetTestPiano { value: args.boolean("value")? },
            "settings.setNewDetector" => Action::SettingsSetNewDetector { value: args.boolean("value")? },
            "settings.setServer" => Action::SettingsSetServer { value: args.text("value")? },
            "settings.signIn" => Action::SettingsSignIn,
            "settings.signOut" => Action::SettingsSignOut,
            "settings.sync" => Action::SettingsSync,
            "test.setKey" => Action::TestSetKey { value: args.text("value")? },
            "test.setStrings" => Action::TestSetStrings { value: args.text("value")? },
            "test.setOff" => Action::TestSetOff { value: args.number("value")? },
            "test.setSpread" => Action::TestSetSpread { value: args.number("value")? },
            "test.strike" => Action::TestStrike,
            "test.closer" => Action::TestCloser,
            "test.next" => Action::TestNext,
            "test.noise" => Action::TestNoise { kind: args.text("kind")? },
            "test.stop" => Action::TestStop,
            "recording.setCondition" => Action::RecordingSetCondition { value: args.text("value")? },
            "recording.newSession" => Action::RecordingNewSession,
            "recording.start" => Action::RecordingStart { id: args.text("id")? },
            "recording.pause" => Action::RecordingPause,
            "recording.ready" => Action::RecordingReady,
            "recording.done" => Action::RecordingDone,
            "recording.skip" => Action::RecordingSkip,
            "recording.export" => Action::RecordingExport,
            _ => return None,
        })
    }
}
