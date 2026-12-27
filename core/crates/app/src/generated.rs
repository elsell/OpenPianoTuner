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
    Home,
    Sweep,
    Tune,
    Check,
    Octave,
    Client,
    Settings,
    Piano,
    Previous,
    Next,
    Skip,
    Mic,
    Recording,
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
    Move,
    History,
    Test,
    SelfCheck,
    Present,
    Larger,
    Smaller,
    Whole,
    Gift,
    Account,
    People,
    Person,
    Calendar,
    Activity,
    Note,
    Edit,
    Money,
    Invoice,
    Estimate,
    Repeat,
    Copy,
    Undo,
    Remind,
    Report,
    Price,
    Discount,
    PayPlan,
    Wallet,
    Shop,
    Preview,
    Open,
    Camera,
    Photo,
}
impl Icon {
    pub const ALL: [Icon; 61] = [Icon::Home, Icon::Sweep, Icon::Tune, Icon::Check, Icon::Octave, Icon::Client, Icon::Settings, Icon::Piano, Icon::Previous, Icon::Next, Icon::Skip, Icon::Mic, Icon::Recording, Icon::Lock, Icon::Unlock, Icon::Play, Icon::Stop, Icon::Add, Icon::Share, Icon::More, Icon::Restart, Icon::Close, Icon::Down, Icon::CheckMark, Icon::Warning, Icon::Info, Icon::Methods, Icon::Plan, Icon::Move, Icon::History, Icon::Test, Icon::SelfCheck, Icon::Present, Icon::Larger, Icon::Smaller, Icon::Whole, Icon::Gift, Icon::Account, Icon::People, Icon::Person, Icon::Calendar, Icon::Activity, Icon::Note, Icon::Edit, Icon::Money, Icon::Invoice, Icon::Estimate, Icon::Repeat, Icon::Copy, Icon::Undo, Icon::Remind, Icon::Report, Icon::Price, Icon::Discount, Icon::PayPlan, Icon::Wallet, Icon::Shop, Icon::Preview, Icon::Open, Icon::Camera, Icon::Photo];
    pub fn word(self) -> &'static str {
        match self {
            Icon::Home => "home",
            Icon::Sweep => "sweep",
            Icon::Tune => "tune",
            Icon::Check => "check",
            Icon::Octave => "octave",
            Icon::Client => "client",
            Icon::Settings => "settings",
            Icon::Piano => "piano",
            Icon::Previous => "previous",
            Icon::Next => "next",
            Icon::Skip => "skip",
            Icon::Mic => "mic",
            Icon::Recording => "recording",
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
            Icon::Move => "move",
            Icon::History => "history",
            Icon::Test => "test",
            Icon::SelfCheck => "selfCheck",
            Icon::Present => "present",
            Icon::Larger => "larger",
            Icon::Smaller => "smaller",
            Icon::Whole => "whole",
            Icon::Gift => "gift",
            Icon::Account => "account",
            Icon::People => "people",
            Icon::Person => "person",
            Icon::Calendar => "calendar",
            Icon::Activity => "activity",
            Icon::Note => "note",
            Icon::Edit => "edit",
            Icon::Money => "money",
            Icon::Invoice => "invoice",
            Icon::Estimate => "estimate",
            Icon::Repeat => "repeat",
            Icon::Copy => "copy",
            Icon::Undo => "undo",
            Icon::Remind => "remind",
            Icon::Report => "report",
            Icon::Price => "price",
            Icon::Discount => "discount",
            Icon::PayPlan => "payPlan",
            Icon::Wallet => "wallet",
            Icon::Shop => "shop",
            Icon::Preview => "preview",
            Icon::Open => "open",
            Icon::Camera => "camera",
            Icon::Photo => "photo",
        }
    }
    pub fn from_word(word: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// The parts of the app, each with tabs of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Area {
    #[default]
    Business,
    Tuning,
}
impl Area {
    pub const ALL: [Area; 2] = [Area::Business, Area::Tuning];
    pub fn word(self) -> &'static str {
        match self {
            Area::Business => "business",
            Area::Tuning => "tuning",
        }
    }
    pub fn from_word(word: &str) -> Option<Area> {
        Area::ALL.into_iter().find(|v| v.word() == word)
    }
}
/// Every screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Screen {
    #[default]
    Account,
    Activity,
    AddressLists,
    Advanced,
    Card,
    Check,
    Checks,
    Client,
    ClientEdit,
    ClientInfo,
    Clients,
    Due,
    Earnings,
    Estimate,
    Estimates,
    Inspection,
    Invoice,
    InvoiceAdd,
    InvoiceLine,
    InvoicePage,
    LastTuning,
    Methods,
    MoveStrikes,
    NewPiano,
    NewPianos,
    News,
    Nudge,
    Octave,
    Part,
    PastWork,
    Pay,
    PayPart,
    PayPlan,
    Paying,
    Payment,
    Photo,
    Piano,
    PianoSettings,
    Pianos,
    PitchRaise,
    Plan,
    Price,
    Prices,
    Recording,
    Refund,
    Reminder,
    Repeat,
    Repeats,
    Report,
    SelfCheck,
    Settings,
    Shop,
    Steps,
    Stiffness,
    Sweep,
    Temperament,
    TestPiano,
    Today,
    Tune,
    Visit,
}
impl Screen {
    pub const ALL: [Screen; 60] = [Screen::Account, Screen::Activity, Screen::AddressLists, Screen::Advanced, Screen::Card, Screen::Check, Screen::Checks, Screen::Client, Screen::ClientEdit, Screen::ClientInfo, Screen::Clients, Screen::Due, Screen::Earnings, Screen::Estimate, Screen::Estimates, Screen::Inspection, Screen::Invoice, Screen::InvoiceAdd, Screen::InvoiceLine, Screen::InvoicePage, Screen::LastTuning, Screen::Methods, Screen::MoveStrikes, Screen::NewPiano, Screen::NewPianos, Screen::News, Screen::Nudge, Screen::Octave, Screen::Part, Screen::PastWork, Screen::Pay, Screen::PayPart, Screen::PayPlan, Screen::Paying, Screen::Payment, Screen::Photo, Screen::Piano, Screen::PianoSettings, Screen::Pianos, Screen::PitchRaise, Screen::Plan, Screen::Price, Screen::Prices, Screen::Recording, Screen::Refund, Screen::Reminder, Screen::Repeat, Screen::Repeats, Screen::Report, Screen::SelfCheck, Screen::Settings, Screen::Shop, Screen::Steps, Screen::Stiffness, Screen::Sweep, Screen::Temperament, Screen::TestPiano, Screen::Today, Screen::Tune, Screen::Visit];
    pub fn word(self) -> &'static str {
        match self {
            Screen::Account => "account",
            Screen::Activity => "activity",
            Screen::AddressLists => "addressLists",
            Screen::Advanced => "advanced",
            Screen::Card => "card",
            Screen::Check => "check",
            Screen::Checks => "checks",
            Screen::Client => "client",
            Screen::ClientEdit => "clientEdit",
            Screen::ClientInfo => "clientInfo",
            Screen::Clients => "clients",
            Screen::Due => "due",
            Screen::Earnings => "earnings",
            Screen::Estimate => "estimate",
            Screen::Estimates => "estimates",
            Screen::Inspection => "inspection",
            Screen::Invoice => "invoice",
            Screen::InvoiceAdd => "invoiceAdd",
            Screen::InvoiceLine => "invoiceLine",
            Screen::InvoicePage => "invoicePage",
            Screen::LastTuning => "lastTuning",
            Screen::Methods => "methods",
            Screen::MoveStrikes => "moveStrikes",
            Screen::NewPiano => "newPiano",
            Screen::NewPianos => "newPianos",
            Screen::News => "news",
            Screen::Nudge => "nudge",
            Screen::Octave => "octave",
            Screen::Part => "part",
            Screen::PastWork => "pastWork",
            Screen::Pay => "pay",
            Screen::PayPart => "payPart",
            Screen::PayPlan => "payPlan",
            Screen::Paying => "paying",
            Screen::Payment => "payment",
            Screen::Photo => "photo",
            Screen::Piano => "piano",
            Screen::PianoSettings => "pianoSettings",
            Screen::Pianos => "pianos",
            Screen::PitchRaise => "pitchRaise",
            Screen::Plan => "plan",
            Screen::Price => "price",
            Screen::Prices => "prices",
            Screen::Recording => "recording",
            Screen::Refund => "refund",
            Screen::Reminder => "reminder",
            Screen::Repeat => "repeat",
            Screen::Repeats => "repeats",
            Screen::Report => "report",
            Screen::SelfCheck => "selfCheck",
            Screen::Settings => "settings",
            Screen::Shop => "shop",
            Screen::Steps => "steps",
            Screen::Stiffness => "stiffness",
            Screen::Sweep => "sweep",
            Screen::Temperament => "temperament",
            Screen::TestPiano => "testPiano",
            Screen::Today => "today",
            Screen::Tune => "tune",
            Screen::Visit => "visit",
        }
    }
    pub fn from_word(word: &str) -> Option<Screen> {
        Screen::ALL.into_iter().find(|v| v.word() == word)
    }
}
impl Screen {
    /// Which part of the app it is a tab of, if it is one.
    pub fn area(self) -> Option<Area> {
        match self {
            Screen::Today | Screen::Clients | Screen::Pianos | Screen::Earnings => Some(Area::Business),
            Screen::Sweep | Screen::Tune | Screen::Check | Screen::Octave | Screen::Client => Some(Area::Tuning),
            _ => None,
        }
    }
    /// It opens over what is there, to be closed again.
    pub fn is_sheet(self) -> bool {
        matches!(self, Screen::Account | Screen::AddressLists | Screen::Advanced | Screen::Checks | Screen::ClientEdit | Screen::InvoiceAdd | Screen::InvoiceLine | Screen::LastTuning | Screen::Methods | Screen::MoveStrikes | Screen::NewPiano | Screen::NewPianos | Screen::News | Screen::Nudge | Screen::Part | Screen::PastWork | Screen::Pay | Screen::PayPart | Screen::Payment | Screen::Photo | Screen::Piano | Screen::PianoSettings | Screen::PitchRaise | Screen::Plan | Screen::Price | Screen::Recording | Screen::Refund | Screen::Reminder | Screen::SelfCheck | Screen::Settings | Screen::Steps | Screen::Stiffness | Screen::Temperament | Screen::TestPiano)
    }
    /// It listens to the piano, so it only ever changes with the app.
    pub fn is_live(self) -> bool {
        matches!(self, Screen::Check | Screen::Client | Screen::Octave | Screen::Recording | Screen::SelfCheck | Screen::Sweep | Screen::Tune)
    }
}
/// What a pack of newer screens has to say to be for this app, and what the screens and words are that it came with (design/src/pack.ts).
pub const FITS: &str = "93b9a1aa07d86cc6";
pub const HASH: &str = "43311b1147ae61f9";
/// What a screen can name: components, actions and live values, by the field that names them.
pub const NAMES: [(&str, &[&str]); 3] = [
    ("type", &["row", "split", "panel", "section", "text", "stat", "badge", "banner", "empty", "button", "choice", "toggle", "slider", "numberField", "textField", "dateField", "link", "list", "groupedList", "photos", "status", "reading", "graphs", "graph", "drawing"]),
    ("do", &["app.open", "app.close", "app.tab", "app.leave", "app.toggleMic", "app.showWrongPiano", "app.clearNotice", "news.toggle", "today.goOn", "today.openVisit", "pianos.setSearch", "piano.open", "piano.setNewName", "piano.setNewPlainLow", "piano.add", "piano.setName", "piano.setPlainLow", "piano.setA4", "piano.export", "piano.askNewVisit", "piano.cancelNewVisit", "piano.startVisit", "piano.toggleMoveGroup", "piano.setMoveTo", "piano.move", "piano.setSearch", "piano.goOn", "piano.keepStrikes", "clients.setSearch", "clients.open", "clients.new", "clients.newForPiano", "clients.edit", "clients.setName", "clients.setPhone", "clients.setEmail", "clients.setAddress", "clients.pickAddress", "clients.setNote", "clients.add", "clients.askDelete", "clients.keep", "clients.delete", "clients.reach", "clients.addPiano", "past.setText", "past.pickFile", "past.change", "past.add", "past.askUndo", "past.undo", "past.keep", "card.open", "card.start", "card.visit", "card.look", "card.openSelfCheck", "card.setClient", "card.setNewClient", "card.openClient", "card.setMaker", "card.setSerial", "card.setYear", "card.setPlace", "card.setEvery", "card.setTunedBefore", "card.setNext", "service.open", "service.tune", "service.openClient", "service.setNote", "service.setTuned", "inspection.pick", "inspection.open", "inspection.restFine", "part.setHow", "part.setNote", "photo.take", "photo.choose", "photo.open", "photo.setNote", "photo.setPart", "photo.askDelete", "photo.keep", "photo.delete", "invoice.ofVisit", "invoice.ofClient", "invoice.ofNobody", "invoice.open", "invoice.copy", "invoice.add", "invoice.addOwn", "invoice.addOff", "invoice.openLine", "invoice.share", "invoice.turnPage", "invoice.openPayment", "invoice.setClient", "invoice.setNumber", "invoice.setOn", "invoice.setDue", "invoice.setNote", "invoice.askDelete", "invoice.askCancel", "invoice.keep", "invoice.delete", "invoice.cancel", "invoice.restore", "invoice.repeat", "payPlan.setKind", "payPlan.openPart", "payPlan.add", "payPart.setKind", "payPart.setRate", "payPart.setAmount", "payPart.setDue", "payPart.remove", "estimate.ofNobody", "estimate.ofClient", "estimate.ofVisit", "estimate.open", "estimate.share", "estimate.accept", "estimate.decline", "estimate.reopen", "estimate.invoice", "estimate.setUntil", "estimate.copy", "estimates.setSearch", "repeat.new", "repeat.open", "repeat.make", "repeat.makeThis", "repeat.skip", "repeat.stop", "repeat.goOn", "repeat.setEvery", "repeat.setNext", "repeat.setUntil", "repeat.openMade", "items.setSearch", "line.setText", "line.setCount", "line.setEach", "line.setTaxed", "line.setOffKind", "line.setOffRate", "line.setOffAmount", "line.keep", "line.remove", "nudge.open", "nudge.setLetter", "nudge.send", "nudge.share", "pay.open", "pay.ofVisit", "pay.quick", "pay.for", "pay.setItem", "pay.setPrice", "pay.setClient", "pay.setAmount", "pay.setTip", "pay.setOwnTip", "pay.setHow", "pay.setGiven", "pay.setOwnGiven", "pay.setNote", "pay.sendLink", "pay.done", "pay.undo", "pay.close", "payment.setAmount", "payment.setTip", "payment.setFee", "payment.setHow", "payment.setOn", "payment.setNote", "payment.remove", "refund.open", "refund.setAmount", "refund.setHow", "refund.setNote", "refund.done", "earnings.show", "earnings.setSearch", "earnings.pickMonth", "earnings.setRemind", "report.setPeriod", "report.export", "shop.setName", "shop.setAddress", "shop.pickAddress", "areas.toggle", "shop.setPhone", "shop.setEmail", "shop.setTaxNumber", "shop.setTax", "shop.setTaxRate", "shop.setTerms", "shop.setHowToPay", "shop.setCurrency", "shop.setVenmo", "shop.setVenmoBusiness", "shop.tryVenmo", "shop.setTips", "shop.openPrice", "shop.addPrice", "price.setName", "price.setAmount", "price.setTaxed", "price.setUsual", "price.remove", "due.open", "due.setLetter", "due.send", "due.later", "due.openCard", "due.setUsual", "due.setRemind", "activity.ofClient", "tune.step", "tune.toggleLock", "tune.stopFollowing", "tune.setWave", "tune.skipSweep", "tune.sweepFirst", "tune.check", "tune.pickKey", "tune.slideKey", "tune.playStrike", "tune.banner", "tune.nextStep", "tune.previousStep", "tune.showGraph", "tune.sizeGraph", "tune.tapGraph", "tune.zoomGraph", "tune.wholeGraph", "sweep.setPass", "sweep.pickKey", "sweep.slideKey", "sweep.restart", "sweep.redoWeak", "sweep.skip", "sweep.lockCurve", "sweep.unlockCurve", "check.step", "check.pickKey", "check.slideKey", "check.setInterval", "check.setOffBy", "check.strike", "check.play", "octave.setTestKey", "octave.setTestWidth", "octave.strike", "client.setVisit", "client.setView", "client.present", "client.stopPresenting", "client.pickKey", "client.pickPlot", "client.playAll", "client.startSelfCheck", "client.stopSelfCheck", "client.skipKey", "client.sendSelfCheck", "methods.setCurve", "methods.setShowSweep", "methods.setKeyboardFit", "methods.setStringFit", "methods.reset", "plan.setTemperament", "plan.setRaise", "plan.setCap", "plan.setKind", "plan.setOrder", "plan.reset", "steps.go", "settings.setA4", "settings.setCurve", "settings.setTemperament", "settings.setTheme", "settings.setLanguage", "settings.setKeyNames", "settings.setTestPiano", "settings.setNewDetector", "settings.setMobileData", "settings.setServer", "settings.signIn", "settings.signOut", "settings.sync", "test.setKey", "test.setStrings", "test.setOff", "test.setSpread", "test.strike", "test.closer", "test.next", "test.noise", "test.stop", "recording.setCondition", "recording.newSession", "recording.start", "recording.pause", "recording.ready", "recording.done", "recording.skip", "recording.export"]),
    ("state", &["app.micOn", "app.micTitle", "app.micIcon", "app.notice", "app.hasNotice", "app.testPiano", "today.date", "today.isWorking", "today.visit", "today.struck", "today.pianos", "today.due", "today.unpaid", "today.hasUnpaid", "today.ready", "today.hasReady", "today.lately", "today.hasLately", "pianos.list", "pianos.search", "pianos.hasMany", "piano.name", "piano.visit", "piano.list", "piano.search", "piano.hasMany", "piano.canGoOn", "piano.newName", "piano.newPlainLow", "piano.newPlainLowOptions", "piano.rename", "piano.a4", "piano.strings", "piano.plainLow", "piano.plainLowOptions", "piano.visitInfo", "piano.askNewVisit", "piano.wrongPiano", "piano.hasWrongPiano", "piano.moveIntro", "piano.moveGroups", "piano.moveTo", "piano.moveToOptions", "piano.canMove", "clients.none", "clients.has", "clients.search", "clients.list", "clients.title", "clients.ways", "clients.note", "clients.pianos", "clients.visits", "clients.invoices", "clients.estimates", "clients.hasEstimates", "clients.repeats", "clients.hasRepeats", "clients.formTitle", "clients.isNew", "clients.canAdd", "clients.name", "clients.phone", "clients.email", "clients.address", "clients.addressRows", "clients.formNote", "clients.canDelete", "clients.askDelete", "past.asks", "past.text", "past.problem", "past.hasProblem", "past.has", "past.summary", "past.more", "past.hasMore", "past.rows", "past.trouble", "past.hasTrouble", "past.canAdd", "past.add", "past.done", "past.hasDone", "past.before", "past.hasBefore", "past.askUndo", "past.undo", "card.title", "card.subtitle", "card.due", "card.startTitle", "card.visitTitle", "card.canLook", "card.client", "card.clientOptions", "card.newClient", "card.hasClient", "card.maker", "card.serial", "card.year", "card.place", "card.every", "card.everyOptions", "card.tunedBefore", "card.next", "card.hasPhotos", "card.photos", "card.visits", "service.title", "service.subtitle", "service.summary", "service.struck", "service.tuneTitle", "service.canTune", "service.client", "service.hasClient", "service.note", "service.tuned", "service.photos", "service.invoiced", "service.notInvoiced", "service.estimates", "service.hasEstimates", "service.canPay", "service.invoice", "invoice.title", "invoice.subtitle", "invoice.client", "invoice.clientOptions", "invoice.nameless", "invoice.big", "invoice.bigTitle", "invoice.standing", "invoice.tone", "invoice.isChanged", "invoice.lines", "invoice.sums", "invoice.hasSums", "invoice.plan", "invoice.hasPlan", "invoice.noPlan", "invoice.planDetail", "invoice.canRepeat", "invoice.repeatTitle", "invoice.hasPaid", "invoice.payments", "invoice.canEdit", "invoice.canShare", "invoice.shareTitle", "invoice.canPay", "invoice.canRemind", "invoice.pageTitle", "invoice.number", "invoice.on", "invoice.due", "invoice.note", "invoice.canDelete", "invoice.canCancel", "invoice.askDelete", "invoice.askCancel", "invoice.isCancelled", "items.title", "items.search", "items.hasMany", "items.list", "items.canTakeOff", "line.title", "line.isItem", "line.isOff", "line.text", "line.count", "line.each", "line.amount", "line.unit", "line.step", "line.hasTax", "line.taxed", "line.offKind", "line.offPercent", "line.offFixed", "line.offRate", "line.offAmount", "line.canKeep", "payPlan.total", "payPlan.kind", "payPlan.kindOptions", "payPlan.hasParts", "payPlan.parts", "payPlan.canAdd", "payPlan.isEstimate", "payPlan.isOver", "payPart.title", "payPart.comesTo", "payPart.isRest", "payPart.isOwn", "payPart.kind", "payPart.percent", "payPart.fixed", "payPart.rate", "payPart.amount", "payPart.unit", "payPart.step", "payPart.due", "estimates.none", "estimates.has", "estimates.summary", "estimates.hasMany", "estimates.search", "estimates.open", "estimates.over", "estimates.hasOver", "estimate.title", "estimate.total", "estimate.standing", "estimate.tone", "estimate.until", "estimate.isChanged", "estimate.canEdit", "estimate.canSend", "estimate.canSendAgain", "estimate.canAccept", "estimate.canAcceptEarly", "estimate.canDecline", "estimate.canReopen", "estimate.canInvoice", "estimate.isInvoiced", "estimate.invoice", "estimate.canDelete", "estimate.askDelete", "repeats.none", "repeats.has", "repeats.summary", "repeats.list", "repeats.ready", "repeats.hasReady", "repeat.total", "repeat.standing", "repeat.tone", "repeat.every", "repeat.everyOptions", "repeat.next", "repeat.until", "repeat.isReady", "repeat.canMakeEarly", "repeat.isStopped", "repeat.canStop", "repeat.made", "repeat.hasMade", "repeat.canDelete", "repeat.askDelete", "nudge.title", "nudge.subtitle", "nudge.text", "nudge.letter", "nudge.ways", "pay.subtitle", "pay.unit", "pay.step", "pay.total", "pay.totalDetail", "pay.isOpen", "pay.isPart", "pay.isQuick", "pay.item", "pay.itemOptions", "pay.hasPrice", "pay.price", "pay.client", "pay.clientOptions", "pay.hasOpenInvoices", "pay.openInvoices", "pay.amount", "pay.rest", "pay.hasTips", "pay.tip", "pay.tipOptions", "pay.hasOwnTip", "pay.ownTip", "pay.canPickWay", "pay.how", "pay.howOptions", "pay.hasCash", "pay.given", "pay.givenOptions", "pay.hasOwnGiven", "pay.ownGiven", "pay.hasChange", "pay.change", "pay.hasCode", "pay.codeTitle", "pay.needsVenmo", "pay.hasNote", "pay.note", "pay.canDone", "pay.doneTitle", "pay.isDone", "pay.doneWord", "pay.doneText", "payment.title", "payment.isIn", "payment.isBack", "payment.amount", "payment.tip", "payment.fee", "payment.unit", "payment.step", "payment.how", "payment.howOptions", "payment.on", "payment.note", "payment.canGiveBack", "refund.amount", "refund.unit", "refund.step", "refund.how", "refund.howOptions", "refund.note", "refund.most", "refund.canDone", "refund.doneTitle", "earnings.summary", "earnings.none", "earnings.has", "earnings.month", "earnings.yearTitle", "earnings.year", "earnings.owed", "earnings.owedDetail", "earnings.owedTone", "earnings.show", "earnings.hasMany", "earnings.search", "earnings.list", "earnings.empty", "earnings.ready", "earnings.hasReady", "earnings.canRemind", "earnings.remind", "earnings.refused", "report.period", "report.periodOptions", "report.taken", "report.before", "report.sums", "report.ways", "report.items", "report.invoiced", "report.hasItems", "report.canExport", "shop.name", "shop.address", "shop.addressRows", "shop.phone", "shop.email", "shop.taxNumber", "shop.tax", "shop.taxRate", "shop.hasTax", "shop.terms", "shop.termsOptions", "shop.howToPay", "shop.paying", "shop.canVenmo", "shop.venmo", "shop.venmoWrong", "shop.hasVenmo", "shop.venmoBusiness", "shop.tips", "shop.tipsOptions", "shop.currency", "shop.currencyOptions", "shop.prices", "shop.pricesDetail", "shop.priceName", "shop.priceAmount", "shop.priceUnit", "shop.priceStep", "shop.priceTaxed", "shop.priceUsual", "inspection.summary", "inspection.finish", "inspection.canFinish", "inspection.hasMeasured", "inspection.notMeasured", "inspection.measured", "inspection.parts", "part.title", "part.subtitle", "part.how", "part.howOptions", "part.against", "part.hasAgainst", "part.note", "part.photos", "photo.camera", "photo.trouble", "photo.hasTrouble", "photo.title", "photo.subtitle", "photo.one", "photo.note", "photo.part", "photo.partOptions", "photo.askDelete", "due.summary", "due.none", "due.has", "due.list", "due.soon", "due.canRemind", "due.remind", "due.refused", "due.usual", "due.usualOptions", "due.title", "due.subtitle", "due.text", "due.letter", "due.ways", "due.laterOptions", "due.later", "activity.title", "activity.list", "tune.word", "tune.why", "tune.tone", "tune.strong", "tune.progress", "tune.letter", "tune.accidental", "tune.octave", "tune.noteTone", "tune.cents", "tune.centsTone", "tune.centsDetail", "tune.following", "tune.unison", "tune.unisonTone", "tune.target", "tune.ring", "tune.wave", "tune.waveDetail", "tune.isTrace", "tune.isBeats", "tune.locked", "tune.lockTitle", "tune.lockIcon", "tune.keysSummary", "tune.graph", "tune.graphBig", "tune.graphZoomed", "tune.curveDetail", "tune.keyDetail", "tune.timeDetail", "tune.spectrumDetail", "tune.partialsDetail", "tune.stiffnessDetail", "tune.soundDetail", "tune.filteredDetail", "tune.risesDetail", "tune.decisionsDetail", "tune.traceDetail", "tune.beatsDetail", "tune.history", "tune.banner", "tune.bannerButton", "tune.bannerTone", "tune.hasBanner", "tune.needsSweep", "tune.isOpen", "tune.sweepWhy", "tune.sweepButton", "tune.checkTitle", "tune.hasCheck", "tune.step", "tune.hasStep", "tune.decisions", "sweep.pass", "sweep.count", "sweep.time", "sweep.perKey", "sweep.key", "sweep.keyState", "sweep.keyTone", "sweep.partials", "sweep.stiffness", "sweep.fit", "sweep.tries", "sweep.message", "sweep.messageTone", "sweep.stiffnessTitle", "sweep.curveTitle", "sweep.curveState", "sweep.curveTone", "sweep.locked", "sweep.unlocked", "sweep.canLock", "sweep.hasWeak", "check.key", "check.keyDetail", "check.intervals", "check.interval", "check.title", "check.expected", "check.heard", "check.heardTone", "check.sure", "check.verdict", "check.verdictTone", "check.offBy", "check.offByShown", "check.saved", "octave.name", "octave.width", "octave.widthTone", "octave.widthDetail", "octave.stage", "octave.stageTone", "octave.verdict", "octave.pairs", "octave.guide", "octave.has", "octave.none", "octave.log", "octave.testKey", "octave.testWidth", "octave.testWidthShown", "client.title", "client.subtitle", "client.visit", "client.visits", "client.view", "client.presenting", "client.working", "client.averageTitle", "client.average", "client.averageDetail", "client.within", "client.withinDetail", "client.clean", "client.cleanDetail", "client.has", "client.none", "client.playing", "client.playTitle", "client.playIcon", "client.selfTitle", "client.selfProgress", "client.selfKey", "client.selfWhere", "client.selfMessage", "client.selfTone", "client.selfRunning", "client.selfDone", "client.selfResults", "client.selfCanSend", "methods.curve", "methods.curveOptions", "methods.curveText", "methods.keyboardFit", "methods.keyboardFitOptions", "methods.keyboardFitText", "methods.stringFit", "methods.stringFitOptions", "methods.stringFitText", "methods.showSweep", "methods.hasSweep", "methods.sweepDetail", "methods.curveName", "methods.changed", "plan.temperament", "plan.temperamentOptions", "plan.temperamentName", "plan.temperamentText", "plan.temperamentGraph", "plan.temperamentCents", "plan.raise", "plan.raiseOptions", "plan.raiseName", "plan.raiseText", "plan.raiseGraph", "plan.raiseOn", "plan.cap", "plan.kind", "plan.raiseWarning", "plan.hasRaiseWarning", "plan.order", "plan.orderOptions", "plan.orderText", "plan.changed", "steps.title", "steps.list", "last.headline", "last.summary", "last.has", "last.none", "last.methods", "settings.a4", "settings.curve", "settings.temperament", "settings.temperamentOptions", "settings.theme", "settings.language", "settings.languageOptions", "settings.hasLanguages", "settings.keyNames", "settings.keyNamesOptions", "settings.newDetector", "settings.newPianos", "settings.storage", "settings.version", "settings.screens", "settings.server", "settings.accountTitle", "settings.accountText", "settings.signedIn", "settings.signedOut", "settings.canSignIn", "settings.canSync", "settings.files", "settings.mobileData", "settings.asksMobileData", "settings.filesOnly", "test.key", "test.keyOptions", "test.strings", "test.off", "test.offShown", "test.spread", "test.spreadShown", "recording.session", "recording.condition", "recording.parts", "recording.total", "recording.running", "recording.idle", "recording.big", "recording.how", "recording.progress", "recording.message", "recording.messageTone", "recording.needsReady", "recording.needsDone", "news.unread", "news.list", "areas.list"]),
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
    PianoParts,
    Earnings,
    InvoicePage,
    PayCode,
}
impl Drawing {
    pub const ALL: [Drawing; 36] = [Drawing::Meter, Drawing::Trace, Drawing::BeatWave, Drawing::TraceBig, Drawing::BeatWaveBig, Drawing::Stiffness, Drawing::Keyboard, Drawing::TuneCurve, Drawing::TimeChart, Drawing::SweepKeyboard, Drawing::Inharmonicity, Drawing::SweepCurve, Drawing::CheckWave, Drawing::CheckGauge, Drawing::CheckChart, Drawing::OctaveScale, Drawing::OctaveWave, Drawing::OctaveKeys, Drawing::ClientPlot, Drawing::ClientKeyboard, Drawing::MethodCurves, Drawing::TemperamentCurves, Drawing::RaiseCurves, Drawing::LastTuning, Drawing::Level, Drawing::Waveform, Drawing::Filtered, Drawing::Spectrum, Drawing::Spectrogram, Drawing::Partials, Drawing::Onsets, Drawing::SelfCheckKeyboard, Drawing::PianoParts, Drawing::Earnings, Drawing::InvoicePage, Drawing::PayCode];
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
            Drawing::PianoParts => "pianoParts",
            Drawing::Earnings => "earnings",
            Drawing::InvoicePage => "invoicePage",
            Drawing::PayCode => "payCode",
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
    Paper,
    Print,
}
impl Ink {
    pub const ALL: [Ink; 22] = [Ink::Background, Ink::Surface, Ink::SurfaceSunken, Ink::Line, Ink::Text, Ink::TextSecondary, Ink::TextMuted, Ink::Accent, Ink::OnAccent, Ink::Good, Ink::Near, Ink::Off, Ink::Inverse, Ink::Scrim, Ink::OnInverse, Ink::Heat0, Ink::Heat1, Ink::Heat2, Ink::Heat3, Ink::Heat4, Ink::Paper, Ink::Print];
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
            Ink::Paper => "paper",
            Ink::Print => "print",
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
    Amount,
    Title,
    Headline,
    Value,
    Body,
    Detail,
    Label,
    Chart,
}
impl TypeRole {
    pub const ALL: [TypeRole; 10] = [TypeRole::Note, TypeRole::Reading, TypeRole::Amount, TypeRole::Title, TypeRole::Headline, TypeRole::Value, TypeRole::Body, TypeRole::Detail, TypeRole::Label, TypeRole::Chart];
    pub fn word(self) -> &'static str {
        match self {
            TypeRole::Note => "note",
            TypeRole::Reading => "reading",
            TypeRole::Amount => "amount",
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
            TypeRole::Amount => 44.0,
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
    pub heading: bool,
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
pub struct TodayState {
    pub date: String,
    pub is_working: bool,
    pub visit: String,
    pub struck: String,
    pub pianos: Vec<Row>,
    pub due: Vec<Row>,
    pub unpaid: Vec<Row>,
    pub has_unpaid: bool,
    pub ready: Vec<Row>,
    pub has_ready: bool,
    pub lately: Vec<Row>,
    pub has_lately: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PianosState {
    pub list: Vec<Row>,
    pub search: String,
    pub has_many: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PianoState {
    pub name: String,
    pub visit: String,
    pub list: Vec<Row>,
    pub search: String,
    pub has_many: bool,
    pub can_go_on: bool,
    pub new_name: String,
    pub new_plain_low: String,
    pub new_plain_low_options: Vec<Choice>,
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
pub struct ClientsState {
    pub none: bool,
    pub has: bool,
    pub search: String,
    pub list: Vec<Row>,
    pub title: String,
    pub ways: Vec<Row>,
    pub note: String,
    pub pianos: Vec<Row>,
    pub visits: Vec<Row>,
    pub invoices: Vec<Row>,
    pub estimates: Vec<Row>,
    pub has_estimates: bool,
    pub repeats: Vec<Row>,
    pub has_repeats: bool,
    pub form_title: String,
    pub is_new: bool,
    pub can_add: bool,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub address_rows: Vec<Row>,
    pub form_note: String,
    pub can_delete: bool,
    pub ask_delete: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PastState {
    pub asks: bool,
    pub text: String,
    pub problem: String,
    pub has_problem: bool,
    pub has: bool,
    pub summary: String,
    pub more: String,
    pub has_more: bool,
    pub rows: Vec<Row>,
    pub trouble: Vec<Row>,
    pub has_trouble: bool,
    pub can_add: bool,
    pub add: String,
    pub done: String,
    pub has_done: bool,
    pub before: Vec<Row>,
    pub has_before: bool,
    pub ask_undo: bool,
    pub undo: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardState {
    pub title: String,
    pub subtitle: String,
    pub due: String,
    pub start_title: String,
    pub visit_title: String,
    pub can_look: bool,
    pub client: String,
    pub client_options: Vec<Choice>,
    pub new_client: String,
    pub has_client: bool,
    pub maker: String,
    pub serial: String,
    pub year: String,
    pub place: String,
    pub every: String,
    pub every_options: Vec<Choice>,
    pub tuned_before: String,
    pub next: String,
    pub has_photos: bool,
    pub photos: Vec<Row>,
    pub visits: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServiceState {
    pub title: String,
    pub subtitle: String,
    pub summary: String,
    pub struck: String,
    pub tune_title: String,
    pub can_tune: bool,
    pub client: String,
    pub has_client: bool,
    pub note: String,
    pub tuned: bool,
    pub photos: Vec<Row>,
    pub invoiced: bool,
    pub not_invoiced: bool,
    pub estimates: Vec<Row>,
    pub has_estimates: bool,
    pub can_pay: bool,
    pub invoice: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvoiceState {
    pub title: String,
    pub subtitle: String,
    pub client: String,
    pub client_options: Vec<Choice>,
    pub nameless: bool,
    pub big: String,
    pub big_title: String,
    pub standing: String,
    pub tone: Tone,
    pub is_changed: bool,
    pub lines: Vec<Row>,
    pub sums: Vec<Row>,
    pub has_sums: bool,
    pub plan: Vec<Row>,
    pub has_plan: bool,
    pub no_plan: bool,
    pub plan_detail: String,
    pub can_repeat: bool,
    pub repeat_title: String,
    pub has_paid: bool,
    pub payments: Vec<Row>,
    pub can_edit: bool,
    pub can_share: bool,
    pub share_title: String,
    pub can_pay: bool,
    pub can_remind: bool,
    pub page_title: String,
    pub number: String,
    pub on: String,
    pub due: String,
    pub note: String,
    pub can_delete: bool,
    pub can_cancel: bool,
    pub ask_delete: bool,
    pub ask_cancel: bool,
    pub is_cancelled: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemsState {
    pub title: String,
    pub search: String,
    pub has_many: bool,
    pub list: Vec<Row>,
    pub can_take_off: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineState {
    pub title: String,
    pub is_item: bool,
    pub is_off: bool,
    pub text: String,
    pub count: f64,
    pub each: f64,
    pub amount: String,
    pub unit: String,
    pub step: f64,
    pub has_tax: bool,
    pub taxed: bool,
    pub off_kind: String,
    pub off_percent: bool,
    pub off_fixed: bool,
    pub off_rate: f64,
    pub off_amount: f64,
    pub can_keep: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PayPlanState {
    pub total: String,
    pub kind: String,
    pub kind_options: Vec<Choice>,
    pub has_parts: bool,
    pub parts: Vec<Row>,
    pub can_add: bool,
    pub is_estimate: bool,
    pub is_over: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PayPartState {
    pub title: String,
    pub comes_to: String,
    pub is_rest: bool,
    pub is_own: bool,
    pub kind: String,
    pub percent: bool,
    pub fixed: bool,
    pub rate: f64,
    pub amount: f64,
    pub unit: String,
    pub step: f64,
    pub due: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EstimatesState {
    pub none: bool,
    pub has: bool,
    pub summary: String,
    pub has_many: bool,
    pub search: String,
    pub open: Vec<Row>,
    pub over: Vec<Row>,
    pub has_over: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EstimateState {
    pub title: String,
    pub total: String,
    pub standing: String,
    pub tone: Tone,
    pub until: String,
    pub is_changed: bool,
    pub can_edit: bool,
    pub can_send: bool,
    pub can_send_again: bool,
    pub can_accept: bool,
    pub can_accept_early: bool,
    pub can_decline: bool,
    pub can_reopen: bool,
    pub can_invoice: bool,
    pub is_invoiced: bool,
    pub invoice: String,
    pub can_delete: bool,
    pub ask_delete: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RepeatsState {
    pub none: bool,
    pub has: bool,
    pub summary: String,
    pub list: Vec<Row>,
    pub ready: Vec<Row>,
    pub has_ready: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RepeatState {
    pub total: String,
    pub standing: String,
    pub tone: Tone,
    pub every: String,
    pub every_options: Vec<Choice>,
    pub next: String,
    pub until: String,
    pub is_ready: bool,
    pub can_make_early: bool,
    pub is_stopped: bool,
    pub can_stop: bool,
    pub made: Vec<Row>,
    pub has_made: bool,
    pub can_delete: bool,
    pub ask_delete: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NudgeState {
    pub title: String,
    pub subtitle: String,
    pub text: String,
    pub letter: String,
    pub ways: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PayState {
    pub subtitle: String,
    pub unit: String,
    pub step: f64,
    pub total: String,
    pub total_detail: String,
    pub is_open: bool,
    pub is_part: bool,
    pub is_quick: bool,
    pub item: String,
    pub item_options: Vec<Choice>,
    pub has_price: bool,
    pub price: f64,
    pub client: String,
    pub client_options: Vec<Choice>,
    pub has_open_invoices: bool,
    pub open_invoices: Vec<Row>,
    pub amount: f64,
    pub rest: String,
    pub has_tips: bool,
    pub tip: String,
    pub tip_options: Vec<Choice>,
    pub has_own_tip: bool,
    pub own_tip: f64,
    pub can_pick_way: bool,
    pub how: String,
    pub how_options: Vec<Choice>,
    pub has_cash: bool,
    pub given: String,
    pub given_options: Vec<Choice>,
    pub has_own_given: bool,
    pub own_given: f64,
    pub has_change: bool,
    pub change: String,
    pub has_code: bool,
    pub code_title: String,
    pub needs_venmo: bool,
    pub has_note: bool,
    pub note: String,
    pub can_done: bool,
    pub done_title: String,
    pub is_done: bool,
    pub done_word: String,
    pub done_text: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaymentState {
    pub title: String,
    pub is_in: bool,
    pub is_back: bool,
    pub amount: f64,
    pub tip: f64,
    pub fee: f64,
    pub unit: String,
    pub step: f64,
    pub how: String,
    pub how_options: Vec<Choice>,
    pub on: String,
    pub note: String,
    pub can_give_back: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefundState {
    pub amount: f64,
    pub unit: String,
    pub step: f64,
    pub how: String,
    pub how_options: Vec<Choice>,
    pub note: String,
    pub most: String,
    pub can_done: bool,
    pub done_title: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EarningsState {
    pub summary: String,
    pub none: bool,
    pub has: bool,
    pub month: String,
    pub year_title: String,
    pub year: String,
    pub owed: String,
    pub owed_detail: String,
    pub owed_tone: Tone,
    pub show: String,
    pub has_many: bool,
    pub search: String,
    pub list: Vec<Row>,
    pub empty: String,
    pub ready: Vec<Row>,
    pub has_ready: bool,
    pub can_remind: bool,
    pub remind: bool,
    pub refused: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportState {
    pub period: String,
    pub period_options: Vec<Choice>,
    pub taken: String,
    pub before: String,
    pub sums: Vec<Row>,
    pub ways: Vec<Row>,
    pub items: Vec<Row>,
    pub invoiced: String,
    pub has_items: bool,
    pub can_export: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShopState {
    pub name: String,
    pub address: String,
    pub address_rows: Vec<Row>,
    pub phone: String,
    pub email: String,
    pub tax_number: String,
    pub tax: String,
    pub tax_rate: f64,
    pub has_tax: bool,
    pub terms: String,
    pub terms_options: Vec<Choice>,
    pub how_to_pay: String,
    pub paying: String,
    pub can_venmo: bool,
    pub venmo: String,
    pub venmo_wrong: bool,
    pub has_venmo: bool,
    pub venmo_business: bool,
    pub tips: String,
    pub tips_options: Vec<Choice>,
    pub currency: String,
    pub currency_options: Vec<Choice>,
    pub prices: Vec<Row>,
    pub prices_detail: String,
    pub price_name: String,
    pub price_amount: f64,
    pub price_unit: String,
    pub price_step: f64,
    pub price_taxed: bool,
    pub price_usual: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InspectionState {
    pub summary: String,
    pub finish: String,
    pub can_finish: bool,
    pub has_measured: bool,
    pub not_measured: bool,
    pub measured: Vec<Row>,
    pub parts: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartState {
    pub title: String,
    pub subtitle: String,
    pub how: String,
    pub how_options: Vec<Choice>,
    pub against: String,
    pub has_against: bool,
    pub note: String,
    pub photos: Vec<Row>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhotoState {
    pub camera: bool,
    pub trouble: String,
    pub has_trouble: bool,
    pub title: String,
    pub subtitle: String,
    pub one: Vec<Row>,
    pub note: String,
    pub part: String,
    pub part_options: Vec<Choice>,
    pub ask_delete: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DueState {
    pub summary: String,
    pub none: bool,
    pub has: bool,
    pub list: Vec<Row>,
    pub soon: Vec<Row>,
    pub can_remind: bool,
    pub remind: bool,
    pub refused: bool,
    pub usual: String,
    pub usual_options: Vec<Choice>,
    pub title: String,
    pub subtitle: String,
    pub text: String,
    pub letter: String,
    pub ways: Vec<Row>,
    pub later_options: Vec<Choice>,
    pub later: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActivityState {
    pub title: String,
    pub list: Vec<Row>,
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
    pub files: String,
    pub mobile_data: bool,
    pub asks_mobile_data: bool,
    pub files_only: bool,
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AreasState {
    pub list: Vec<Row>,
}

/// Everything the apps can show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub app: AppState,
    pub today: TodayState,
    pub pianos: PianosState,
    pub piano: PianoState,
    pub clients: ClientsState,
    pub past: PastState,
    pub card: CardState,
    pub service: ServiceState,
    pub invoice: InvoiceState,
    pub items: ItemsState,
    pub line: LineState,
    pub pay_plan: PayPlanState,
    pub pay_part: PayPartState,
    pub estimates: EstimatesState,
    pub estimate: EstimateState,
    pub repeats: RepeatsState,
    pub repeat: RepeatState,
    pub nudge: NudgeState,
    pub pay: PayState,
    pub payment: PaymentState,
    pub refund: RefundState,
    pub earnings: EarningsState,
    pub report: ReportState,
    pub shop: ShopState,
    pub inspection: InspectionState,
    pub part: PartState,
    pub photo: PhotoState,
    pub due: DueState,
    pub activity: ActivityState,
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
    pub areas: AreasState,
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
        if shown.is_none_or(|s| s.today.date != self.today.date) { write_value(out, "today.date", &self.today.date); }
        if shown.is_none_or(|s| s.today.is_working != self.today.is_working) { write_value(out, "today.isWorking", &self.today.is_working); }
        if shown.is_none_or(|s| s.today.visit != self.today.visit) { write_value(out, "today.visit", &self.today.visit); }
        if shown.is_none_or(|s| s.today.struck != self.today.struck) { write_value(out, "today.struck", &self.today.struck); }
        if shown.is_none_or(|s| s.today.pianos != self.today.pianos) { write_value(out, "today.pianos", &self.today.pianos); }
        if shown.is_none_or(|s| s.today.due != self.today.due) { write_value(out, "today.due", &self.today.due); }
        if shown.is_none_or(|s| s.today.unpaid != self.today.unpaid) { write_value(out, "today.unpaid", &self.today.unpaid); }
        if shown.is_none_or(|s| s.today.has_unpaid != self.today.has_unpaid) { write_value(out, "today.hasUnpaid", &self.today.has_unpaid); }
        if shown.is_none_or(|s| s.today.ready != self.today.ready) { write_value(out, "today.ready", &self.today.ready); }
        if shown.is_none_or(|s| s.today.has_ready != self.today.has_ready) { write_value(out, "today.hasReady", &self.today.has_ready); }
        if shown.is_none_or(|s| s.today.lately != self.today.lately) { write_value(out, "today.lately", &self.today.lately); }
        if shown.is_none_or(|s| s.today.has_lately != self.today.has_lately) { write_value(out, "today.hasLately", &self.today.has_lately); }
        if shown.is_none_or(|s| s.pianos.list != self.pianos.list) { write_value(out, "pianos.list", &self.pianos.list); }
        if shown.is_none_or(|s| s.pianos.search != self.pianos.search) { write_value(out, "pianos.search", &self.pianos.search); }
        if shown.is_none_or(|s| s.pianos.has_many != self.pianos.has_many) { write_value(out, "pianos.hasMany", &self.pianos.has_many); }
        if shown.is_none_or(|s| s.piano.name != self.piano.name) { write_value(out, "piano.name", &self.piano.name); }
        if shown.is_none_or(|s| s.piano.visit != self.piano.visit) { write_value(out, "piano.visit", &self.piano.visit); }
        if shown.is_none_or(|s| s.piano.list != self.piano.list) { write_value(out, "piano.list", &self.piano.list); }
        if shown.is_none_or(|s| s.piano.search != self.piano.search) { write_value(out, "piano.search", &self.piano.search); }
        if shown.is_none_or(|s| s.piano.has_many != self.piano.has_many) { write_value(out, "piano.hasMany", &self.piano.has_many); }
        if shown.is_none_or(|s| s.piano.can_go_on != self.piano.can_go_on) { write_value(out, "piano.canGoOn", &self.piano.can_go_on); }
        if shown.is_none_or(|s| s.piano.new_name != self.piano.new_name) { write_value(out, "piano.newName", &self.piano.new_name); }
        if shown.is_none_or(|s| s.piano.new_plain_low != self.piano.new_plain_low) { write_value(out, "piano.newPlainLow", &self.piano.new_plain_low); }
        if shown.is_none_or(|s| s.piano.new_plain_low_options != self.piano.new_plain_low_options) { write_value(out, "piano.newPlainLowOptions", &self.piano.new_plain_low_options); }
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
        if shown.is_none_or(|s| s.clients.none != self.clients.none) { write_value(out, "clients.none", &self.clients.none); }
        if shown.is_none_or(|s| s.clients.has != self.clients.has) { write_value(out, "clients.has", &self.clients.has); }
        if shown.is_none_or(|s| s.clients.search != self.clients.search) { write_value(out, "clients.search", &self.clients.search); }
        if shown.is_none_or(|s| s.clients.list != self.clients.list) { write_value(out, "clients.list", &self.clients.list); }
        if shown.is_none_or(|s| s.clients.title != self.clients.title) { write_value(out, "clients.title", &self.clients.title); }
        if shown.is_none_or(|s| s.clients.ways != self.clients.ways) { write_value(out, "clients.ways", &self.clients.ways); }
        if shown.is_none_or(|s| s.clients.note != self.clients.note) { write_value(out, "clients.note", &self.clients.note); }
        if shown.is_none_or(|s| s.clients.pianos != self.clients.pianos) { write_value(out, "clients.pianos", &self.clients.pianos); }
        if shown.is_none_or(|s| s.clients.visits != self.clients.visits) { write_value(out, "clients.visits", &self.clients.visits); }
        if shown.is_none_or(|s| s.clients.invoices != self.clients.invoices) { write_value(out, "clients.invoices", &self.clients.invoices); }
        if shown.is_none_or(|s| s.clients.estimates != self.clients.estimates) { write_value(out, "clients.estimates", &self.clients.estimates); }
        if shown.is_none_or(|s| s.clients.has_estimates != self.clients.has_estimates) { write_value(out, "clients.hasEstimates", &self.clients.has_estimates); }
        if shown.is_none_or(|s| s.clients.repeats != self.clients.repeats) { write_value(out, "clients.repeats", &self.clients.repeats); }
        if shown.is_none_or(|s| s.clients.has_repeats != self.clients.has_repeats) { write_value(out, "clients.hasRepeats", &self.clients.has_repeats); }
        if shown.is_none_or(|s| s.clients.form_title != self.clients.form_title) { write_value(out, "clients.formTitle", &self.clients.form_title); }
        if shown.is_none_or(|s| s.clients.is_new != self.clients.is_new) { write_value(out, "clients.isNew", &self.clients.is_new); }
        if shown.is_none_or(|s| s.clients.can_add != self.clients.can_add) { write_value(out, "clients.canAdd", &self.clients.can_add); }
        if shown.is_none_or(|s| s.clients.name != self.clients.name) { write_value(out, "clients.name", &self.clients.name); }
        if shown.is_none_or(|s| s.clients.phone != self.clients.phone) { write_value(out, "clients.phone", &self.clients.phone); }
        if shown.is_none_or(|s| s.clients.email != self.clients.email) { write_value(out, "clients.email", &self.clients.email); }
        if shown.is_none_or(|s| s.clients.address != self.clients.address) { write_value(out, "clients.address", &self.clients.address); }
        if shown.is_none_or(|s| s.clients.address_rows != self.clients.address_rows) { write_value(out, "clients.addressRows", &self.clients.address_rows); }
        if shown.is_none_or(|s| s.clients.form_note != self.clients.form_note) { write_value(out, "clients.formNote", &self.clients.form_note); }
        if shown.is_none_or(|s| s.clients.can_delete != self.clients.can_delete) { write_value(out, "clients.canDelete", &self.clients.can_delete); }
        if shown.is_none_or(|s| s.clients.ask_delete != self.clients.ask_delete) { write_value(out, "clients.askDelete", &self.clients.ask_delete); }
        if shown.is_none_or(|s| s.past.asks != self.past.asks) { write_value(out, "past.asks", &self.past.asks); }
        if shown.is_none_or(|s| s.past.text != self.past.text) { write_value(out, "past.text", &self.past.text); }
        if shown.is_none_or(|s| s.past.problem != self.past.problem) { write_value(out, "past.problem", &self.past.problem); }
        if shown.is_none_or(|s| s.past.has_problem != self.past.has_problem) { write_value(out, "past.hasProblem", &self.past.has_problem); }
        if shown.is_none_or(|s| s.past.has != self.past.has) { write_value(out, "past.has", &self.past.has); }
        if shown.is_none_or(|s| s.past.summary != self.past.summary) { write_value(out, "past.summary", &self.past.summary); }
        if shown.is_none_or(|s| s.past.more != self.past.more) { write_value(out, "past.more", &self.past.more); }
        if shown.is_none_or(|s| s.past.has_more != self.past.has_more) { write_value(out, "past.hasMore", &self.past.has_more); }
        if shown.is_none_or(|s| s.past.rows != self.past.rows) { write_value(out, "past.rows", &self.past.rows); }
        if shown.is_none_or(|s| s.past.trouble != self.past.trouble) { write_value(out, "past.trouble", &self.past.trouble); }
        if shown.is_none_or(|s| s.past.has_trouble != self.past.has_trouble) { write_value(out, "past.hasTrouble", &self.past.has_trouble); }
        if shown.is_none_or(|s| s.past.can_add != self.past.can_add) { write_value(out, "past.canAdd", &self.past.can_add); }
        if shown.is_none_or(|s| s.past.add != self.past.add) { write_value(out, "past.add", &self.past.add); }
        if shown.is_none_or(|s| s.past.done != self.past.done) { write_value(out, "past.done", &self.past.done); }
        if shown.is_none_or(|s| s.past.has_done != self.past.has_done) { write_value(out, "past.hasDone", &self.past.has_done); }
        if shown.is_none_or(|s| s.past.before != self.past.before) { write_value(out, "past.before", &self.past.before); }
        if shown.is_none_or(|s| s.past.has_before != self.past.has_before) { write_value(out, "past.hasBefore", &self.past.has_before); }
        if shown.is_none_or(|s| s.past.ask_undo != self.past.ask_undo) { write_value(out, "past.askUndo", &self.past.ask_undo); }
        if shown.is_none_or(|s| s.past.undo != self.past.undo) { write_value(out, "past.undo", &self.past.undo); }
        if shown.is_none_or(|s| s.card.title != self.card.title) { write_value(out, "card.title", &self.card.title); }
        if shown.is_none_or(|s| s.card.subtitle != self.card.subtitle) { write_value(out, "card.subtitle", &self.card.subtitle); }
        if shown.is_none_or(|s| s.card.due != self.card.due) { write_value(out, "card.due", &self.card.due); }
        if shown.is_none_or(|s| s.card.start_title != self.card.start_title) { write_value(out, "card.startTitle", &self.card.start_title); }
        if shown.is_none_or(|s| s.card.visit_title != self.card.visit_title) { write_value(out, "card.visitTitle", &self.card.visit_title); }
        if shown.is_none_or(|s| s.card.can_look != self.card.can_look) { write_value(out, "card.canLook", &self.card.can_look); }
        if shown.is_none_or(|s| s.card.client != self.card.client) { write_value(out, "card.client", &self.card.client); }
        if shown.is_none_or(|s| s.card.client_options != self.card.client_options) { write_value(out, "card.clientOptions", &self.card.client_options); }
        if shown.is_none_or(|s| s.card.new_client != self.card.new_client) { write_value(out, "card.newClient", &self.card.new_client); }
        if shown.is_none_or(|s| s.card.has_client != self.card.has_client) { write_value(out, "card.hasClient", &self.card.has_client); }
        if shown.is_none_or(|s| s.card.maker != self.card.maker) { write_value(out, "card.maker", &self.card.maker); }
        if shown.is_none_or(|s| s.card.serial != self.card.serial) { write_value(out, "card.serial", &self.card.serial); }
        if shown.is_none_or(|s| s.card.year != self.card.year) { write_value(out, "card.year", &self.card.year); }
        if shown.is_none_or(|s| s.card.place != self.card.place) { write_value(out, "card.place", &self.card.place); }
        if shown.is_none_or(|s| s.card.every != self.card.every) { write_value(out, "card.every", &self.card.every); }
        if shown.is_none_or(|s| s.card.every_options != self.card.every_options) { write_value(out, "card.everyOptions", &self.card.every_options); }
        if shown.is_none_or(|s| s.card.tuned_before != self.card.tuned_before) { write_value(out, "card.tunedBefore", &self.card.tuned_before); }
        if shown.is_none_or(|s| s.card.next != self.card.next) { write_value(out, "card.next", &self.card.next); }
        if shown.is_none_or(|s| s.card.has_photos != self.card.has_photos) { write_value(out, "card.hasPhotos", &self.card.has_photos); }
        if shown.is_none_or(|s| s.card.photos != self.card.photos) { write_value(out, "card.photos", &self.card.photos); }
        if shown.is_none_or(|s| s.card.visits != self.card.visits) { write_value(out, "card.visits", &self.card.visits); }
        if shown.is_none_or(|s| s.service.title != self.service.title) { write_value(out, "service.title", &self.service.title); }
        if shown.is_none_or(|s| s.service.subtitle != self.service.subtitle) { write_value(out, "service.subtitle", &self.service.subtitle); }
        if shown.is_none_or(|s| s.service.summary != self.service.summary) { write_value(out, "service.summary", &self.service.summary); }
        if shown.is_none_or(|s| s.service.struck != self.service.struck) { write_value(out, "service.struck", &self.service.struck); }
        if shown.is_none_or(|s| s.service.tune_title != self.service.tune_title) { write_value(out, "service.tuneTitle", &self.service.tune_title); }
        if shown.is_none_or(|s| s.service.can_tune != self.service.can_tune) { write_value(out, "service.canTune", &self.service.can_tune); }
        if shown.is_none_or(|s| s.service.client != self.service.client) { write_value(out, "service.client", &self.service.client); }
        if shown.is_none_or(|s| s.service.has_client != self.service.has_client) { write_value(out, "service.hasClient", &self.service.has_client); }
        if shown.is_none_or(|s| s.service.note != self.service.note) { write_value(out, "service.note", &self.service.note); }
        if shown.is_none_or(|s| s.service.tuned != self.service.tuned) { write_value(out, "service.tuned", &self.service.tuned); }
        if shown.is_none_or(|s| s.service.photos != self.service.photos) { write_value(out, "service.photos", &self.service.photos); }
        if shown.is_none_or(|s| s.service.invoiced != self.service.invoiced) { write_value(out, "service.invoiced", &self.service.invoiced); }
        if shown.is_none_or(|s| s.service.not_invoiced != self.service.not_invoiced) { write_value(out, "service.notInvoiced", &self.service.not_invoiced); }
        if shown.is_none_or(|s| s.service.estimates != self.service.estimates) { write_value(out, "service.estimates", &self.service.estimates); }
        if shown.is_none_or(|s| s.service.has_estimates != self.service.has_estimates) { write_value(out, "service.hasEstimates", &self.service.has_estimates); }
        if shown.is_none_or(|s| s.service.can_pay != self.service.can_pay) { write_value(out, "service.canPay", &self.service.can_pay); }
        if shown.is_none_or(|s| s.service.invoice != self.service.invoice) { write_value(out, "service.invoice", &self.service.invoice); }
        if shown.is_none_or(|s| s.invoice.title != self.invoice.title) { write_value(out, "invoice.title", &self.invoice.title); }
        if shown.is_none_or(|s| s.invoice.subtitle != self.invoice.subtitle) { write_value(out, "invoice.subtitle", &self.invoice.subtitle); }
        if shown.is_none_or(|s| s.invoice.client != self.invoice.client) { write_value(out, "invoice.client", &self.invoice.client); }
        if shown.is_none_or(|s| s.invoice.client_options != self.invoice.client_options) { write_value(out, "invoice.clientOptions", &self.invoice.client_options); }
        if shown.is_none_or(|s| s.invoice.nameless != self.invoice.nameless) { write_value(out, "invoice.nameless", &self.invoice.nameless); }
        if shown.is_none_or(|s| s.invoice.big != self.invoice.big) { write_value(out, "invoice.big", &self.invoice.big); }
        if shown.is_none_or(|s| s.invoice.big_title != self.invoice.big_title) { write_value(out, "invoice.bigTitle", &self.invoice.big_title); }
        if shown.is_none_or(|s| s.invoice.standing != self.invoice.standing) { write_value(out, "invoice.standing", &self.invoice.standing); }
        if shown.is_none_or(|s| s.invoice.tone != self.invoice.tone) { write_value(out, "invoice.tone", &self.invoice.tone); }
        if shown.is_none_or(|s| s.invoice.is_changed != self.invoice.is_changed) { write_value(out, "invoice.isChanged", &self.invoice.is_changed); }
        if shown.is_none_or(|s| s.invoice.lines != self.invoice.lines) { write_value(out, "invoice.lines", &self.invoice.lines); }
        if shown.is_none_or(|s| s.invoice.sums != self.invoice.sums) { write_value(out, "invoice.sums", &self.invoice.sums); }
        if shown.is_none_or(|s| s.invoice.has_sums != self.invoice.has_sums) { write_value(out, "invoice.hasSums", &self.invoice.has_sums); }
        if shown.is_none_or(|s| s.invoice.plan != self.invoice.plan) { write_value(out, "invoice.plan", &self.invoice.plan); }
        if shown.is_none_or(|s| s.invoice.has_plan != self.invoice.has_plan) { write_value(out, "invoice.hasPlan", &self.invoice.has_plan); }
        if shown.is_none_or(|s| s.invoice.no_plan != self.invoice.no_plan) { write_value(out, "invoice.noPlan", &self.invoice.no_plan); }
        if shown.is_none_or(|s| s.invoice.plan_detail != self.invoice.plan_detail) { write_value(out, "invoice.planDetail", &self.invoice.plan_detail); }
        if shown.is_none_or(|s| s.invoice.can_repeat != self.invoice.can_repeat) { write_value(out, "invoice.canRepeat", &self.invoice.can_repeat); }
        if shown.is_none_or(|s| s.invoice.repeat_title != self.invoice.repeat_title) { write_value(out, "invoice.repeatTitle", &self.invoice.repeat_title); }
        if shown.is_none_or(|s| s.invoice.has_paid != self.invoice.has_paid) { write_value(out, "invoice.hasPaid", &self.invoice.has_paid); }
        if shown.is_none_or(|s| s.invoice.payments != self.invoice.payments) { write_value(out, "invoice.payments", &self.invoice.payments); }
        if shown.is_none_or(|s| s.invoice.can_edit != self.invoice.can_edit) { write_value(out, "invoice.canEdit", &self.invoice.can_edit); }
        if shown.is_none_or(|s| s.invoice.can_share != self.invoice.can_share) { write_value(out, "invoice.canShare", &self.invoice.can_share); }
        if shown.is_none_or(|s| s.invoice.share_title != self.invoice.share_title) { write_value(out, "invoice.shareTitle", &self.invoice.share_title); }
        if shown.is_none_or(|s| s.invoice.can_pay != self.invoice.can_pay) { write_value(out, "invoice.canPay", &self.invoice.can_pay); }
        if shown.is_none_or(|s| s.invoice.can_remind != self.invoice.can_remind) { write_value(out, "invoice.canRemind", &self.invoice.can_remind); }
        if shown.is_none_or(|s| s.invoice.page_title != self.invoice.page_title) { write_value(out, "invoice.pageTitle", &self.invoice.page_title); }
        if shown.is_none_or(|s| s.invoice.number != self.invoice.number) { write_value(out, "invoice.number", &self.invoice.number); }
        if shown.is_none_or(|s| s.invoice.on != self.invoice.on) { write_value(out, "invoice.on", &self.invoice.on); }
        if shown.is_none_or(|s| s.invoice.due != self.invoice.due) { write_value(out, "invoice.due", &self.invoice.due); }
        if shown.is_none_or(|s| s.invoice.note != self.invoice.note) { write_value(out, "invoice.note", &self.invoice.note); }
        if shown.is_none_or(|s| s.invoice.can_delete != self.invoice.can_delete) { write_value(out, "invoice.canDelete", &self.invoice.can_delete); }
        if shown.is_none_or(|s| s.invoice.can_cancel != self.invoice.can_cancel) { write_value(out, "invoice.canCancel", &self.invoice.can_cancel); }
        if shown.is_none_or(|s| s.invoice.ask_delete != self.invoice.ask_delete) { write_value(out, "invoice.askDelete", &self.invoice.ask_delete); }
        if shown.is_none_or(|s| s.invoice.ask_cancel != self.invoice.ask_cancel) { write_value(out, "invoice.askCancel", &self.invoice.ask_cancel); }
        if shown.is_none_or(|s| s.invoice.is_cancelled != self.invoice.is_cancelled) { write_value(out, "invoice.isCancelled", &self.invoice.is_cancelled); }
        if shown.is_none_or(|s| s.items.title != self.items.title) { write_value(out, "items.title", &self.items.title); }
        if shown.is_none_or(|s| s.items.search != self.items.search) { write_value(out, "items.search", &self.items.search); }
        if shown.is_none_or(|s| s.items.has_many != self.items.has_many) { write_value(out, "items.hasMany", &self.items.has_many); }
        if shown.is_none_or(|s| s.items.list != self.items.list) { write_value(out, "items.list", &self.items.list); }
        if shown.is_none_or(|s| s.items.can_take_off != self.items.can_take_off) { write_value(out, "items.canTakeOff", &self.items.can_take_off); }
        if shown.is_none_or(|s| s.line.title != self.line.title) { write_value(out, "line.title", &self.line.title); }
        if shown.is_none_or(|s| s.line.is_item != self.line.is_item) { write_value(out, "line.isItem", &self.line.is_item); }
        if shown.is_none_or(|s| s.line.is_off != self.line.is_off) { write_value(out, "line.isOff", &self.line.is_off); }
        if shown.is_none_or(|s| s.line.text != self.line.text) { write_value(out, "line.text", &self.line.text); }
        if shown.is_none_or(|s| s.line.count != self.line.count) { write_value(out, "line.count", &self.line.count); }
        if shown.is_none_or(|s| s.line.each != self.line.each) { write_value(out, "line.each", &self.line.each); }
        if shown.is_none_or(|s| s.line.amount != self.line.amount) { write_value(out, "line.amount", &self.line.amount); }
        if shown.is_none_or(|s| s.line.unit != self.line.unit) { write_value(out, "line.unit", &self.line.unit); }
        if shown.is_none_or(|s| s.line.step != self.line.step) { write_value(out, "line.step", &self.line.step); }
        if shown.is_none_or(|s| s.line.has_tax != self.line.has_tax) { write_value(out, "line.hasTax", &self.line.has_tax); }
        if shown.is_none_or(|s| s.line.taxed != self.line.taxed) { write_value(out, "line.taxed", &self.line.taxed); }
        if shown.is_none_or(|s| s.line.off_kind != self.line.off_kind) { write_value(out, "line.offKind", &self.line.off_kind); }
        if shown.is_none_or(|s| s.line.off_percent != self.line.off_percent) { write_value(out, "line.offPercent", &self.line.off_percent); }
        if shown.is_none_or(|s| s.line.off_fixed != self.line.off_fixed) { write_value(out, "line.offFixed", &self.line.off_fixed); }
        if shown.is_none_or(|s| s.line.off_rate != self.line.off_rate) { write_value(out, "line.offRate", &self.line.off_rate); }
        if shown.is_none_or(|s| s.line.off_amount != self.line.off_amount) { write_value(out, "line.offAmount", &self.line.off_amount); }
        if shown.is_none_or(|s| s.line.can_keep != self.line.can_keep) { write_value(out, "line.canKeep", &self.line.can_keep); }
        if shown.is_none_or(|s| s.pay_plan.total != self.pay_plan.total) { write_value(out, "payPlan.total", &self.pay_plan.total); }
        if shown.is_none_or(|s| s.pay_plan.kind != self.pay_plan.kind) { write_value(out, "payPlan.kind", &self.pay_plan.kind); }
        if shown.is_none_or(|s| s.pay_plan.kind_options != self.pay_plan.kind_options) { write_value(out, "payPlan.kindOptions", &self.pay_plan.kind_options); }
        if shown.is_none_or(|s| s.pay_plan.has_parts != self.pay_plan.has_parts) { write_value(out, "payPlan.hasParts", &self.pay_plan.has_parts); }
        if shown.is_none_or(|s| s.pay_plan.parts != self.pay_plan.parts) { write_value(out, "payPlan.parts", &self.pay_plan.parts); }
        if shown.is_none_or(|s| s.pay_plan.can_add != self.pay_plan.can_add) { write_value(out, "payPlan.canAdd", &self.pay_plan.can_add); }
        if shown.is_none_or(|s| s.pay_plan.is_estimate != self.pay_plan.is_estimate) { write_value(out, "payPlan.isEstimate", &self.pay_plan.is_estimate); }
        if shown.is_none_or(|s| s.pay_plan.is_over != self.pay_plan.is_over) { write_value(out, "payPlan.isOver", &self.pay_plan.is_over); }
        if shown.is_none_or(|s| s.pay_part.title != self.pay_part.title) { write_value(out, "payPart.title", &self.pay_part.title); }
        if shown.is_none_or(|s| s.pay_part.comes_to != self.pay_part.comes_to) { write_value(out, "payPart.comesTo", &self.pay_part.comes_to); }
        if shown.is_none_or(|s| s.pay_part.is_rest != self.pay_part.is_rest) { write_value(out, "payPart.isRest", &self.pay_part.is_rest); }
        if shown.is_none_or(|s| s.pay_part.is_own != self.pay_part.is_own) { write_value(out, "payPart.isOwn", &self.pay_part.is_own); }
        if shown.is_none_or(|s| s.pay_part.kind != self.pay_part.kind) { write_value(out, "payPart.kind", &self.pay_part.kind); }
        if shown.is_none_or(|s| s.pay_part.percent != self.pay_part.percent) { write_value(out, "payPart.percent", &self.pay_part.percent); }
        if shown.is_none_or(|s| s.pay_part.fixed != self.pay_part.fixed) { write_value(out, "payPart.fixed", &self.pay_part.fixed); }
        if shown.is_none_or(|s| s.pay_part.rate != self.pay_part.rate) { write_value(out, "payPart.rate", &self.pay_part.rate); }
        if shown.is_none_or(|s| s.pay_part.amount != self.pay_part.amount) { write_value(out, "payPart.amount", &self.pay_part.amount); }
        if shown.is_none_or(|s| s.pay_part.unit != self.pay_part.unit) { write_value(out, "payPart.unit", &self.pay_part.unit); }
        if shown.is_none_or(|s| s.pay_part.step != self.pay_part.step) { write_value(out, "payPart.step", &self.pay_part.step); }
        if shown.is_none_or(|s| s.pay_part.due != self.pay_part.due) { write_value(out, "payPart.due", &self.pay_part.due); }
        if shown.is_none_or(|s| s.estimates.none != self.estimates.none) { write_value(out, "estimates.none", &self.estimates.none); }
        if shown.is_none_or(|s| s.estimates.has != self.estimates.has) { write_value(out, "estimates.has", &self.estimates.has); }
        if shown.is_none_or(|s| s.estimates.summary != self.estimates.summary) { write_value(out, "estimates.summary", &self.estimates.summary); }
        if shown.is_none_or(|s| s.estimates.has_many != self.estimates.has_many) { write_value(out, "estimates.hasMany", &self.estimates.has_many); }
        if shown.is_none_or(|s| s.estimates.search != self.estimates.search) { write_value(out, "estimates.search", &self.estimates.search); }
        if shown.is_none_or(|s| s.estimates.open != self.estimates.open) { write_value(out, "estimates.open", &self.estimates.open); }
        if shown.is_none_or(|s| s.estimates.over != self.estimates.over) { write_value(out, "estimates.over", &self.estimates.over); }
        if shown.is_none_or(|s| s.estimates.has_over != self.estimates.has_over) { write_value(out, "estimates.hasOver", &self.estimates.has_over); }
        if shown.is_none_or(|s| s.estimate.title != self.estimate.title) { write_value(out, "estimate.title", &self.estimate.title); }
        if shown.is_none_or(|s| s.estimate.total != self.estimate.total) { write_value(out, "estimate.total", &self.estimate.total); }
        if shown.is_none_or(|s| s.estimate.standing != self.estimate.standing) { write_value(out, "estimate.standing", &self.estimate.standing); }
        if shown.is_none_or(|s| s.estimate.tone != self.estimate.tone) { write_value(out, "estimate.tone", &self.estimate.tone); }
        if shown.is_none_or(|s| s.estimate.until != self.estimate.until) { write_value(out, "estimate.until", &self.estimate.until); }
        if shown.is_none_or(|s| s.estimate.is_changed != self.estimate.is_changed) { write_value(out, "estimate.isChanged", &self.estimate.is_changed); }
        if shown.is_none_or(|s| s.estimate.can_edit != self.estimate.can_edit) { write_value(out, "estimate.canEdit", &self.estimate.can_edit); }
        if shown.is_none_or(|s| s.estimate.can_send != self.estimate.can_send) { write_value(out, "estimate.canSend", &self.estimate.can_send); }
        if shown.is_none_or(|s| s.estimate.can_send_again != self.estimate.can_send_again) { write_value(out, "estimate.canSendAgain", &self.estimate.can_send_again); }
        if shown.is_none_or(|s| s.estimate.can_accept != self.estimate.can_accept) { write_value(out, "estimate.canAccept", &self.estimate.can_accept); }
        if shown.is_none_or(|s| s.estimate.can_accept_early != self.estimate.can_accept_early) { write_value(out, "estimate.canAcceptEarly", &self.estimate.can_accept_early); }
        if shown.is_none_or(|s| s.estimate.can_decline != self.estimate.can_decline) { write_value(out, "estimate.canDecline", &self.estimate.can_decline); }
        if shown.is_none_or(|s| s.estimate.can_reopen != self.estimate.can_reopen) { write_value(out, "estimate.canReopen", &self.estimate.can_reopen); }
        if shown.is_none_or(|s| s.estimate.can_invoice != self.estimate.can_invoice) { write_value(out, "estimate.canInvoice", &self.estimate.can_invoice); }
        if shown.is_none_or(|s| s.estimate.is_invoiced != self.estimate.is_invoiced) { write_value(out, "estimate.isInvoiced", &self.estimate.is_invoiced); }
        if shown.is_none_or(|s| s.estimate.invoice != self.estimate.invoice) { write_value(out, "estimate.invoice", &self.estimate.invoice); }
        if shown.is_none_or(|s| s.estimate.can_delete != self.estimate.can_delete) { write_value(out, "estimate.canDelete", &self.estimate.can_delete); }
        if shown.is_none_or(|s| s.estimate.ask_delete != self.estimate.ask_delete) { write_value(out, "estimate.askDelete", &self.estimate.ask_delete); }
        if shown.is_none_or(|s| s.repeats.none != self.repeats.none) { write_value(out, "repeats.none", &self.repeats.none); }
        if shown.is_none_or(|s| s.repeats.has != self.repeats.has) { write_value(out, "repeats.has", &self.repeats.has); }
        if shown.is_none_or(|s| s.repeats.summary != self.repeats.summary) { write_value(out, "repeats.summary", &self.repeats.summary); }
        if shown.is_none_or(|s| s.repeats.list != self.repeats.list) { write_value(out, "repeats.list", &self.repeats.list); }
        if shown.is_none_or(|s| s.repeats.ready != self.repeats.ready) { write_value(out, "repeats.ready", &self.repeats.ready); }
        if shown.is_none_or(|s| s.repeats.has_ready != self.repeats.has_ready) { write_value(out, "repeats.hasReady", &self.repeats.has_ready); }
        if shown.is_none_or(|s| s.repeat.total != self.repeat.total) { write_value(out, "repeat.total", &self.repeat.total); }
        if shown.is_none_or(|s| s.repeat.standing != self.repeat.standing) { write_value(out, "repeat.standing", &self.repeat.standing); }
        if shown.is_none_or(|s| s.repeat.tone != self.repeat.tone) { write_value(out, "repeat.tone", &self.repeat.tone); }
        if shown.is_none_or(|s| s.repeat.every != self.repeat.every) { write_value(out, "repeat.every", &self.repeat.every); }
        if shown.is_none_or(|s| s.repeat.every_options != self.repeat.every_options) { write_value(out, "repeat.everyOptions", &self.repeat.every_options); }
        if shown.is_none_or(|s| s.repeat.next != self.repeat.next) { write_value(out, "repeat.next", &self.repeat.next); }
        if shown.is_none_or(|s| s.repeat.until != self.repeat.until) { write_value(out, "repeat.until", &self.repeat.until); }
        if shown.is_none_or(|s| s.repeat.is_ready != self.repeat.is_ready) { write_value(out, "repeat.isReady", &self.repeat.is_ready); }
        if shown.is_none_or(|s| s.repeat.can_make_early != self.repeat.can_make_early) { write_value(out, "repeat.canMakeEarly", &self.repeat.can_make_early); }
        if shown.is_none_or(|s| s.repeat.is_stopped != self.repeat.is_stopped) { write_value(out, "repeat.isStopped", &self.repeat.is_stopped); }
        if shown.is_none_or(|s| s.repeat.can_stop != self.repeat.can_stop) { write_value(out, "repeat.canStop", &self.repeat.can_stop); }
        if shown.is_none_or(|s| s.repeat.made != self.repeat.made) { write_value(out, "repeat.made", &self.repeat.made); }
        if shown.is_none_or(|s| s.repeat.has_made != self.repeat.has_made) { write_value(out, "repeat.hasMade", &self.repeat.has_made); }
        if shown.is_none_or(|s| s.repeat.can_delete != self.repeat.can_delete) { write_value(out, "repeat.canDelete", &self.repeat.can_delete); }
        if shown.is_none_or(|s| s.repeat.ask_delete != self.repeat.ask_delete) { write_value(out, "repeat.askDelete", &self.repeat.ask_delete); }
        if shown.is_none_or(|s| s.nudge.title != self.nudge.title) { write_value(out, "nudge.title", &self.nudge.title); }
        if shown.is_none_or(|s| s.nudge.subtitle != self.nudge.subtitle) { write_value(out, "nudge.subtitle", &self.nudge.subtitle); }
        if shown.is_none_or(|s| s.nudge.text != self.nudge.text) { write_value(out, "nudge.text", &self.nudge.text); }
        if shown.is_none_or(|s| s.nudge.letter != self.nudge.letter) { write_value(out, "nudge.letter", &self.nudge.letter); }
        if shown.is_none_or(|s| s.nudge.ways != self.nudge.ways) { write_value(out, "nudge.ways", &self.nudge.ways); }
        if shown.is_none_or(|s| s.pay.subtitle != self.pay.subtitle) { write_value(out, "pay.subtitle", &self.pay.subtitle); }
        if shown.is_none_or(|s| s.pay.unit != self.pay.unit) { write_value(out, "pay.unit", &self.pay.unit); }
        if shown.is_none_or(|s| s.pay.step != self.pay.step) { write_value(out, "pay.step", &self.pay.step); }
        if shown.is_none_or(|s| s.pay.total != self.pay.total) { write_value(out, "pay.total", &self.pay.total); }
        if shown.is_none_or(|s| s.pay.total_detail != self.pay.total_detail) { write_value(out, "pay.totalDetail", &self.pay.total_detail); }
        if shown.is_none_or(|s| s.pay.is_open != self.pay.is_open) { write_value(out, "pay.isOpen", &self.pay.is_open); }
        if shown.is_none_or(|s| s.pay.is_part != self.pay.is_part) { write_value(out, "pay.isPart", &self.pay.is_part); }
        if shown.is_none_or(|s| s.pay.is_quick != self.pay.is_quick) { write_value(out, "pay.isQuick", &self.pay.is_quick); }
        if shown.is_none_or(|s| s.pay.item != self.pay.item) { write_value(out, "pay.item", &self.pay.item); }
        if shown.is_none_or(|s| s.pay.item_options != self.pay.item_options) { write_value(out, "pay.itemOptions", &self.pay.item_options); }
        if shown.is_none_or(|s| s.pay.has_price != self.pay.has_price) { write_value(out, "pay.hasPrice", &self.pay.has_price); }
        if shown.is_none_or(|s| s.pay.price != self.pay.price) { write_value(out, "pay.price", &self.pay.price); }
        if shown.is_none_or(|s| s.pay.client != self.pay.client) { write_value(out, "pay.client", &self.pay.client); }
        if shown.is_none_or(|s| s.pay.client_options != self.pay.client_options) { write_value(out, "pay.clientOptions", &self.pay.client_options); }
        if shown.is_none_or(|s| s.pay.has_open_invoices != self.pay.has_open_invoices) { write_value(out, "pay.hasOpenInvoices", &self.pay.has_open_invoices); }
        if shown.is_none_or(|s| s.pay.open_invoices != self.pay.open_invoices) { write_value(out, "pay.openInvoices", &self.pay.open_invoices); }
        if shown.is_none_or(|s| s.pay.amount != self.pay.amount) { write_value(out, "pay.amount", &self.pay.amount); }
        if shown.is_none_or(|s| s.pay.rest != self.pay.rest) { write_value(out, "pay.rest", &self.pay.rest); }
        if shown.is_none_or(|s| s.pay.has_tips != self.pay.has_tips) { write_value(out, "pay.hasTips", &self.pay.has_tips); }
        if shown.is_none_or(|s| s.pay.tip != self.pay.tip) { write_value(out, "pay.tip", &self.pay.tip); }
        if shown.is_none_or(|s| s.pay.tip_options != self.pay.tip_options) { write_value(out, "pay.tipOptions", &self.pay.tip_options); }
        if shown.is_none_or(|s| s.pay.has_own_tip != self.pay.has_own_tip) { write_value(out, "pay.hasOwnTip", &self.pay.has_own_tip); }
        if shown.is_none_or(|s| s.pay.own_tip != self.pay.own_tip) { write_value(out, "pay.ownTip", &self.pay.own_tip); }
        if shown.is_none_or(|s| s.pay.can_pick_way != self.pay.can_pick_way) { write_value(out, "pay.canPickWay", &self.pay.can_pick_way); }
        if shown.is_none_or(|s| s.pay.how != self.pay.how) { write_value(out, "pay.how", &self.pay.how); }
        if shown.is_none_or(|s| s.pay.how_options != self.pay.how_options) { write_value(out, "pay.howOptions", &self.pay.how_options); }
        if shown.is_none_or(|s| s.pay.has_cash != self.pay.has_cash) { write_value(out, "pay.hasCash", &self.pay.has_cash); }
        if shown.is_none_or(|s| s.pay.given != self.pay.given) { write_value(out, "pay.given", &self.pay.given); }
        if shown.is_none_or(|s| s.pay.given_options != self.pay.given_options) { write_value(out, "pay.givenOptions", &self.pay.given_options); }
        if shown.is_none_or(|s| s.pay.has_own_given != self.pay.has_own_given) { write_value(out, "pay.hasOwnGiven", &self.pay.has_own_given); }
        if shown.is_none_or(|s| s.pay.own_given != self.pay.own_given) { write_value(out, "pay.ownGiven", &self.pay.own_given); }
        if shown.is_none_or(|s| s.pay.has_change != self.pay.has_change) { write_value(out, "pay.hasChange", &self.pay.has_change); }
        if shown.is_none_or(|s| s.pay.change != self.pay.change) { write_value(out, "pay.change", &self.pay.change); }
        if shown.is_none_or(|s| s.pay.has_code != self.pay.has_code) { write_value(out, "pay.hasCode", &self.pay.has_code); }
        if shown.is_none_or(|s| s.pay.code_title != self.pay.code_title) { write_value(out, "pay.codeTitle", &self.pay.code_title); }
        if shown.is_none_or(|s| s.pay.needs_venmo != self.pay.needs_venmo) { write_value(out, "pay.needsVenmo", &self.pay.needs_venmo); }
        if shown.is_none_or(|s| s.pay.has_note != self.pay.has_note) { write_value(out, "pay.hasNote", &self.pay.has_note); }
        if shown.is_none_or(|s| s.pay.note != self.pay.note) { write_value(out, "pay.note", &self.pay.note); }
        if shown.is_none_or(|s| s.pay.can_done != self.pay.can_done) { write_value(out, "pay.canDone", &self.pay.can_done); }
        if shown.is_none_or(|s| s.pay.done_title != self.pay.done_title) { write_value(out, "pay.doneTitle", &self.pay.done_title); }
        if shown.is_none_or(|s| s.pay.is_done != self.pay.is_done) { write_value(out, "pay.isDone", &self.pay.is_done); }
        if shown.is_none_or(|s| s.pay.done_word != self.pay.done_word) { write_value(out, "pay.doneWord", &self.pay.done_word); }
        if shown.is_none_or(|s| s.pay.done_text != self.pay.done_text) { write_value(out, "pay.doneText", &self.pay.done_text); }
        if shown.is_none_or(|s| s.payment.title != self.payment.title) { write_value(out, "payment.title", &self.payment.title); }
        if shown.is_none_or(|s| s.payment.is_in != self.payment.is_in) { write_value(out, "payment.isIn", &self.payment.is_in); }
        if shown.is_none_or(|s| s.payment.is_back != self.payment.is_back) { write_value(out, "payment.isBack", &self.payment.is_back); }
        if shown.is_none_or(|s| s.payment.amount != self.payment.amount) { write_value(out, "payment.amount", &self.payment.amount); }
        if shown.is_none_or(|s| s.payment.tip != self.payment.tip) { write_value(out, "payment.tip", &self.payment.tip); }
        if shown.is_none_or(|s| s.payment.fee != self.payment.fee) { write_value(out, "payment.fee", &self.payment.fee); }
        if shown.is_none_or(|s| s.payment.unit != self.payment.unit) { write_value(out, "payment.unit", &self.payment.unit); }
        if shown.is_none_or(|s| s.payment.step != self.payment.step) { write_value(out, "payment.step", &self.payment.step); }
        if shown.is_none_or(|s| s.payment.how != self.payment.how) { write_value(out, "payment.how", &self.payment.how); }
        if shown.is_none_or(|s| s.payment.how_options != self.payment.how_options) { write_value(out, "payment.howOptions", &self.payment.how_options); }
        if shown.is_none_or(|s| s.payment.on != self.payment.on) { write_value(out, "payment.on", &self.payment.on); }
        if shown.is_none_or(|s| s.payment.note != self.payment.note) { write_value(out, "payment.note", &self.payment.note); }
        if shown.is_none_or(|s| s.payment.can_give_back != self.payment.can_give_back) { write_value(out, "payment.canGiveBack", &self.payment.can_give_back); }
        if shown.is_none_or(|s| s.refund.amount != self.refund.amount) { write_value(out, "refund.amount", &self.refund.amount); }
        if shown.is_none_or(|s| s.refund.unit != self.refund.unit) { write_value(out, "refund.unit", &self.refund.unit); }
        if shown.is_none_or(|s| s.refund.step != self.refund.step) { write_value(out, "refund.step", &self.refund.step); }
        if shown.is_none_or(|s| s.refund.how != self.refund.how) { write_value(out, "refund.how", &self.refund.how); }
        if shown.is_none_or(|s| s.refund.how_options != self.refund.how_options) { write_value(out, "refund.howOptions", &self.refund.how_options); }
        if shown.is_none_or(|s| s.refund.note != self.refund.note) { write_value(out, "refund.note", &self.refund.note); }
        if shown.is_none_or(|s| s.refund.most != self.refund.most) { write_value(out, "refund.most", &self.refund.most); }
        if shown.is_none_or(|s| s.refund.can_done != self.refund.can_done) { write_value(out, "refund.canDone", &self.refund.can_done); }
        if shown.is_none_or(|s| s.refund.done_title != self.refund.done_title) { write_value(out, "refund.doneTitle", &self.refund.done_title); }
        if shown.is_none_or(|s| s.earnings.summary != self.earnings.summary) { write_value(out, "earnings.summary", &self.earnings.summary); }
        if shown.is_none_or(|s| s.earnings.none != self.earnings.none) { write_value(out, "earnings.none", &self.earnings.none); }
        if shown.is_none_or(|s| s.earnings.has != self.earnings.has) { write_value(out, "earnings.has", &self.earnings.has); }
        if shown.is_none_or(|s| s.earnings.month != self.earnings.month) { write_value(out, "earnings.month", &self.earnings.month); }
        if shown.is_none_or(|s| s.earnings.year_title != self.earnings.year_title) { write_value(out, "earnings.yearTitle", &self.earnings.year_title); }
        if shown.is_none_or(|s| s.earnings.year != self.earnings.year) { write_value(out, "earnings.year", &self.earnings.year); }
        if shown.is_none_or(|s| s.earnings.owed != self.earnings.owed) { write_value(out, "earnings.owed", &self.earnings.owed); }
        if shown.is_none_or(|s| s.earnings.owed_detail != self.earnings.owed_detail) { write_value(out, "earnings.owedDetail", &self.earnings.owed_detail); }
        if shown.is_none_or(|s| s.earnings.owed_tone != self.earnings.owed_tone) { write_value(out, "earnings.owedTone", &self.earnings.owed_tone); }
        if shown.is_none_or(|s| s.earnings.show != self.earnings.show) { write_value(out, "earnings.show", &self.earnings.show); }
        if shown.is_none_or(|s| s.earnings.has_many != self.earnings.has_many) { write_value(out, "earnings.hasMany", &self.earnings.has_many); }
        if shown.is_none_or(|s| s.earnings.search != self.earnings.search) { write_value(out, "earnings.search", &self.earnings.search); }
        if shown.is_none_or(|s| s.earnings.list != self.earnings.list) { write_value(out, "earnings.list", &self.earnings.list); }
        if shown.is_none_or(|s| s.earnings.empty != self.earnings.empty) { write_value(out, "earnings.empty", &self.earnings.empty); }
        if shown.is_none_or(|s| s.earnings.ready != self.earnings.ready) { write_value(out, "earnings.ready", &self.earnings.ready); }
        if shown.is_none_or(|s| s.earnings.has_ready != self.earnings.has_ready) { write_value(out, "earnings.hasReady", &self.earnings.has_ready); }
        if shown.is_none_or(|s| s.earnings.can_remind != self.earnings.can_remind) { write_value(out, "earnings.canRemind", &self.earnings.can_remind); }
        if shown.is_none_or(|s| s.earnings.remind != self.earnings.remind) { write_value(out, "earnings.remind", &self.earnings.remind); }
        if shown.is_none_or(|s| s.earnings.refused != self.earnings.refused) { write_value(out, "earnings.refused", &self.earnings.refused); }
        if shown.is_none_or(|s| s.report.period != self.report.period) { write_value(out, "report.period", &self.report.period); }
        if shown.is_none_or(|s| s.report.period_options != self.report.period_options) { write_value(out, "report.periodOptions", &self.report.period_options); }
        if shown.is_none_or(|s| s.report.taken != self.report.taken) { write_value(out, "report.taken", &self.report.taken); }
        if shown.is_none_or(|s| s.report.before != self.report.before) { write_value(out, "report.before", &self.report.before); }
        if shown.is_none_or(|s| s.report.sums != self.report.sums) { write_value(out, "report.sums", &self.report.sums); }
        if shown.is_none_or(|s| s.report.ways != self.report.ways) { write_value(out, "report.ways", &self.report.ways); }
        if shown.is_none_or(|s| s.report.items != self.report.items) { write_value(out, "report.items", &self.report.items); }
        if shown.is_none_or(|s| s.report.invoiced != self.report.invoiced) { write_value(out, "report.invoiced", &self.report.invoiced); }
        if shown.is_none_or(|s| s.report.has_items != self.report.has_items) { write_value(out, "report.hasItems", &self.report.has_items); }
        if shown.is_none_or(|s| s.report.can_export != self.report.can_export) { write_value(out, "report.canExport", &self.report.can_export); }
        if shown.is_none_or(|s| s.shop.name != self.shop.name) { write_value(out, "shop.name", &self.shop.name); }
        if shown.is_none_or(|s| s.shop.address != self.shop.address) { write_value(out, "shop.address", &self.shop.address); }
        if shown.is_none_or(|s| s.shop.address_rows != self.shop.address_rows) { write_value(out, "shop.addressRows", &self.shop.address_rows); }
        if shown.is_none_or(|s| s.shop.phone != self.shop.phone) { write_value(out, "shop.phone", &self.shop.phone); }
        if shown.is_none_or(|s| s.shop.email != self.shop.email) { write_value(out, "shop.email", &self.shop.email); }
        if shown.is_none_or(|s| s.shop.tax_number != self.shop.tax_number) { write_value(out, "shop.taxNumber", &self.shop.tax_number); }
        if shown.is_none_or(|s| s.shop.tax != self.shop.tax) { write_value(out, "shop.tax", &self.shop.tax); }
        if shown.is_none_or(|s| s.shop.tax_rate != self.shop.tax_rate) { write_value(out, "shop.taxRate", &self.shop.tax_rate); }
        if shown.is_none_or(|s| s.shop.has_tax != self.shop.has_tax) { write_value(out, "shop.hasTax", &self.shop.has_tax); }
        if shown.is_none_or(|s| s.shop.terms != self.shop.terms) { write_value(out, "shop.terms", &self.shop.terms); }
        if shown.is_none_or(|s| s.shop.terms_options != self.shop.terms_options) { write_value(out, "shop.termsOptions", &self.shop.terms_options); }
        if shown.is_none_or(|s| s.shop.how_to_pay != self.shop.how_to_pay) { write_value(out, "shop.howToPay", &self.shop.how_to_pay); }
        if shown.is_none_or(|s| s.shop.paying != self.shop.paying) { write_value(out, "shop.paying", &self.shop.paying); }
        if shown.is_none_or(|s| s.shop.can_venmo != self.shop.can_venmo) { write_value(out, "shop.canVenmo", &self.shop.can_venmo); }
        if shown.is_none_or(|s| s.shop.venmo != self.shop.venmo) { write_value(out, "shop.venmo", &self.shop.venmo); }
        if shown.is_none_or(|s| s.shop.venmo_wrong != self.shop.venmo_wrong) { write_value(out, "shop.venmoWrong", &self.shop.venmo_wrong); }
        if shown.is_none_or(|s| s.shop.has_venmo != self.shop.has_venmo) { write_value(out, "shop.hasVenmo", &self.shop.has_venmo); }
        if shown.is_none_or(|s| s.shop.venmo_business != self.shop.venmo_business) { write_value(out, "shop.venmoBusiness", &self.shop.venmo_business); }
        if shown.is_none_or(|s| s.shop.tips != self.shop.tips) { write_value(out, "shop.tips", &self.shop.tips); }
        if shown.is_none_or(|s| s.shop.tips_options != self.shop.tips_options) { write_value(out, "shop.tipsOptions", &self.shop.tips_options); }
        if shown.is_none_or(|s| s.shop.currency != self.shop.currency) { write_value(out, "shop.currency", &self.shop.currency); }
        if shown.is_none_or(|s| s.shop.currency_options != self.shop.currency_options) { write_value(out, "shop.currencyOptions", &self.shop.currency_options); }
        if shown.is_none_or(|s| s.shop.prices != self.shop.prices) { write_value(out, "shop.prices", &self.shop.prices); }
        if shown.is_none_or(|s| s.shop.prices_detail != self.shop.prices_detail) { write_value(out, "shop.pricesDetail", &self.shop.prices_detail); }
        if shown.is_none_or(|s| s.shop.price_name != self.shop.price_name) { write_value(out, "shop.priceName", &self.shop.price_name); }
        if shown.is_none_or(|s| s.shop.price_amount != self.shop.price_amount) { write_value(out, "shop.priceAmount", &self.shop.price_amount); }
        if shown.is_none_or(|s| s.shop.price_unit != self.shop.price_unit) { write_value(out, "shop.priceUnit", &self.shop.price_unit); }
        if shown.is_none_or(|s| s.shop.price_step != self.shop.price_step) { write_value(out, "shop.priceStep", &self.shop.price_step); }
        if shown.is_none_or(|s| s.shop.price_taxed != self.shop.price_taxed) { write_value(out, "shop.priceTaxed", &self.shop.price_taxed); }
        if shown.is_none_or(|s| s.shop.price_usual != self.shop.price_usual) { write_value(out, "shop.priceUsual", &self.shop.price_usual); }
        if shown.is_none_or(|s| s.inspection.summary != self.inspection.summary) { write_value(out, "inspection.summary", &self.inspection.summary); }
        if shown.is_none_or(|s| s.inspection.finish != self.inspection.finish) { write_value(out, "inspection.finish", &self.inspection.finish); }
        if shown.is_none_or(|s| s.inspection.can_finish != self.inspection.can_finish) { write_value(out, "inspection.canFinish", &self.inspection.can_finish); }
        if shown.is_none_or(|s| s.inspection.has_measured != self.inspection.has_measured) { write_value(out, "inspection.hasMeasured", &self.inspection.has_measured); }
        if shown.is_none_or(|s| s.inspection.not_measured != self.inspection.not_measured) { write_value(out, "inspection.notMeasured", &self.inspection.not_measured); }
        if shown.is_none_or(|s| s.inspection.measured != self.inspection.measured) { write_value(out, "inspection.measured", &self.inspection.measured); }
        if shown.is_none_or(|s| s.inspection.parts != self.inspection.parts) { write_value(out, "inspection.parts", &self.inspection.parts); }
        if shown.is_none_or(|s| s.part.title != self.part.title) { write_value(out, "part.title", &self.part.title); }
        if shown.is_none_or(|s| s.part.subtitle != self.part.subtitle) { write_value(out, "part.subtitle", &self.part.subtitle); }
        if shown.is_none_or(|s| s.part.how != self.part.how) { write_value(out, "part.how", &self.part.how); }
        if shown.is_none_or(|s| s.part.how_options != self.part.how_options) { write_value(out, "part.howOptions", &self.part.how_options); }
        if shown.is_none_or(|s| s.part.against != self.part.against) { write_value(out, "part.against", &self.part.against); }
        if shown.is_none_or(|s| s.part.has_against != self.part.has_against) { write_value(out, "part.hasAgainst", &self.part.has_against); }
        if shown.is_none_or(|s| s.part.note != self.part.note) { write_value(out, "part.note", &self.part.note); }
        if shown.is_none_or(|s| s.part.photos != self.part.photos) { write_value(out, "part.photos", &self.part.photos); }
        if shown.is_none_or(|s| s.photo.camera != self.photo.camera) { write_value(out, "photo.camera", &self.photo.camera); }
        if shown.is_none_or(|s| s.photo.trouble != self.photo.trouble) { write_value(out, "photo.trouble", &self.photo.trouble); }
        if shown.is_none_or(|s| s.photo.has_trouble != self.photo.has_trouble) { write_value(out, "photo.hasTrouble", &self.photo.has_trouble); }
        if shown.is_none_or(|s| s.photo.title != self.photo.title) { write_value(out, "photo.title", &self.photo.title); }
        if shown.is_none_or(|s| s.photo.subtitle != self.photo.subtitle) { write_value(out, "photo.subtitle", &self.photo.subtitle); }
        if shown.is_none_or(|s| s.photo.one != self.photo.one) { write_value(out, "photo.one", &self.photo.one); }
        if shown.is_none_or(|s| s.photo.note != self.photo.note) { write_value(out, "photo.note", &self.photo.note); }
        if shown.is_none_or(|s| s.photo.part != self.photo.part) { write_value(out, "photo.part", &self.photo.part); }
        if shown.is_none_or(|s| s.photo.part_options != self.photo.part_options) { write_value(out, "photo.partOptions", &self.photo.part_options); }
        if shown.is_none_or(|s| s.photo.ask_delete != self.photo.ask_delete) { write_value(out, "photo.askDelete", &self.photo.ask_delete); }
        if shown.is_none_or(|s| s.due.summary != self.due.summary) { write_value(out, "due.summary", &self.due.summary); }
        if shown.is_none_or(|s| s.due.none != self.due.none) { write_value(out, "due.none", &self.due.none); }
        if shown.is_none_or(|s| s.due.has != self.due.has) { write_value(out, "due.has", &self.due.has); }
        if shown.is_none_or(|s| s.due.list != self.due.list) { write_value(out, "due.list", &self.due.list); }
        if shown.is_none_or(|s| s.due.soon != self.due.soon) { write_value(out, "due.soon", &self.due.soon); }
        if shown.is_none_or(|s| s.due.can_remind != self.due.can_remind) { write_value(out, "due.canRemind", &self.due.can_remind); }
        if shown.is_none_or(|s| s.due.remind != self.due.remind) { write_value(out, "due.remind", &self.due.remind); }
        if shown.is_none_or(|s| s.due.refused != self.due.refused) { write_value(out, "due.refused", &self.due.refused); }
        if shown.is_none_or(|s| s.due.usual != self.due.usual) { write_value(out, "due.usual", &self.due.usual); }
        if shown.is_none_or(|s| s.due.usual_options != self.due.usual_options) { write_value(out, "due.usualOptions", &self.due.usual_options); }
        if shown.is_none_or(|s| s.due.title != self.due.title) { write_value(out, "due.title", &self.due.title); }
        if shown.is_none_or(|s| s.due.subtitle != self.due.subtitle) { write_value(out, "due.subtitle", &self.due.subtitle); }
        if shown.is_none_or(|s| s.due.text != self.due.text) { write_value(out, "due.text", &self.due.text); }
        if shown.is_none_or(|s| s.due.letter != self.due.letter) { write_value(out, "due.letter", &self.due.letter); }
        if shown.is_none_or(|s| s.due.ways != self.due.ways) { write_value(out, "due.ways", &self.due.ways); }
        if shown.is_none_or(|s| s.due.later_options != self.due.later_options) { write_value(out, "due.laterOptions", &self.due.later_options); }
        if shown.is_none_or(|s| s.due.later != self.due.later) { write_value(out, "due.later", &self.due.later); }
        if shown.is_none_or(|s| s.activity.title != self.activity.title) { write_value(out, "activity.title", &self.activity.title); }
        if shown.is_none_or(|s| s.activity.list != self.activity.list) { write_value(out, "activity.list", &self.activity.list); }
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
        if shown.is_none_or(|s| s.settings.files != self.settings.files) { write_value(out, "settings.files", &self.settings.files); }
        if shown.is_none_or(|s| s.settings.mobile_data != self.settings.mobile_data) { write_value(out, "settings.mobileData", &self.settings.mobile_data); }
        if shown.is_none_or(|s| s.settings.asks_mobile_data != self.settings.asks_mobile_data) { write_value(out, "settings.asksMobileData", &self.settings.asks_mobile_data); }
        if shown.is_none_or(|s| s.settings.files_only != self.settings.files_only) { write_value(out, "settings.filesOnly", &self.settings.files_only); }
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
        if shown.is_none_or(|s| s.areas.list != self.areas.list) { write_value(out, "areas.list", &self.areas.list); }
    }
}

/// Everything a control can ask for.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    AppOpen { screen: Screen },
    AppClose,
    AppTab { tab: String },
    AppLeave,
    AppToggleMic,
    AppShowWrongPiano,
    AppClearNotice,
    NewsToggle { id: String },
    TodayGoOn,
    TodayOpenVisit,
    PianosSetSearch { value: String },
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
    PianoSetSearch { value: String },
    PianoGoOn,
    PianoKeepStrikes,
    ClientsSetSearch { value: String },
    ClientsOpen { id: String },
    ClientsNew,
    ClientsNewForPiano,
    ClientsEdit,
    ClientsSetName { value: String },
    ClientsSetPhone { value: String },
    ClientsSetEmail { value: String },
    ClientsSetAddress { value: String },
    ClientsPickAddress { id: String },
    ClientsSetNote { value: String },
    ClientsAdd,
    ClientsAskDelete,
    ClientsKeep,
    ClientsDelete,
    ClientsReach { id: String },
    ClientsAddPiano,
    PastSetText { value: String },
    PastPickFile,
    PastChange,
    PastAdd,
    PastAskUndo { id: String },
    PastUndo,
    PastKeep,
    CardOpen { id: String },
    CardStart,
    CardVisit,
    CardLook,
    CardOpenSelfCheck,
    CardSetClient { value: String },
    CardSetNewClient { value: String },
    CardOpenClient,
    CardSetMaker { value: String },
    CardSetSerial { value: String },
    CardSetYear { value: String },
    CardSetPlace { value: String },
    CardSetEvery { value: String },
    CardSetTunedBefore { value: String },
    CardSetNext { value: String },
    ServiceOpen { id: String },
    ServiceTune,
    ServiceOpenClient,
    ServiceSetNote { value: String },
    ServiceSetTuned { value: bool },
    InspectionPick { x: f64, y: f64 },
    InspectionOpen { id: String },
    InspectionRestFine,
    PartSetHow { value: String },
    PartSetNote { value: String },
    PhotoTake { whole: bool },
    PhotoChoose { whole: bool },
    PhotoOpen { id: String },
    PhotoSetNote { value: String },
    PhotoSetPart { value: String },
    PhotoAskDelete,
    PhotoKeep,
    PhotoDelete,
    InvoiceOfVisit,
    InvoiceOfClient,
    InvoiceOfNobody,
    InvoiceOpen { id: String },
    InvoiceCopy,
    InvoiceAdd { id: String },
    InvoiceAddOwn,
    InvoiceAddOff,
    InvoiceOpenLine { id: String },
    InvoiceShare,
    InvoiceTurnPage,
    InvoiceOpenPayment { id: String },
    InvoiceSetClient { value: String },
    InvoiceSetNumber { value: String },
    InvoiceSetOn { value: String },
    InvoiceSetDue { value: String },
    InvoiceSetNote { value: String },
    InvoiceAskDelete,
    InvoiceAskCancel,
    InvoiceKeep,
    InvoiceDelete,
    InvoiceCancel,
    InvoiceRestore,
    InvoiceRepeat,
    PayPlanSetKind { value: String },
    PayPlanOpenPart { id: String },
    PayPlanAdd,
    PayPartSetKind { value: String },
    PayPartSetRate { value: f64 },
    PayPartSetAmount { value: f64 },
    PayPartSetDue { value: String },
    PayPartRemove,
    EstimateOfNobody,
    EstimateOfClient,
    EstimateOfVisit,
    EstimateOpen { id: String },
    EstimateShare,
    EstimateAccept,
    EstimateDecline,
    EstimateReopen,
    EstimateInvoice,
    EstimateSetUntil { value: String },
    EstimateCopy,
    EstimatesSetSearch { value: String },
    RepeatNew,
    RepeatOpen { id: String },
    RepeatMake { id: String },
    RepeatMakeThis,
    RepeatSkip,
    RepeatStop,
    RepeatGoOn,
    RepeatSetEvery { value: String },
    RepeatSetNext { value: String },
    RepeatSetUntil { value: String },
    RepeatOpenMade { id: String },
    ItemsSetSearch { value: String },
    LineSetText { value: String },
    LineSetCount { value: f64 },
    LineSetEach { value: f64 },
    LineSetTaxed { value: bool },
    LineSetOffKind { value: String },
    LineSetOffRate { value: f64 },
    LineSetOffAmount { value: f64 },
    LineKeep,
    LineRemove,
    NudgeOpen,
    NudgeSetLetter { value: String },
    NudgeSend { id: String },
    NudgeShare,
    PayOpen,
    PayOfVisit,
    PayQuick,
    PayFor { id: String },
    PaySetItem { value: String },
    PaySetPrice { value: f64 },
    PaySetClient { value: String },
    PaySetAmount { value: f64 },
    PaySetTip { value: String },
    PaySetOwnTip { value: f64 },
    PaySetHow { value: String },
    PaySetGiven { value: String },
    PaySetOwnGiven { value: f64 },
    PaySetNote { value: String },
    PaySendLink,
    PayDone,
    PayUndo,
    PayClose,
    PaymentSetAmount { value: f64 },
    PaymentSetTip { value: f64 },
    PaymentSetFee { value: f64 },
    PaymentSetHow { value: String },
    PaymentSetOn { value: String },
    PaymentSetNote { value: String },
    PaymentRemove,
    RefundOpen,
    RefundSetAmount { value: f64 },
    RefundSetHow { value: String },
    RefundSetNote { value: String },
    RefundDone,
    EarningsShow { value: String },
    EarningsSetSearch { value: String },
    EarningsPickMonth { x: f64, y: f64 },
    EarningsSetRemind { value: bool },
    ReportSetPeriod { value: String },
    ReportExport,
    ShopSetName { value: String },
    ShopSetAddress { value: String },
    ShopPickAddress { id: String },
    AreasToggle { id: String },
    ShopSetPhone { value: String },
    ShopSetEmail { value: String },
    ShopSetTaxNumber { value: String },
    ShopSetTax { value: String },
    ShopSetTaxRate { value: f64 },
    ShopSetTerms { value: String },
    ShopSetHowToPay { value: String },
    ShopSetCurrency { value: String },
    ShopSetVenmo { value: String },
    ShopSetVenmoBusiness { value: bool },
    ShopTryVenmo,
    ShopSetTips { value: String },
    ShopOpenPrice { id: String },
    ShopAddPrice,
    PriceSetName { value: String },
    PriceSetAmount { value: f64 },
    PriceSetTaxed { value: bool },
    PriceSetUsual { value: bool },
    PriceRemove,
    DueOpen { id: String },
    DueSetLetter { value: String },
    DueSend { id: String },
    DueLater { value: String },
    DueOpenCard,
    DueSetUsual { value: String },
    DueSetRemind { value: bool },
    ActivityOfClient,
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
    SettingsSetMobileData { value: bool },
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
            "app.leave" => Action::AppLeave,
            "app.toggleMic" => Action::AppToggleMic,
            "app.showWrongPiano" => Action::AppShowWrongPiano,
            "app.clearNotice" => Action::AppClearNotice,
            "news.toggle" => Action::NewsToggle { id: args.text("id")? },
            "today.goOn" => Action::TodayGoOn,
            "today.openVisit" => Action::TodayOpenVisit,
            "pianos.setSearch" => Action::PianosSetSearch { value: args.text("value")? },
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
            "piano.setSearch" => Action::PianoSetSearch { value: args.text("value")? },
            "piano.goOn" => Action::PianoGoOn,
            "piano.keepStrikes" => Action::PianoKeepStrikes,
            "clients.setSearch" => Action::ClientsSetSearch { value: args.text("value")? },
            "clients.open" => Action::ClientsOpen { id: args.text("id")? },
            "clients.new" => Action::ClientsNew,
            "clients.newForPiano" => Action::ClientsNewForPiano,
            "clients.edit" => Action::ClientsEdit,
            "clients.setName" => Action::ClientsSetName { value: args.text("value")? },
            "clients.setPhone" => Action::ClientsSetPhone { value: args.text("value")? },
            "clients.setEmail" => Action::ClientsSetEmail { value: args.text("value")? },
            "clients.setAddress" => Action::ClientsSetAddress { value: args.text("value")? },
            "clients.pickAddress" => Action::ClientsPickAddress { id: args.text("id")? },
            "clients.setNote" => Action::ClientsSetNote { value: args.text("value")? },
            "clients.add" => Action::ClientsAdd,
            "clients.askDelete" => Action::ClientsAskDelete,
            "clients.keep" => Action::ClientsKeep,
            "clients.delete" => Action::ClientsDelete,
            "clients.reach" => Action::ClientsReach { id: args.text("id")? },
            "clients.addPiano" => Action::ClientsAddPiano,
            "past.setText" => Action::PastSetText { value: args.text("value")? },
            "past.pickFile" => Action::PastPickFile,
            "past.change" => Action::PastChange,
            "past.add" => Action::PastAdd,
            "past.askUndo" => Action::PastAskUndo { id: args.text("id")? },
            "past.undo" => Action::PastUndo,
            "past.keep" => Action::PastKeep,
            "card.open" => Action::CardOpen { id: args.text("id")? },
            "card.start" => Action::CardStart,
            "card.visit" => Action::CardVisit,
            "card.look" => Action::CardLook,
            "card.openSelfCheck" => Action::CardOpenSelfCheck,
            "card.setClient" => Action::CardSetClient { value: args.text("value")? },
            "card.setNewClient" => Action::CardSetNewClient { value: args.text("value")? },
            "card.openClient" => Action::CardOpenClient,
            "card.setMaker" => Action::CardSetMaker { value: args.text("value")? },
            "card.setSerial" => Action::CardSetSerial { value: args.text("value")? },
            "card.setYear" => Action::CardSetYear { value: args.text("value")? },
            "card.setPlace" => Action::CardSetPlace { value: args.text("value")? },
            "card.setEvery" => Action::CardSetEvery { value: args.text("value")? },
            "card.setTunedBefore" => Action::CardSetTunedBefore { value: args.text("value")? },
            "card.setNext" => Action::CardSetNext { value: args.text("value")? },
            "service.open" => Action::ServiceOpen { id: args.text("id")? },
            "service.tune" => Action::ServiceTune,
            "service.openClient" => Action::ServiceOpenClient,
            "service.setNote" => Action::ServiceSetNote { value: args.text("value")? },
            "service.setTuned" => Action::ServiceSetTuned { value: args.boolean("value")? },
            "inspection.pick" => Action::InspectionPick { x: args.number("x")?, y: args.number("y")? },
            "inspection.open" => Action::InspectionOpen { id: args.text("id")? },
            "inspection.restFine" => Action::InspectionRestFine,
            "part.setHow" => Action::PartSetHow { value: args.text("value")? },
            "part.setNote" => Action::PartSetNote { value: args.text("value")? },
            "photo.take" => Action::PhotoTake { whole: args.boolean("whole")? },
            "photo.choose" => Action::PhotoChoose { whole: args.boolean("whole")? },
            "photo.open" => Action::PhotoOpen { id: args.text("id")? },
            "photo.setNote" => Action::PhotoSetNote { value: args.text("value")? },
            "photo.setPart" => Action::PhotoSetPart { value: args.text("value")? },
            "photo.askDelete" => Action::PhotoAskDelete,
            "photo.keep" => Action::PhotoKeep,
            "photo.delete" => Action::PhotoDelete,
            "invoice.ofVisit" => Action::InvoiceOfVisit,
            "invoice.ofClient" => Action::InvoiceOfClient,
            "invoice.ofNobody" => Action::InvoiceOfNobody,
            "invoice.open" => Action::InvoiceOpen { id: args.text("id")? },
            "invoice.copy" => Action::InvoiceCopy,
            "invoice.add" => Action::InvoiceAdd { id: args.text("id")? },
            "invoice.addOwn" => Action::InvoiceAddOwn,
            "invoice.addOff" => Action::InvoiceAddOff,
            "invoice.openLine" => Action::InvoiceOpenLine { id: args.text("id")? },
            "invoice.share" => Action::InvoiceShare,
            "invoice.turnPage" => Action::InvoiceTurnPage,
            "invoice.openPayment" => Action::InvoiceOpenPayment { id: args.text("id")? },
            "invoice.setClient" => Action::InvoiceSetClient { value: args.text("value")? },
            "invoice.setNumber" => Action::InvoiceSetNumber { value: args.text("value")? },
            "invoice.setOn" => Action::InvoiceSetOn { value: args.text("value")? },
            "invoice.setDue" => Action::InvoiceSetDue { value: args.text("value")? },
            "invoice.setNote" => Action::InvoiceSetNote { value: args.text("value")? },
            "invoice.askDelete" => Action::InvoiceAskDelete,
            "invoice.askCancel" => Action::InvoiceAskCancel,
            "invoice.keep" => Action::InvoiceKeep,
            "invoice.delete" => Action::InvoiceDelete,
            "invoice.cancel" => Action::InvoiceCancel,
            "invoice.restore" => Action::InvoiceRestore,
            "invoice.repeat" => Action::InvoiceRepeat,
            "payPlan.setKind" => Action::PayPlanSetKind { value: args.text("value")? },
            "payPlan.openPart" => Action::PayPlanOpenPart { id: args.text("id")? },
            "payPlan.add" => Action::PayPlanAdd,
            "payPart.setKind" => Action::PayPartSetKind { value: args.text("value")? },
            "payPart.setRate" => Action::PayPartSetRate { value: args.number("value")? },
            "payPart.setAmount" => Action::PayPartSetAmount { value: args.number("value")? },
            "payPart.setDue" => Action::PayPartSetDue { value: args.text("value")? },
            "payPart.remove" => Action::PayPartRemove,
            "estimate.ofNobody" => Action::EstimateOfNobody,
            "estimate.ofClient" => Action::EstimateOfClient,
            "estimate.ofVisit" => Action::EstimateOfVisit,
            "estimate.open" => Action::EstimateOpen { id: args.text("id")? },
            "estimate.share" => Action::EstimateShare,
            "estimate.accept" => Action::EstimateAccept,
            "estimate.decline" => Action::EstimateDecline,
            "estimate.reopen" => Action::EstimateReopen,
            "estimate.invoice" => Action::EstimateInvoice,
            "estimate.setUntil" => Action::EstimateSetUntil { value: args.text("value")? },
            "estimate.copy" => Action::EstimateCopy,
            "estimates.setSearch" => Action::EstimatesSetSearch { value: args.text("value")? },
            "repeat.new" => Action::RepeatNew,
            "repeat.open" => Action::RepeatOpen { id: args.text("id")? },
            "repeat.make" => Action::RepeatMake { id: args.text("id")? },
            "repeat.makeThis" => Action::RepeatMakeThis,
            "repeat.skip" => Action::RepeatSkip,
            "repeat.stop" => Action::RepeatStop,
            "repeat.goOn" => Action::RepeatGoOn,
            "repeat.setEvery" => Action::RepeatSetEvery { value: args.text("value")? },
            "repeat.setNext" => Action::RepeatSetNext { value: args.text("value")? },
            "repeat.setUntil" => Action::RepeatSetUntil { value: args.text("value")? },
            "repeat.openMade" => Action::RepeatOpenMade { id: args.text("id")? },
            "items.setSearch" => Action::ItemsSetSearch { value: args.text("value")? },
            "line.setText" => Action::LineSetText { value: args.text("value")? },
            "line.setCount" => Action::LineSetCount { value: args.number("value")? },
            "line.setEach" => Action::LineSetEach { value: args.number("value")? },
            "line.setTaxed" => Action::LineSetTaxed { value: args.boolean("value")? },
            "line.setOffKind" => Action::LineSetOffKind { value: args.text("value")? },
            "line.setOffRate" => Action::LineSetOffRate { value: args.number("value")? },
            "line.setOffAmount" => Action::LineSetOffAmount { value: args.number("value")? },
            "line.keep" => Action::LineKeep,
            "line.remove" => Action::LineRemove,
            "nudge.open" => Action::NudgeOpen,
            "nudge.setLetter" => Action::NudgeSetLetter { value: args.text("value")? },
            "nudge.send" => Action::NudgeSend { id: args.text("id")? },
            "nudge.share" => Action::NudgeShare,
            "pay.open" => Action::PayOpen,
            "pay.ofVisit" => Action::PayOfVisit,
            "pay.quick" => Action::PayQuick,
            "pay.for" => Action::PayFor { id: args.text("id")? },
            "pay.setItem" => Action::PaySetItem { value: args.text("value")? },
            "pay.setPrice" => Action::PaySetPrice { value: args.number("value")? },
            "pay.setClient" => Action::PaySetClient { value: args.text("value")? },
            "pay.setAmount" => Action::PaySetAmount { value: args.number("value")? },
            "pay.setTip" => Action::PaySetTip { value: args.text("value")? },
            "pay.setOwnTip" => Action::PaySetOwnTip { value: args.number("value")? },
            "pay.setHow" => Action::PaySetHow { value: args.text("value")? },
            "pay.setGiven" => Action::PaySetGiven { value: args.text("value")? },
            "pay.setOwnGiven" => Action::PaySetOwnGiven { value: args.number("value")? },
            "pay.setNote" => Action::PaySetNote { value: args.text("value")? },
            "pay.sendLink" => Action::PaySendLink,
            "pay.done" => Action::PayDone,
            "pay.undo" => Action::PayUndo,
            "pay.close" => Action::PayClose,
            "payment.setAmount" => Action::PaymentSetAmount { value: args.number("value")? },
            "payment.setTip" => Action::PaymentSetTip { value: args.number("value")? },
            "payment.setFee" => Action::PaymentSetFee { value: args.number("value")? },
            "payment.setHow" => Action::PaymentSetHow { value: args.text("value")? },
            "payment.setOn" => Action::PaymentSetOn { value: args.text("value")? },
            "payment.setNote" => Action::PaymentSetNote { value: args.text("value")? },
            "payment.remove" => Action::PaymentRemove,
            "refund.open" => Action::RefundOpen,
            "refund.setAmount" => Action::RefundSetAmount { value: args.number("value")? },
            "refund.setHow" => Action::RefundSetHow { value: args.text("value")? },
            "refund.setNote" => Action::RefundSetNote { value: args.text("value")? },
            "refund.done" => Action::RefundDone,
            "earnings.show" => Action::EarningsShow { value: args.text("value")? },
            "earnings.setSearch" => Action::EarningsSetSearch { value: args.text("value")? },
            "earnings.pickMonth" => Action::EarningsPickMonth { x: args.number("x")?, y: args.number("y")? },
            "earnings.setRemind" => Action::EarningsSetRemind { value: args.boolean("value")? },
            "report.setPeriod" => Action::ReportSetPeriod { value: args.text("value")? },
            "report.export" => Action::ReportExport,
            "shop.setName" => Action::ShopSetName { value: args.text("value")? },
            "shop.setAddress" => Action::ShopSetAddress { value: args.text("value")? },
            "shop.pickAddress" => Action::ShopPickAddress { id: args.text("id")? },
            "areas.toggle" => Action::AreasToggle { id: args.text("id")? },
            "shop.setPhone" => Action::ShopSetPhone { value: args.text("value")? },
            "shop.setEmail" => Action::ShopSetEmail { value: args.text("value")? },
            "shop.setTaxNumber" => Action::ShopSetTaxNumber { value: args.text("value")? },
            "shop.setTax" => Action::ShopSetTax { value: args.text("value")? },
            "shop.setTaxRate" => Action::ShopSetTaxRate { value: args.number("value")? },
            "shop.setTerms" => Action::ShopSetTerms { value: args.text("value")? },
            "shop.setHowToPay" => Action::ShopSetHowToPay { value: args.text("value")? },
            "shop.setCurrency" => Action::ShopSetCurrency { value: args.text("value")? },
            "shop.setVenmo" => Action::ShopSetVenmo { value: args.text("value")? },
            "shop.setVenmoBusiness" => Action::ShopSetVenmoBusiness { value: args.boolean("value")? },
            "shop.tryVenmo" => Action::ShopTryVenmo,
            "shop.setTips" => Action::ShopSetTips { value: args.text("value")? },
            "shop.openPrice" => Action::ShopOpenPrice { id: args.text("id")? },
            "shop.addPrice" => Action::ShopAddPrice,
            "price.setName" => Action::PriceSetName { value: args.text("value")? },
            "price.setAmount" => Action::PriceSetAmount { value: args.number("value")? },
            "price.setTaxed" => Action::PriceSetTaxed { value: args.boolean("value")? },
            "price.setUsual" => Action::PriceSetUsual { value: args.boolean("value")? },
            "price.remove" => Action::PriceRemove,
            "due.open" => Action::DueOpen { id: args.text("id")? },
            "due.setLetter" => Action::DueSetLetter { value: args.text("value")? },
            "due.send" => Action::DueSend { id: args.text("id")? },
            "due.later" => Action::DueLater { value: args.text("value")? },
            "due.openCard" => Action::DueOpenCard,
            "due.setUsual" => Action::DueSetUsual { value: args.text("value")? },
            "due.setRemind" => Action::DueSetRemind { value: args.boolean("value")? },
            "activity.ofClient" => Action::ActivityOfClient,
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
            "settings.setMobileData" => Action::SettingsSetMobileData { value: args.boolean("value")? },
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
