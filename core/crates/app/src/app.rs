//! The whole app: takes in sound and touches, and gives back what changed.

use crate::business::{Asked, Day, Desk};
use crate::charts::Charts;
use crate::graphs::Graphs;
use crate::check::Checking;
use crate::client::Client;
use crate::curves::Curves;
use crate::ear::{Ear, Listening, Playing};
use crate::export::Gathering;
use crate::generated::{Action, Drawing, Icon, Screen, State};
use crate::json::{Args, Object};
use crate::last_tuning::Last;
use crate::methods::{Compared, Steps};
use crate::octaves::Octaves;
use crate::addresses::{Addresses, Whose};
use crate::packs::Packs;
use crate::pianos::PianoForm;
use crate::recording::Recording;
use crate::self_check::SelfCheck;
use crate::store::Store;
use crate::sweep::Sweep;
use crate::sync::Sync;
use crate::test_piano::TestPiano;
use crate::timing::Timing;
use crate::tune::Tune;
use crate::which::Which;
use crate::words::{Choice, Library, Say, Words, say};
use crate::{Device, Effect, Mic, Record, Tick, charts};
use opentuner_dsp::{Event, Stage, StrikeModel};
use serde_json::Value;
use std::sync::Arc;

/// Milliseconds without a strike before slow work is done.
const QUIET: f64 = 1500.0;

pub struct Core {
    pub(crate) device: Device,
    /// Milliseconds since 1970, from the last tick.
    pub(crate) now: f64,
    pub(crate) store: Store,
    pub(crate) sync: Sync,
    pub(crate) curves: Curves,
    pub(crate) ear: Ear,
    pub(crate) tab: Screen,
    /// A strike that began before this belongs to the screen it was struck on.
    pub(crate) tab_since: f64,
    /// The language everything is worded in. Nothing that is kept or compared goes through it.
    pub(crate) words: Arc<Words>,
    /// Every text in every language, as the app came with them or newer ones.
    pub(crate) library: Arc<Library>,
    pub(crate) packs: Packs,
    pub(crate) addresses: Addresses,
    /// The app has its texts in this language.
    is_told: bool,
    pub(crate) notice: Option<Say>,
    pub(crate) tune: Tune,
    pub(crate) sweep: Sweep,
    pub(crate) check: Checking,
    pub(crate) octaves: Octaves,
    pub(crate) client: Client,
    pub(crate) self_check: Option<SelfCheck>,
    pub(crate) timing: Timing,
    pub(crate) which: Which,
    pub(crate) compared: Compared,
    pub(crate) steps: Steps,
    pub(crate) last: Last,
    pub(crate) recording: Recording,
    pub(crate) gathering: Option<Gathering>,
    pub(crate) test: TestPiano,
    pub(crate) piano_form: PianoForm,
    pub(crate) desk: Desk,
    pub(crate) news_seen: Option<String>,
    /// Versions in What's new that were opened or closed by hand.
    pub(crate) news_turned: Vec<String>,
    pub(crate) charts: Charts,
    pub(crate) graphs: Graphs,
    pub(crate) effects: Vec<Effect>,
    /// Something happened, so the whole state is worked out again. Otherwise only what moves with time is.
    pub(crate) stale: bool,
    /// The curve moved, so the engine has to hear of it.
    retune: bool,
    last_strike: f64,
    was_moving: bool,
    /// Touches that came before the clock did.
    waiting: Vec<String>,
    state: State,
    shown: Option<State>,
    events: Vec<Event>,
}

impl Core {
    pub fn new(device: Device) -> Core {
        let library = Arc::new(Library::built_in());
        let words = Arc::new(Words::new(Core::spoken(&device, &Store::default()), library.clone()));
        Core {
            words,
            library,
            packs: Packs::default(),
            addresses: Addresses::default(),
            is_told: false,
            sync: Sync::new(device.seed),
            device,
            now: 0.0,
            store: Store::default(),
            curves: Curves::default(),
            ear: Ear::default(),
            tab: Screen::Today,
            tab_since: 0.0,
            notice: None,
            tune: Tune::default(),
            sweep: Sweep::default(),
            check: Checking::default(),
            octaves: Octaves::default(),
            client: Client::default(),
            self_check: None,
            timing: Timing::default(),
            which: Which::default(),
            compared: Compared::default(),
            steps: Steps::default(),
            last: Last::default(),
            recording: Recording::default(),
            gathering: None,
            test: TestPiano::default(),
            piano_form: PianoForm::default(),
            desk: Desk::default(),
            news_seen: None,
            news_turned: Vec::new(),
            charts: Charts::default(),
            graphs: Graphs::default(),
            effects: Vec::new(),
            stale: true,
            retune: true,
            last_strike: 0.0,
            was_moving: false,
            waiting: Vec::new(),
            state: State::default(),
            shown: None,
            events: Vec::new(),
        }
    }
    /// Everything saved before, once, right after `new`.
    pub fn restore(&mut self, mut records: Vec<Record>) {
        for r in &mut records {
            self.recording.restore(r);
            self.sync.restore(r);
            self.packs.restore(r);
            self.addresses.restore(r);
        }
        self.store.restore(records);
    }
    /// What the device and the settings say about language.
    fn spoken(device: &Device, store: &Store) -> Choice {
        let set = &store.settings;
        Choice { language: set.language.clone(), key_names: set.key_names.clone(), device: device.languages.clone(), minutes_from_utc: device.minutes_from_utc, clock_24_hours: device.clock_24_hours }
    }
    /// Words everything again if the language, the texts, the key names or the clock changed.
    pub(crate) fn choose_words(&mut self) {
        let choice = Core::spoken(&self.device, &self.store);
        if self.words.are_for(&choice, &self.library) {
            return;
        }
        self.words = Arc::new(Words::new(choice, self.library.clone()));
        self.is_told = false;
        self.state = State::default();
        self.charts.all_again();
        self.desk_all_again();
        self.stale = true;
    }
    /// The person changed the device's languages while the app was running.
    pub fn languages(&mut self, languages: Vec<String>) {
        self.device.languages = languages;
        self.choose_words();
    }
    /// In the person's language.
    pub(crate) fn word(&self, what: Say) -> String {
        self.words.say(&what)
    }
    pub(crate) fn has_begun(&self) -> bool {
        !self.store.pianos.is_empty() && self.now > 0.0
    }

    // ---- sound ----

    /// Sound from the microphone, any number of samples at a time.
    pub fn hear(&mut self, samples: &[f32], rate: f64) {
        if self.has_begun() && self.ear.mic_counts() {
            self.listen(samples, rate);
        }
    }
    pub fn mic(&mut self, mic: Mic) {
        let on = mic == Mic::On;
        if self.ear.mic_on && !on {
            self.judge_the_rest();
        }
        if self.ear.mic_on != on {
            self.effects.push(Effect::StayAwake(on));
        }
        self.ear.mic_on = on;
        if mic == Mic::Refused {
            self.notice = Some(say::app_no_mic());
        }
        self.stale = true;
    }
    pub fn sound_ended(&mut self) {
        if self.ear.ended(self.now) {
            self.clip_ended();
            self.stale = true;
        }
    }
    fn listen(&mut self, samples: &[f32], rate: f64) {
        self.prepare_ear();
        if self.recording.is_running() {
            self.record_sound(samples, rate);
        }
        let mut events = std::mem::take(&mut self.events);
        self.ear.hear(samples, rate, &mut events);
        self.take_events(&mut events);
        self.events = events;
    }
    /// No more sound comes for now: judge what was still ringing.
    pub(crate) fn judge_the_rest(&mut self) {
        let mut events = std::mem::take(&mut self.events);
        self.ear.flush(&mut events);
        self.take_events(&mut events);
        self.events = events;
    }
    /// Tells the engine what this screen wants to hear.
    fn prepare_ear(&mut self) {
        let checking = self.self_check.as_ref().and_then(|c| c.key());
        let recording = self.recording.is_running();
        let steady = matches!(self.tab, Screen::Sweep) || checking.is_some() || recording;
        let tuning = matches!(self.tab, Screen::Tune | Screen::Octave | Screen::Client) && !steady;
        // training recordings are always judged the usual way
        let model = if self.store.settings.old_detector || recording { StrikeModel::Trees } else { StrikeModel::Net };
        // on Octave any octave counts, unless a locked key opened it
        let lock = self.tune.lock.filter(|_| tuning && (self.tab != Screen::Octave || self.tune.came_from_octave));
        let listening = Listening { lock, follow: self.tab == Screen::Tune && !steady, first_look: tuning, short: steady, model };
        self.ear.listen_for(listening, self.curves.engine(), std::mem::take(&mut self.retune));
        let expected = match self.tab {
            _ if recording => self.recording.key(),
            _ if checking.is_some() => checking,
            Screen::Sweep => Some(self.sweep.key),
            _ => Some(self.tune.expected()),
        };
        self.ear.detector.set_recent(expected.map(crate::curves::key));
    }
    fn take_events(&mut self, events: &mut Vec<Event>) {
        for e in events.drain(..) {
            match e {
                Event::Frame { .. } | Event::Onset(_) => {}
                Event::Sustained { .. } => {
                    self.tune.measure(self.now);
                    self.stale = true;
                }
                Event::Needle(f) => {
                    if self.tab == Screen::Tune && !self.recording.is_running() && !self.needs_sweep() {
                        self.needle_frame(f);
                    }
                }
                Event::Follow(f) => self.follow_event(f),
                Event::Strike(s) => {
                    self.strike(*s);
                    self.last_strike = self.now;
                    self.stale = true;
                }
            }
        }
    }
    fn strike(&mut self, strike: opentuner_dsp::Strike) {
        let info = strike.segment.info;
        if self.recording.is_running() {
            return self.recording_strike(strike);
        }
        // the end of a strike that was taken already goes with it, whatever is on screen by now
        if info.stage == Stage::Final && self.tune.is_ringing(info.onset) {
            return self.finish_strike(&strike.segment, strike.analysis.reading.as_ref());
        }
        if self.moment(info.onset) < self.tab_since - 50.0 {
            return;
        }
        if self.self_check.as_ref().is_some_and(|c| c.key().is_some()) {
            return self.self_check_strike(strike);
        }
        match self.tab {
            Screen::Check if info.stage == Stage::Final => self.check_heard(&strike),
            Screen::Sweep => self.sweep_strike(strike),
            Screen::Tune if self.needs_sweep() => {}
            Screen::Tune | Screen::Octave => self.tune_strike(strike),
            Screen::Client if !self.client.presenting => self.tune_strike(strike),
            _ => {}
        }
    }

    // ---- what follows from a change ----

    /// A strike was taken, finished or moved.
    pub(crate) fn strikes_changed(&mut self) {
        self.curves.plan_raise(&self.store);
        self.stale = true;
    }
    /// Anything the targets rest on changed.
    pub(crate) fn targets_changed(&mut self) {
        self.curves.update(&self.store);
        self.curves.live(&self.store);
        self.curves.plan_raise(&self.store);
        self.plan_steps();
        self.tell_wave();
        self.check.result = None;
        self.check.revision += 1;
        self.retune = true;
        self.stale = true;
    }
    /// Shows the beats of the partial the unison is judged on.
    pub(crate) fn tell_wave(&mut self) {
        let frequency = match self.tab {
            Screen::Check => self.check.result.flatten().map(|r| r.frequency).or_else(|| self.current_check().map(|c| c.frequency)),
            Screen::Octave => None,
            _ => {
                let t = &self.tune;
                let n = t.shown.key.unwrap_or(t.key);
                let on = t.shown.reading.as_ref().map(|r| if r.unison.partial > 0 { r.unison.partial } else { r.partial });
                Some(self.curves.partial(crate::curves::key(n), on.unwrap_or(1) as u32))
            }
        };
        if let Some(f) = frequency.filter(|f| (f / self.ear.wave.frequency() - 1.0).abs() > 0.003) {
            self.ear.wave.set_frequency(f);
        }
    }
    /// Goes to a tab by itself.
    pub(crate) fn show_tab(&mut self, tab: Screen) {
        self.effects.push(Effect::ShowTab(tab));
        self.packs.closed();
        self.enter_tab(tab);
    }
    fn enter_tab(&mut self, tab: Screen) {
        if self.tab == tab {
            return;
        }
        if tab == Screen::Check {
            self.check_key(self.tune.key);
        }
        let area = self.tab.area();
        self.tab = tab;
        self.tab_since = self.now;
        if tab != Screen::Tune {
            self.stop_following();
            self.save_times(true);
        }
        if tab != Screen::Client {
            self.stop_clips();
            self.self_check_stop(false);
            self.client.presenting = false;
        }
        self.tune.came_from_octave = false;
        self.test_follows_screen();
        self.tell_wave();
        match tab {
            Screen::Clients => self.clients_search(String::new()),
            Screen::Pianos => self.pianos_search(String::new()),
            _ => {}
        }
        if tab.area() != area {
            self.area_changed();
        }
    }

    // ---- touches ----

    /// The room a drawing has on screen, in points. No room means it isn't showing.
    pub fn place(&mut self, drawing: Drawing, width: f32, height: f32) {
        self.charts.place(drawing, width, height);
        if width >= 1.0 {
            match drawing {
                Drawing::MethodCurves if self.has_begun() => self.compare_methods(),
                Drawing::LastTuning if self.has_begun() => self.find_last_tuning(),
                _ => {}
            }
        }
    }
    /// What a control asked for, as JSON.
    pub fn act(&mut self, action: &str) {
        if !self.has_begun() {
            return self.waiting.push(action.to_owned());
        }
        if let Some(action) = Args::parse(action).and_then(|a| Action::read(&a)) {
            self.stale = true;
            self.packs_touched(&action);
            self.do_action(action);
        }
    }
    fn do_action(&mut self, action: Action) {
        use crate::charts::keyboard;
        let on_keyboard = |x: f64, y: f64| keyboard::key_at(x, y);
        match action {
            Action::AppOpen { screen } if screen.area().is_some() => self.show_tab(screen),
            Action::AppOpen { screen } => {
                match screen {
                    Screen::Methods | Screen::Stiffness => self.compare_methods(),
                    Screen::LastTuning => self.find_last_tuning(),
                    Screen::MoveStrikes => self.prepare_move(),
                    Screen::NewPiano => {
                        self.piano_form.start();
                        self.new_piano_of(String::new());
                    }
                    Screen::Piano => {
                        self.pianos_search(String::new());
                        self.desk_to_open_piano();
                    }
                    Screen::Visit | Screen::Inspection | Screen::Part | Screen::Photo | Screen::Invoice | Screen::InvoiceAdd | Screen::InvoiceLine | Screen::InvoicePage | Screen::Payment | Screen::Pay | Screen::Refund | Screen::Nudge | Screen::Price | Screen::Card | Screen::ClientInfo | Screen::ClientEdit | Screen::Reminder | Screen::Estimate | Screen::Repeat | Screen::PayPlan | Screen::PayPart => {
                        self.desk_to_something();
                        self.desk_to_paper(screen);
                        if !self.desk_has(screen) {
                            return self.effects.push(Effect::Back);
                        }
                        match screen {
                            Screen::Refund => self.refund_start(),
                            Screen::InvoiceAdd => self.items_search(String::new()),
                            _ => {}
                        }
                    }
                    Screen::Activity => self.activity_of_all(),
                    Screen::Estimates => self.estimates_search(String::new()),
                    Screen::News => self.read_news(),
                    Screen::PastWork => self.past_start(),
                    _ => {}
                }
                self.effects.push(Effect::Open(screen));
            }
            Action::AppClose => {
                self.recording_pause();
                self.self_check_stop(false);
                self.piano_form.ask_new_visit = false;
                self.effects.push(Effect::Close);
            }
            Action::AppTab { tab } => {
                if let Some(tab) = Screen::from_word(&tab) {
                    self.enter_tab(tab);
                }
            }
            Action::AppLeave => self.leave_tuning(),
            Action::AppToggleMic => self.effects.push(if self.ear.mic_on { Effect::StopMic } else { Effect::StartMic }),
            Action::AppShowWrongPiano => {
                self.prepare_move();
                self.effects.push(Effect::Open(Screen::MoveStrikes));
            }
            Action::AppClearNotice => self.notice = None,
            Action::NewsToggle { id } => self.turn_news(id),

            Action::TodayGoOn => self.to_tuning(),
            Action::TodayOpenVisit => self.today_open_visit(),
            Action::PianosSetSearch { value } => self.pianos_search(value),

            Action::PianoOpen { id } => {
                self.begin_at(&id);
                self.to_tuning();
                self.effects.push(Effect::Close);
            }
            Action::PianoSetNewName { value } => self.piano_form.new_name = value,
            Action::PianoSetNewPlainLow { value } => self.piano_form.new_plain_low = value.parse().ok(),
            Action::PianoAdd => {
                self.effects.push(Effect::Close);
                self.add_piano();
            }
            Action::PianoSetName { value } => {
                if !value.trim().is_empty() {
                    self.store.change_this_piano(|p| p.name = value.trim().to_owned());
                }
            }
            Action::PianoSetPlainLow { value } => self.set_plain_low(&value),
            Action::PianoAskNewVisit => self.piano_form.ask_new_visit = true,
            Action::PianoCancelNewVisit => self.piano_form.ask_new_visit = false,
            Action::PianoStartVisit => {
                self.effects.push(Effect::Close);
                self.start_visit();
            }
            Action::PianoToggleMoveGroup { id } => self.tick_group(&id),
            Action::PianoSetMoveTo { value } => self.set_move_to(value),
            Action::PianoMove => self.move_strikes(),
            Action::PianoKeepStrikes => self.keep_strikes_here(),
            Action::PianoSetSearch { value } => self.pianos_search(value),
            Action::PianoGoOn => self.go_on_with_last(),

            Action::ClientsSetSearch { value } => self.clients_search(value),
            Action::ClientsOpen { id } => self.client_open(&id),
            Action::ClientsNew => self.client_new(false),
            Action::ClientsNewForPiano => self.client_new(true),
            Action::ClientsEdit => self.client_edit(),
            Action::ClientsSetName { value } => self.client_set(|c| c.name = value),
            Action::ClientsSetPhone { value } => self.client_set(|c| c.phone = value),
            Action::ClientsSetEmail { value } => self.client_set(|c| c.email = value),
            Action::ClientsSetAddress { value } => self.address_typed(Whose::Client, value),
            Action::ClientsPickAddress { id } => self.address_pick(Whose::Client, &id),
            Action::ClientsSetNote { value } => self.client_set(|c| c.note = value),
            Action::ClientsAdd => self.client_add(),
            Action::ClientsAskDelete => self.client_ask_delete(true),
            Action::ClientsKeep => self.client_ask_delete(false),
            Action::ClientsDelete => self.client_delete(),
            Action::ClientsReach { id } => self.client_reach(&id),
            Action::ClientsAddPiano => self.client_add_piano(),

            Action::PastSetText { value } => self.past_text(value),
            Action::PastPickFile => self.past_pick_file(),
            Action::PastChange => self.past_change(),
            Action::PastAdd => self.past_add(),
            Action::PastAskUndo { id } => self.past_ask_undo(&id),
            Action::PastUndo => self.past_undo(),
            Action::PastKeep => self.past_ask_undo(""),

            Action::CardOpen { id } => self.card_open(&id),
            Action::CardStart => self.card_go(true),
            Action::CardVisit => self.card_visit(),
            Action::CardLook => self.card_go(false),
            Action::CardOpenSelfCheck => self.card_open_self_check(),
            Action::CardSetClient { value } => self.card_client(&value),
            Action::CardSetNewClient { value } => self.new_piano_of(value),
            Action::CardOpenClient => self.card_open_client(),
            Action::CardSetMaker { value } => self.card_set(|c| c.maker = value),
            Action::CardSetSerial { value } => self.card_set(|c| c.serial = value),
            Action::CardSetYear { value } => self.card_set(|c| c.year = value),
            Action::CardSetPlace { value } => self.card_set(|c| c.place = value),
            Action::CardSetEvery { value } => self.card_set(|c| c.every = value.parse().ok()),
            Action::CardSetTunedBefore { value } => self.card_set(|c| c.tuned_before = Day::read(&value)),
            Action::CardSetNext { value } => self.card_set_next(Day::read(&value)),

            Action::ServiceOpen { id } => self.service_open(&id),
            Action::ServiceTune => self.service_tune(),
            Action::ServiceOpenClient => self.service_open_client(),
            Action::ServiceSetNote { value } => self.service_note(value),
            Action::ServiceSetTuned { value } => self.service_tuned(value),
            Action::InspectionPick { x, y } => self.inspection_pick(x, y),
            Action::InspectionOpen { id } => self.inspection_open(&id),
            Action::InspectionRestFine => self.inspection_rest_is_fine(),
            Action::PartSetHow { value } => self.part_how(value),
            Action::PartSetNote { value } => self.part_note(value),
            Action::PhotoTake { whole } => self.photo_ask(true, whole),
            Action::PhotoChoose { whole } => self.photo_ask(false, whole),
            Action::PhotoOpen { id } => self.photo_open(&id),
            Action::PhotoSetNote { value } => self.photo_note(value),
            Action::PhotoSetPart { value } => self.photo_part(value),
            Action::PhotoAskDelete => self.photo_ask_delete(true),
            Action::PhotoKeep => self.photo_ask_delete(false),
            Action::PhotoDelete => self.photo_delete(),
            Action::InvoiceOfVisit => self.invoice_of_visit(),
            Action::InvoiceOfClient => self.invoice_of_client(),
            Action::InvoiceOpen { id } => self.invoice_open(&id),
            Action::InvoiceAdd { id } => self.invoice_add(&id),
            Action::InvoiceAddOwn => self.invoice_add_own(),
            Action::InvoiceAddOff => self.invoice_add_off(),
            Action::InvoiceOfNobody => self.invoice_of_nobody(),
            Action::InvoiceCopy => self.invoice_copy(),
            Action::InvoiceSetClient { value } => self.invoice_client(value),
            Action::InvoiceTurnPage => self.turn_page(),
            Action::InvoiceAskCancel => self.invoice_ask(Asked::Cancel),
            Action::InvoiceCancel => self.invoice_cancel(),
            Action::InvoiceRestore => self.invoice_restore(),
            Action::InvoiceRepeat => self.repeat_of_invoice(),
            Action::PayPlanSetKind { value } => self.plan_kind(&value),
            Action::PayPlanOpenPart { id } => self.plan_open_part(id.parse().unwrap_or(0)),
            Action::PayPlanAdd => self.plan_add(),
            Action::PayPartSetKind { value } => self.plan_part_kind(&value),
            Action::PayPartSetRate { value } => self.plan_part_rate(value),
            Action::PayPartSetAmount { value } => self.plan_part_amount(value),
            Action::PayPartSetDue { value } => self.plan_part_set(|p| p.due = Day::read(&value)),
            Action::PayPartRemove => self.plan_part_remove(),
            Action::EstimateOfNobody => self.estimate_of_nobody(),
            Action::EstimateOfClient => self.estimate_of_client(),
            Action::EstimateOfVisit => self.estimate_of_visit(),
            Action::EstimateOpen { id } => self.estimate_open(&id),
            Action::EstimateShare => self.estimate_share(),
            Action::EstimateAccept => self.estimate_accept(),
            Action::EstimateDecline => self.estimate_decline(),
            Action::EstimateReopen => self.estimate_reopen(),
            Action::EstimateInvoice => self.estimate_invoice(),
            Action::EstimateSetUntil { value } => self.estimate_until(&value),
            Action::EstimateCopy => self.estimate_copy(),
            Action::EstimatesSetSearch { value } => self.estimates_search(value),
            Action::RepeatNew => self.repeat_new(),
            Action::RepeatOpen { id } => self.repeat_open(&id),
            Action::RepeatMake { id } => self.repeat_make(&id),
            Action::RepeatMakeThis => self.repeat_make_this(),
            Action::RepeatSkip => self.repeat_skip(),
            Action::RepeatStop => self.repeat_stop(),
            Action::RepeatGoOn => self.repeat_go_on(),
            Action::RepeatSetEvery { value } => self.repeat_every(&value),
            Action::RepeatSetNext { value } => self.repeat_next(&value),
            Action::RepeatSetUntil { value } => self.repeat_until(&value),
            Action::RepeatOpenMade { id } => self.repeat_open_made(&id),
            Action::ItemsSetSearch { value } => self.items_search(value),
            Action::NudgeOpen => self.nudge_open(),
            Action::NudgeSetLetter { value } => self.nudge_letter(value),
            Action::NudgeSend { id } => self.nudge_send(&id),
            Action::NudgeShare => self.nudge_share(),
            Action::InvoiceOpenLine { id } => self.line_open(id.parse().unwrap_or(0)),
            Action::InvoiceShare => self.invoice_share(),
            Action::PayOpen => self.pay_open(),
            Action::PayOfVisit => self.pay_of_visit(),
            Action::PayQuick => self.pay_quick(),
            Action::PayFor { id } => self.pay_for(&id),
            Action::PaySetItem { value } => self.pay_item(&value),
            Action::PaySetPrice { value } => self.pay_price(value),
            Action::PaySetClient { value } => self.pay_client(value),
            Action::PaySetAmount { value } => self.pay_amount(value),
            Action::PaySetTip { value } => self.pay_tip(value),
            Action::PaySetOwnTip { value } => self.pay_own_tip(value),
            Action::PaySetHow { value } => self.pay_how(&value),
            Action::PaySetGiven { value } => self.pay_given(value),
            Action::PaySetOwnGiven { value } => self.pay_own_given(value),
            Action::PaySetNote { value } => self.pay_note(value),
            Action::PaySendLink => self.pay_send_link(),
            Action::PayDone => self.pay_done(),
            Action::PayUndo => self.pay_undo(),
            Action::PayClose => self.pay_close(),
            Action::InvoiceOpenPayment { id } => self.payment_open(&id),
            Action::InvoiceSetNumber { value } => self.invoice_set(|i| i.number = value),
            Action::InvoiceSetOn { value } => self.invoice_set(|i| i.on = Day::read(&value).or(i.on)),
            Action::InvoiceSetDue { value } => self.invoice_set(|i| i.due = Day::read(&value)),
            Action::InvoiceSetNote { value } => self.invoice_set(|i| i.note = value),
            Action::InvoiceAskDelete => self.invoice_ask(Asked::Delete),
            Action::InvoiceKeep => self.invoice_ask(Asked::Nothing),
            Action::InvoiceDelete => self.invoice_delete(),
            Action::LineSetText { value } => self.line_set(|l| l.text = value),
            Action::LineSetEach { value } => self.line_each(value),
            Action::LineSetCount { value } => self.line_count(value),
            Action::LineSetOffKind { value } => self.line_off_kind(&value),
            Action::LineSetOffRate { value } => self.line_off_rate(value),
            Action::LineSetOffAmount { value } => self.line_off_amount(value),
            Action::LineSetTaxed { value } => self.line_set(|l| l.taxed = value),
            Action::LineKeep => self.line_keep(),
            Action::LineRemove => self.line_remove(),
            Action::PaymentSetAmount { value } => self.payment_amount(value),
            Action::PaymentSetHow { value } => self.payment_set(|p| p.how = value),
            Action::PaymentSetOn { value } => self.payment_set(|p| p.on = Day::read(&value).or(p.on)),
            Action::PaymentSetTip { value } => self.payment_tip(value),
            Action::PaymentSetFee { value } => self.payment_fee(value),
            Action::PaymentSetNote { value } => self.payment_set(|p| p.note = value),
            Action::RefundOpen => self.refund_open(),
            Action::RefundSetAmount { value } => self.refund_amount(value),
            Action::RefundSetHow { value } => self.refund_how(&value),
            Action::RefundSetNote { value } => self.refund_note(value),
            Action::RefundDone => self.refund_done(),
            Action::PaymentRemove => self.payment_remove(),
            Action::EarningsShow { value } => self.earnings_show(value),
            Action::EarningsSetSearch { value } => self.earnings_search(value),
            Action::EarningsPickMonth { x, .. } => self.earnings_month(x),
            Action::EarningsSetRemind { value } => self.set_remind(true, value),
            Action::ReportSetPeriod { value } => self.report_period(value),
            Action::ReportExport => self.report_export(),
            Action::ShopSetName { value } => self.shop_set(|s| s.name = value),
            Action::ShopSetAddress { value } => self.address_typed(Whose::Own, value),
            Action::ShopPickAddress { id } => self.address_pick(Whose::Own, &id),
            Action::AreasToggle { id } => self.address_list(&id),
            Action::ShopSetPhone { value } => self.shop_set(|s| s.phone = value),
            Action::ShopSetEmail { value } => self.shop_set(|s| s.email = value),
            Action::ShopSetTaxNumber { value } => self.shop_set(|s| s.tax_number = value),
            Action::ShopSetTax { value } => self.shop_set(|s| s.tax = value),
            Action::ShopSetTaxRate { value } => self.shop_set(|s| s.tax_rate = (value * 1000.0).round().clamp(0.0, 100_000.0) as u32),
            Action::ShopSetTerms { value } => self.shop_set(|s| s.terms = value.parse().unwrap_or(s.terms)),
            Action::ShopSetHowToPay { value } => self.shop_set(|s| s.how_to_pay = value),
            Action::ShopSetCurrency { value } => self.shop_set(|s| s.currency = value),
            Action::ShopSetVenmo { value } => self.shop_set(|s| s.venmo = value),
            Action::ShopSetVenmoBusiness { value } => self.shop_set(|s| s.venmo_business = value),
            Action::ShopTryVenmo => self.venmo_try(),
            Action::ShopSetTips { value } => self.shop_tips(&value),
            Action::ShopOpenPrice { id } => self.price_open(&id),
            Action::ShopAddPrice => self.price_add(),
            Action::PriceSetName { value } => self.price_set(|p| p.name = value),
            Action::PriceSetAmount { value } => self.price_amount(value),
            Action::PriceSetTaxed { value } => self.price_set(|p| p.taxed = value),
            Action::PriceSetUsual { value } => self.price_usual(value),
            Action::PriceRemove => self.price_remove(),

            Action::DueOpen { id } => self.due_open(&id),
            Action::DueOpenCard => self.due_card(),
            Action::DueSetLetter { value } => self.due_letter(value),
            Action::DueSend { id } => self.due_send(&id),
            Action::DueLater { value } => self.due_later(&value),
            Action::DueSetRemind { value } => self.set_remind(false, value),
            Action::DueSetUsual { value } => self.set_usual_months(&value),

            Action::ActivityOfClient => self.activity_of_client(),

            Action::TuneStep { by } => self.step_key(by),
            Action::TuneToggleLock => {
                let lock = if self.tune.lock.is_some() { None } else { Some(self.tune.shown.key.unwrap_or(self.tune.key)) };
                self.lock_key(lock);
            }
            Action::TuneStopFollowing => self.stop_following(),
            Action::TuneSetWave { value } => {
                if matches!(value.as_str(), "trace" | "beat") {
                    self.store.settings.wave = value;
                    self.store.save_settings();
                }
            }
            Action::TuneSkipSweep => self.skip_sweep(),
            Action::TuneSweepFirst => self.sweep_first(),
            Action::TuneCheck => self.tune_check(),
            Action::TunePickKey { x, y } => self.touch_key(x, y),
            Action::TuneSlideKey { x } => self.slide_key(x),
            Action::TunePlayStrike { id } => self.play_strike(&id),
            Action::TuneBanner => self.banner_pressed(),
            Action::TuneNextStep => self.step_by(1),
            Action::TunePreviousStep => self.step_by(-1),
            Action::TuneShowGraph { value } => self.show_graph(&value),
            Action::TuneSizeGraph { value } => self.size_graph(&value),
            Action::TuneTapGraph { graph, x, y } => self.tap_graph(&graph, x, y),
            Action::TuneZoomGraph { graph, by, x, y, dx, dy } => self.zoom_graph(&graph, by, (x, y), (dx, dy)),
            Action::TuneWholeGraph => self.whole_graph(),

            Action::SweepSetPass { value } => self.sweep_set_pass(value == "after"),
            Action::SweepPickKey { x, y } => self.sweep_go_to(on_keyboard(x, y)),
            Action::SweepSlideKey { x } => self.sweep_slide_to(keyboard::key_beside(x, self.sweep.key)),
            Action::SweepRestart => self.sweep_restart(),
            Action::SweepRedoWeak => self.sweep_redo_weak(),
            Action::SweepSkip => self.sweep_skip(),
            Action::SweepLockCurve => self.sweep_lock(),
            Action::SweepUnlockCurve => self.sweep_unlock(),

            Action::CheckStep { by } => self.check_key((i64::from(self.check.key) + by).clamp(1, 88) as u8),
            Action::CheckPickKey { x, y } => self.check_key(on_keyboard(x, y)),
            Action::CheckSlideKey { x } => {
                let n = keyboard::key_beside(x, self.check.key);
                if n != self.check.key {
                    self.check_key(n);
                }
            }
            Action::CheckSetInterval { value } => self.check_interval(&value),
            Action::CheckSetOffBy { value } => self.check.off_by = value.clamp(-6.0, 6.0),
            Action::CheckStrike => {
                // the button is on the test piano, which opens from any screen
                if self.tab != Screen::Check {
                    let n = self.check.key;
                    self.show_tab(Screen::Check);
                    self.check_key(n);
                }
                self.check_play();
            }

            Action::CheckPlay { id } => self.play_strike(&id),

            Action::OctaveSetTestKey { value } => self.octaves.test_key = value.parse().map_or(self.octaves.test_key, |n: u8| n.clamp(1, crate::octaves::HIGHEST)),
            Action::OctaveSetTestWidth { value } => self.octaves.test_width = value.clamp(-6.0, 6.0),
            Action::OctaveStrike => {
                if !matches!(self.tab, Screen::Tune | Screen::Octave) {
                    self.show_tab(Screen::Octave);
                }
                self.octave_play();
            }

            Action::ClientSetVisit { value } => {
                self.stop_clips();
                self.client.visit = value;
                self.client.heard = None;
            }
            Action::ClientSetView { value } => {
                if matches!(value.as_str(), "before" | "after" | "both") {
                    self.stop_clips();
                    self.store.settings.client_view = value;
                    self.store.save_settings();
                }
            }
            Action::ClientPresent => self.client.presenting = true,
            Action::ClientStopPresenting => self.client.presenting = false,
            Action::ClientPickKey { x, y } => self.client_play_key(on_keyboard(x, y)),
            Action::ClientPickPlot { x, y } => {
                if let Some((id, n)) = self.charts.client_hit(x, y) {
                    self.client.heard = Some(n);
                    self.play_strike(&id);
                }
            }
            Action::ClientPlayAll => self.client_play_all(),
            Action::ClientStartSelfCheck => self.self_check_start(),
            Action::ClientStopSelfCheck => self.self_check_stop(true),
            Action::ClientSkipKey => self.self_check_skip(),
            Action::ClientSendSelfCheck => self.self_check_send(),

            Action::MethodsSetCurve { value } => self.set_curve(&value),
            Action::PlanSetTemperament { value } => self.set_temperament(&value),
            Action::PlanSetRaise { value } => self.set_raise(&value),
            Action::PlanSetCap { value } => self.set_cap(&value),
            Action::PlanSetKind { value } => self.set_kind(&value),
            Action::PlanSetOrder { value } => self.set_order(&value),
            Action::MethodsSetKeyboardFit { value } => self.set_keyboard_fit(&value),
            Action::MethodsSetStringFit { value } => self.set_string_fit(&value),
            Action::MethodsReset => self.reset_methods(),
            Action::PlanReset => self.reset_plan(),
            Action::MethodsSetShowSweep { value } => self.show_sweep_on_curves(value),
            Action::StepsGo { id } => {
                if let Ok(at) = id.parse() {
                    self.go_to_step(at);
                    self.effects.push(Effect::Close);
                }
            }

            Action::PianoSetA4 { value } => {
                if (400.0..=480.0).contains(&value) {
                    self.set_aims(|a| a.a4 = (value * 10.0).round() / 10.0, true);
                }
            }
            Action::SettingsSetA4 { value } => {
                if (400.0..=480.0).contains(&value) {
                    self.set_usual(|a| a.a4 = (value * 10.0).round() / 10.0);
                }
            }
            Action::SettingsSetCurve { value } => self.set_usual_curve(&value),
            Action::SettingsSetTemperament { value } => self.set_usual_temperament(&value),
            Action::SettingsSetTheme { value } => {
                self.store.settings.theme = value;
                self.store.save_settings();
            }
            Action::SettingsSetLanguage { value } => {
                self.store.settings.language = value;
                self.store.save_settings();
                self.choose_words();
            }
            Action::SettingsSetKeyNames { value } => {
                self.store.settings.key_names = value;
                self.store.save_settings();
                self.choose_words();
            }
            Action::SettingsSetTestPiano { value } => {
                self.store.settings.test_piano = value;
                self.store.save_settings();
            }
            Action::SettingsSetNewDetector { value } => {
                self.store.settings.old_detector = !value;
                self.store.save_settings();
            }
            Action::PianoExport => self.export_piano(),
            Action::SettingsSetMobileData { value } => self.set_mobile_data(value),
            Action::SettingsSetServer { value } => self.set_server(value),
            Action::SettingsSignIn => self.sign_in(),
            Action::SettingsSignOut => self.sign_out(),
            Action::SettingsSync => self.sync_now(),

            Action::TestSetKey { value } => self.test.key = value.parse().map_or(self.test.key, |n: u8| n.clamp(1, 88)),
            Action::TestSetStrings { value } => self.test.strings = value.parse().map_or(self.test.strings, |n: usize| n.clamp(1, 3)),
            Action::TestSetOff { value } => self.test.off = value.clamp(-30.0, 30.0),
            Action::TestSetSpread { value } => self.test.spread = value.clamp(0.0, 8.0),
            Action::TestStrike => self.test_strike(),
            Action::TestCloser => self.test_closer(),
            Action::TestNext => self.test_next(),
            Action::TestNoise { kind } => self.test_noise(&kind),
            Action::TestStop => self.test_stop(),

            Action::RecordingSetCondition { value } => self.recording_condition(value),
            Action::RecordingNewSession => self.recording_new_session(),
            Action::RecordingStart { id } => self.recording_start(&id),
            Action::RecordingPause => self.recording_pause(),
            Action::RecordingReady => self.recording_ready(),
            Action::RecordingDone => self.recording_done(),
            Action::RecordingSkip => self.recording_skip(),
            Action::RecordingExport => self.recording_export(),
        }
        self.tell_wave();
    }

    // ---- time ----

    /// `now` is milliseconds since 1970.
    pub fn tick(&mut self, now: f64) -> Tick {
        let first = !self.has_begun();
        let dt = if first { 0.0 } else { ((now - self.now) / 1000.0).clamp(0.0, 0.1) };
        self.now = now;
        self.store.set_now(now);
        if first {
            self.begin();
        }
        self.pass_time(dt);
        self.forget_touch();

        self.view();
        let mut changes = Object::new();
        self.state.changes(self.shown.as_ref(), &mut changes);
        if !changes.is_empty() {
            self.shown = Some(self.state.clone());
        }
        let pictures = charts::draw(self);
        self.effects.append(&mut self.store.take_outbox());
        let words = (!std::mem::replace(&mut self.is_told, true)).then(|| self.words.shown().to_string());
        Tick { words, screens: self.packs.tell(), state: (!changes.is_empty()).then(|| Value::Object(changes).to_string()), pictures, effects: std::mem::take(&mut self.effects) }
    }
    fn begin(&mut self) {
        self.packs_begin();
        self.choose_words();
        self.store.begin(self.now, self.sync.mark(), self.words.say(&say::piano_practice()));
        self.recording_begin_list();
        self.sync_begin();
        self.targets_changed();
        self.sweep_resume();
        self.sum_times();
        self.check_which_piano();
        self.test_follows_screen();
        for action in std::mem::take(&mut self.waiting) {
            self.act(&action);
        }
        self.go_on_where_left();
    }
    fn pass_time(&mut self, dt: f64) {
        let (sound, over) = self.ear.due(self.now);
        if !sound.is_empty() {
            let rate = self.ear.rate;
            self.listen(&sound, rate);
        }
        match over {
            Some(Playing::Made) if !self.ear.mic_on => self.judge_the_rest(),
            Some(Playing::Clip) => self.clip_ended(),
            _ => {}
        }
        self.stale |= over.is_some();
        self.tune_tick(dt);
        self.client_tick();
        self.recording_tick();
        self.store.settle_old();
        self.gather_tick();
        self.past_tick();
        self.save_times(false);
        // slow work waits until nobody is playing
        let quiet = self.now - self.last_strike > QUIET;
        let ringing = self.tune.is_live(self.now) || self.tune.measured_for(self.now).is_some_and(|s| s < 5.0) || self.ear.playing().is_some();
        self.sync_tick(quiet && !ringing);
        self.packs_tick(quiet && !ringing);
        self.addresses_tick();
        if quiet {
            self.store.pack_old_sound();
            self.store.forget_unclaimed();
            if !self.curves.live_is_current(&self.store) {
                self.curves.live(&self.store);
                self.stale = true;
            }
            self.check_which_piano();
        }
    }

    // ---- what is shown ----

    fn view(&mut self) {
        if self.stale {
            self.stale = false;
            self.sum_times();
            self.tell_wave();
            let mut s = std::mem::take(&mut self.state);
            s.app.mic_on = self.ear.mic_on;
            s.app.mic_title = self.word(if s.app.mic_on { say::app_stop() } else { say::app_listen() });
            s.app.mic_icon = if s.app.mic_on { Icon::Stop } else { Icon::Mic };
            s.app.notice = self.notice.as_ref().map_or(String::new(), |n| self.words.say(n));
            s.app.has_notice = self.notice.is_some();
            s.app.test_piano = self.store.settings.test_piano;
            self.view_piano(&mut s.piano);
            self.view_business(&mut s);
            self.view_tune(&mut s.tune);
            self.view_sweep(&mut s.sweep);
            self.view_check(&mut s.check);
            self.view_octave(&mut s.octave);
            self.view_client(&mut s.client);
            self.view_methods(&mut s.methods);
            self.view_plan(&mut s.plan);
            self.view_steps(&mut s.steps);
            self.view_last(&mut s.last);
            self.view_settings(&mut s.settings);
            self.view_test(&mut s.test);
            self.view_recording(&mut s.recording);
            self.view_news(&mut s.news);
            self.state = s;
        } else if self.tab == Screen::Tune && (self.ear.is_open() || self.tune.is_moving(self.now) || self.was_moving) {
            // once more after it stops, for the words that say so
            self.was_moving = self.tune.is_moving(self.now);
            let mut s = std::mem::take(&mut self.state.tune);
            self.view_tune_live(&mut s);
            self.state.tune = s;
        } else if self.tab == Screen::Sweep && self.sweep.running {
            let mut s = std::mem::take(&mut self.state.sweep);
            self.view_sweep_live(&mut s);
            self.state.sweep = s;
        }
        if self.recording.is_running() {
            let mut s = std::mem::take(&mut self.state.recording);
            self.view_recording(&mut s);
            self.state.recording = s;
        }
    }
}
