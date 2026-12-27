//! The business side: whose pianos these are, what was done at each visit, and who is due. It works on the same pianos and visits as
//! the tuning, and never changes a strike or a target.

mod activity;
pub mod books;
mod clients;
mod day;
mod due;
mod earnings;
mod estimates;
mod inspection;
mod invoices;
mod letters;
mod money;
mod page;
mod past;
mod pay;
pub mod pdf;
mod photos;
mod plans;
mod repeats;
mod shop;
mod table;
mod today;
mod visits;

use crate::{Core, Reminder};
use crate::generated::{Screen, State};
use crate::store::{Pass, Piano, Visit};
use crate::words::Say;
pub use photos::known as known_part;
use books::{Client, Photo};
use invoices::Paper;
pub use day::Day;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Keys struck while tuning that make a visit count as a tuning: two octaves, which no repair and no quick check takes.
const TUNING: u32 = 24;

/// After this long, going back to a piano is another visit.
pub(crate) const ANOTHER_DAY: f64 = 10.0 * 3_600_000.0;

/// What was struck at a visit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Struck {
    /// One bit for each key, and the same without those of the pass before tuning.
    all: u128,
    tuning: u128,
    first: f64,
    last: f64,
}
impl Struck {
    fn keys(&self) -> usize {
        self.all.count_ones() as usize
    }
}

/// What the person has to say yes to before it is done.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Asked {
    #[default]
    Nothing,
    Delete,
    Cancel,
}

/// What the business screens are looking at.
#[derive(Default)]
pub struct Desk {
    client: String,
    piano: String,
    visit: String,
    /// A client that isn't added yet, and the piano they are added for.
    draft: Option<Client>,
    draft_for: Option<String>,
    /// Whose a piano being added is.
    new_piano_of: String,
    search: String,
    piano_search: String,
    ask_delete: bool,
    /// The part of the piano looked at, and the photo.
    part: String,
    photo: String,
    /// What the photos asked for last are of.
    photo_for: Photo,
    photo_trouble: Option<Say>,
    /// The invoice looked at, which of its lines, the payment and the price.
    invoice: String,
    line: usize,
    /// Which part of its payment plan.
    plan_part: usize,
    payment: String,
    price: String,
    /// An invoice, estimate or repeating invoice that nothing is on yet. It is saved once there is.
    fresh: Option<(String, Paper)>,
    asked: Asked,
    item_search: String,
    /// The page of the invoice that shows, and the message that asks for the money, once the person changed it.
    page: usize,
    nudge: Option<String>,
    till: pay::Till,
    refund: pay::Refund,
    /// Which invoices are listed, and the time the report is about.
    invoices_shown: String,
    invoice_search: String,
    estimate_search: String,
    period: String,
    /// The message to a client, once the person changed it.
    letter: Option<String>,
    /// The activity list is about the client looked at.
    of_client: bool,
    /// What the device was told to remind the person of, and that it isn't allowed to.
    reminders: Option<Vec<Reminder>>,
    reminders_refused: bool,
    /// The device was asked for reminders of unpaid invoices, not of tunings.
    reminds_of_money: bool,
    /// Whose self-check the file being picked is.
    pub(crate) self_check_of: Option<String>,
    /// A list of earlier work on its way in.
    pub(crate) past: past::Past,
    paused: Option<today::Paused>,
    /// By visit.
    struck: HashMap<String, Struck>,
    /// Goes up with everything done on these screens.
    revision: u64,
    /// What was shown last, boiled down to one number.
    shown: u64,
}

impl Desk {
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}

impl Core {
    pub(crate) fn today(&self) -> Day {
        self.day_at(self.now)
    }
    fn day_at(&self, ms: f64) -> Day {
        Day::of(ms, self.device.minutes_from_utc)
    }
    /// A day, for a text that takes a date.
    fn at(&self, day: Day) -> f64 {
        day.noon(self.device.minutes_from_utc)
    }
    /// Every word is another one now.
    pub(crate) fn desk_all_again(&mut self) {
        self.desk.shown = 0;
    }
    /// Something changed that no record shows.
    pub(crate) fn desk_changed(&mut self) {
        self.desk.revision += 1;
    }

    fn count_strikes(&mut self) {
        let mut struck: HashMap<String, Struck> = HashMap::new();
        for s in &self.store.strikes {
            let bit = 1u128 << s.key;
            let of = |v: &mut Struck| {
                v.all |= bit;
                v.tuning |= if matches!(s.pass, Pass::None | Pass::After) { bit } else { 0 };
                v.first = if v.first == 0.0 { s.at } else { v.first.min(s.at) };
                v.last = v.last.max(s.at);
            };
            match struck.get_mut(&s.visit) {
                Some(v) => of(v),
                None => of(struck.entry(s.visit.clone()).or_default()),
            }
        }
        self.desk.struck = struck;
    }
    fn struck(&self, visit: &str) -> Struck {
        self.desk.struck.get(visit).copied().unwrap_or_default()
    }
    fn is_tuning(&self, visit: &Visit) -> bool {
        let said = self.store.books.services.get(&visit.id).and_then(|s| s.tuned);
        !visit.check && said.unwrap_or(self.struck(&visit.id).tuning.count_ones() >= TUNING)
    }
    /// The day a visit is known by: when its last key was struck, or when it began.
    fn day_of(&self, visit: &Visit) -> Day {
        self.day_at(self.struck(&visit.id).last.max(visit.began))
    }
    /// The moment of the last tuning in this app, or 0.
    fn tuned_at(&self, piano: &Piano) -> f64 {
        piano.visits.iter().filter(|v| self.is_tuning(v)).map(|v| self.struck(&v.id).last.max(v.began)).fold(0.0, f64::max)
    }
    fn last_tuned(&self, piano: &Piano) -> Option<Day> {
        let here = piano.visits.iter().filter(|v| self.is_tuning(v)).map(|v| self.day_of(v)).max();
        here.max(self.store.books.cards.get(&piano.id).and_then(|c| c.tuned_before))
    }
    /// A screen that is opened by itself is about the open piano, the visit going on and whose piano it is.
    pub(crate) fn desk_to_open_piano(&mut self) {
        self.desk.piano = self.store.piano().id.clone();
        self.desk.visit = self.store.visit().id.clone();
        self.desk.client = self.owner(&self.desk.piano).map_or(String::new(), |o| o.0.to_owned());
        self.desk.part = "hammers".into();
        self.desk.invoice = self.invoices(|i| i.piano == self.desk.piano).first().map_or(String::new(), |i| i.0.clone());
        let payment = self.payments_of(&self.desk.invoice).next().map(|p| p.0.clone());
        self.desk.payment = payment.unwrap_or_default();
        self.desk.price = self.prices().first().map_or(String::new(), |p| p.0.into());
        (self.desk.line, self.desk.page, self.desk.asked, self.desk.nudge) = (0, 0, Asked::Nothing, None);
        self.desk.plan_part = 0;
        self.desk.till = pay::Till::default();
        let photos = self.store.books.photos.iter().filter(|p| p.1.piano == self.desk.piano);
        self.desk.photo = photos.max_by(|a, b| a.1.at.total_cmp(&b.1.at)).map_or(String::new(), |p| p.0.clone());
        (self.desk.draft, self.desk.letter, self.desk.photo_trouble) = (None, None, None);
        self.desk_changed();
    }

    /// For a screen that is opened from another one, which knows already what it looks at. At a start nothing does.
    pub(crate) fn desk_to_something(&mut self) {
        if self.desk.visit.is_empty() {
            self.desk_to_open_piano();
        }
    }
    /// The same for an estimate, a repeating invoice or a payment plan: the first of the list when nothing says which.
    pub(crate) fn desk_to_paper(&mut self, screen: Screen) {
        let first = match screen {
            Screen::Estimate => self.estimates(|_| true).first().map(|e| e.0.clone()),
            Screen::Repeat => self.store.books.repeats.keys().next().cloned(),
            Screen::PayPlan | Screen::PayPart => self.invoices(|i| !i.plan.is_empty()).first().map(|i| i.0.clone()),
            _ => None,
        };
        if let Some(id) = first.filter(|_| !self.desk_has(screen)) {
            self.look_at_invoice(&id);
        }
    }

    /// Whether there is something for this screen to show. A browser can come back to the address of a client that is unknown by now.
    pub(crate) fn desk_has(&self, screen: Screen) -> bool {
        match screen {
            Screen::ClientInfo => self.store.books.clients.contains_key(&self.desk.client),
            Screen::InvoiceLine | Screen::InvoiceAdd | Screen::InvoicePage => self.paper_by_id(&self.desk.invoice).is_some(),
            Screen::PayPlan => matches!(self.paper_by_id(&self.desk.invoice), Some(Paper::Invoice(_) | Paper::Estimate(_))),
            Screen::PayPart => self.invoice().plan.len() > self.desk.plan_part,
            Screen::Invoice | Screen::Pay | Screen::Nudge => matches!(self.paper_by_id(&self.desk.invoice), Some(Paper::Invoice(_))),
            Screen::Estimate => matches!(self.paper_by_id(&self.desk.invoice), Some(Paper::Estimate(_))),
            Screen::Repeat => matches!(self.paper_by_id(&self.desk.invoice), Some(Paper::Repeat(_))),
            Screen::Payment | Screen::Refund => self.store.books.payments.contains_key(&self.desk.payment),
            _ => true,
        }
    }

    /// Everything the business screens show. It is worked out again only when something in it can have changed, since there may be
    /// hundreds of clients and a strike changes nothing here until it makes a visit a tuning.
    pub(crate) fn view_business(&mut self, s: &mut State) {
        self.count_strikes();
        let mut h = DefaultHasher::new();
        (self.store.books.revision, self.desk.revision, self.today(), &self.store.settings.piano, &self.store.visit().id).hash(&mut h);
        // the strikes of the visit looked at speak in its inspection
        (self.store.strikes.iter().rfind(|s| s.visit == self.desk.visit).map(|s| (&s.id, s.settled)), self.curves.revision).hash(&mut h);
        for p in &self.store.pianos {
            (&p.id, &p.name, p.lock.is_some()).hash(&mut h);
            for v in &p.visits {
                (&v.id, self.is_tuning(v), self.day_of(v)).hash(&mut h);
            }
        }
        // the first screen counts the keys of the visit going on, and lets go of it after some hours
        if !self.is_tuning_open() {
            (self.store.in_visit(&self.store.visit().id).count(), (self.now / 3_600_000.0) as i64).hash(&mut h);
        }
        let now = h.finish();
        if now == self.desk.shown {
            return;
        }
        self.desk.shown = now;
        self.view_today(&mut s.today);
        self.view_pianos(&mut s.piano);
        self.view_all_pianos(&mut s.pianos);
        self.view_clients(&mut s.clients);
        self.view_past(&mut s.past);
        self.view_card(&mut s.card);
        self.view_service(&mut s.service);
        self.view_inspection(&mut s.inspection);
        self.view_part(&mut s.part);
        self.view_photo(&mut s.photo);
        self.view_invoice(&mut s.invoice);
        self.view_items(&mut s.items);
        self.view_pay_plan(&mut s.pay_plan);
        self.view_pay_part(&mut s.pay_part);
        self.view_estimates(&mut s.estimates);
        self.view_estimate(&mut s.estimate);
        self.view_repeats(&mut s.repeats);
        self.view_repeat(&mut s.repeat);
        self.view_nudge(&mut s.nudge);
        self.view_pay(&mut s.pay);
        self.view_line(&mut s.line);
        self.view_payment(&mut s.payment);
        self.view_refund(&mut s.refund);
        self.view_earnings(&mut s.earnings);
        self.view_report(&mut s.report);
        self.view_shop(&mut s.shop);
        self.view_address_lists(&mut s.areas);
        self.view_due(&mut s.due);
        self.remind();
        self.view_activity(&mut s.activity);
    }
}

/// Whether every word of a search is somewhere in these texts.
fn finds(search: &str, texts: &[&str]) -> bool {
    let all = texts.join(" ").to_lowercase();
    search.to_lowercase().split_whitespace().all(|w| all.contains(w))
}
/// Order for names, as people read a list: capitals don't matter.
fn by_name(name: &str) -> String {
    name.to_lowercase()
}
