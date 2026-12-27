//! The business side as it is saved: clients, what is known of their pianos beside the tuning, and what was done at each visit.
//!
//! Each is a record of its own beside the piano and visit it is about, so that a note written on one device never undoes a tuning on
//! another. All of them are shared between a tuner's devices (store.rs).

use super::day::Day;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Client {
    pub name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub note: String,
    /// When the client was added.
    pub since: f64,
    pub changed: f64,
}

/// What the business knows of a piano. It has the piano's id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Card {
    pub client: String,
    pub maker: String,
    pub serial: String,
    pub year: String,
    /// Where it stands, like "Living room".
    pub place: String,
    /// Months between tunings: 0 for never, None for the usual.
    pub every: Option<u32>,
    /// The last tuning before the piano came into the app.
    pub tuned_before: Option<Day>,
    /// Put off, or agreed on: the next tuning is due then, whatever the months say. A tuning after it was set ends it.
    pub next: Option<Day>,
    pub next_set: f64,
    /// When the client was last written to about it.
    pub asked: f64,
    pub changed: f64,
}

/// What was done at a visit, beside the tuning itself. It has the visit's id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Service {
    pub note: String,
    /// Whether the visit counts as a tuning, when the person says so themselves.
    pub tuned: Option<bool>,
    pub changed: f64,
}

/// How the parts of a piano were found at a visit. It has the visit's id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Inspection {
    /// By part (inspection.rs). A newer app may know others.
    pub parts: BTreeMap<String, Found>,
    pub changed: f64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Found {
    /// "fine", "needs" or "done", or empty while it wasn't looked at.
    pub how: String,
    pub note: String,
}

/// A photo of a piano, or of one part of it. The picture itself is a record of its own, called image/ and the photo's id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Photo {
    pub piano: String,
    pub visit: String,
    /// Empty for the whole piano.
    pub part: String,
    pub note: String,
    pub at: f64,
    pub changed: f64,
}

/// What a tuner has set for the whole business. There is one, called "main".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Shop {
    /// Usual months between tunings.
    pub every: u32,
    /// What stands at the top of an invoice.
    pub name: String,
    pub address: String,
    pub phone: String,
    pub email: String,
    /// The number a business is registered for tax under, as it has to be written.
    pub tax_number: String,
    /// What the tax is called, and how much it is in thousandths of a percent. No tax while it is 0.
    pub tax: String,
    pub tax_rate: u32,
    /// Days a client has to pay. 0 for at once.
    pub terms: u32,
    /// How clients can pay, in the tuner's own words.
    pub how_to_pay: String,
    /// Like USD. Empty for that of the region.
    pub currency: String,
    /// The tuner's name on Venmo, as they typed it (pay.rs), and whether it is a business profile there.
    pub venmo: String,
    pub venmo_business: bool,
    /// The tips a client is offered, in percent. None are asked for while it is empty.
    pub tips: Vec<u32>,
    /// The price a tuning's invoice starts with. The first one on the list while it is empty.
    pub usual: String,
    pub changed: f64,
}
impl Default for Shop {
    fn default() -> Self {
        Shop {
            every: 12,
            name: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            tax_number: String::new(),
            tax: String::new(),
            tax_rate: 0,
            terms: 30,
            how_to_pay: String::new(),
            currency: String::new(),
            venmo: String::new(),
            venmo_business: false,
            tips: Vec::new(),
            usual: String::new(),
            changed: 0.0,
        }
    }
}
pub const MAIN: &str = "main";

/// Something the tuner charges for. Amounts of money are whole numbers of the currency's smallest coin (money.rs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Price {
    pub name: String,
    pub amount: i64,
    pub taxed: bool,
    pub changed: f64,
}
impl Default for Price {
    fn default() -> Self {
        Price { name: String::new(), amount: 0, taxed: true, changed: 0.0 }
    }
}

/// An invoice. The tax and the currency are those of the day it was made, whatever is changed later.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Invoice {
    pub number: String,
    pub client: String,
    pub piano: String,
    pub visit: String,
    pub on: Option<Day>,
    pub due: Option<Day>,
    pub lines: Vec<Line>,
    pub note: String,
    pub tax: String,
    pub tax_rate: u32,
    pub currency: String,
    /// When it was handed over last, and to whom: a client's address may change, or they may be deleted.
    pub sent: f64,
    pub to: String,
    pub to_address: String,
    /// What it came to when it was handed over last, to tell when that is no longer so. None on those from before this was kept.
    pub sent_total: Option<i64>,
    /// When the client was last asked for the money.
    pub reminded: f64,
    /// When it was cancelled, or 0. It keeps its number, and nobody owes anything for it.
    pub cancelled: f64,
    /// The parts it is paid in, one after the other (plans.rs). `due` is the day of the last one then. All at once while it is empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub plan: Vec<Part>,
    /// The repeating invoice it was made from.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub repeat: String,
    pub changed: f64,
}
/// One part of a payment plan. The last one is whatever the others leave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Part {
    pub amount: i64,
    /// So much of the whole in thousandths of a percent, or `amount` as it stands when it is 0.
    #[serde(skip_serializing_if = "is_none")]
    pub rate: u32,
    pub due: Option<Day>,
}

/// What some work would cost. It looks like an invoice, and becomes one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Estimate {
    pub page: Invoice,
    /// The last day it holds.
    pub until: Option<Day>,
    /// When the client said yes or no, as the tuner noted it.
    pub accepted: f64,
    pub declined: f64,
    /// The invoice it became.
    pub invoice: String,
    pub changed: f64,
}

/// An invoice that is made again and again. Nothing is made by itself: it waits on its day until someone taps it (repeats.rs).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Repeat {
    /// Its day is the one that all others are counted from, so that the 31st stays the end of a month.
    pub page: Invoice,
    /// One of `EVERY` (repeats.rs). A newer app may know others.
    pub every: String,
    pub next: Option<Day>,
    /// None is made after this day.
    pub until: Option<Day>,
    /// When it was stopped, or 0.
    pub stopped: f64,
    pub changed: f64,
}
/// One thing on an invoice. `amount` is what it comes to, so that an app that knows nothing of the rest adds up the same.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Line {
    pub text: String,
    pub amount: i64,
    pub taxed: bool,
    /// How many, in hundredths, and what one costs. 0 on a line with an amount and no more.
    #[serde(skip_serializing_if = "is_none")]
    pub count: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub each: i64,
    /// Takes something off all the other lines: this much of them in thousandths of a percent, or `amount` as it stands when it is 0.
    #[serde(skip_serializing_if = "is_false")]
    pub off: bool,
    #[serde(skip_serializing_if = "is_none")]
    pub rate: u32,
}

/// Money that came in for an invoice. Each is a record of its own, so that two noted on two devices both count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Payment {
    pub invoice: String,
    /// What it pays of the invoice. Below 0 when it was given back.
    pub amount: i64,
    pub on: Option<Day>,
    /// One of `WAYS` (pay.rs), or empty when nobody knows any more. A newer app may know others.
    pub how: String,
    /// What came on top of it for the tuner.
    #[serde(skip_serializing_if = "is_zero")]
    pub tip: i64,
    /// What whoever carried the money kept of it.
    #[serde(skip_serializing_if = "is_zero")]
    pub fee: i64,
    /// Money given back, of this payment. The client doesn't owe it again.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub back_of: String,
    /// The number of a check, or why money was given back.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// When it was noted.
    pub at: f64,
    pub changed: f64,
}

/// Something that was done, for the activity list. Visits and tunings aren't here: they say so themselves.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    pub at: f64,
    /// One of the words in activity.rs. A newer app may know others.
    pub what: String,
    pub client: String,
    pub piano: String,
    pub visit: String,
    /// The money it was about, if any.
    #[serde(skip_serializing_if = "is_zero")]
    pub amount: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub currency: String,
    /// The records that a list of earlier work made, to take them out again: the keys of its clients, pianos and visits (past.rs).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub made: Vec<String>,
    pub changed: f64,
}
fn is_zero(amount: &i64) -> bool {
    *amount == 0
}
fn is_none(count: &u32) -> bool {
    *count == 0
}
fn is_false(yes: &bool) -> bool {
    !yes
}

/// One kind of record.
pub trait Thing: Clone + Default + PartialEq + Serialize + DeserializeOwned {
    const KIND: &'static str;
    fn all(books: &Books) -> &BTreeMap<String, Self>;
    fn all_mut(books: &mut Books) -> &mut BTreeMap<String, Self>;
    fn changed(&mut self) -> &mut f64;
}

macro_rules! books {
    ($($field:ident: $thing:ident = $kind:literal),+ $(,)?) => {
        #[derive(Default)]
        pub struct Books {
            $(pub $field: BTreeMap<String, $thing>,)+
            /// Goes up with every change.
            pub revision: u64,
        }
        $(impl Thing for $thing {
            const KIND: &'static str = $kind;
            fn all(books: &Books) -> &BTreeMap<String, Self> {
                &books.$field
            }
            fn all_mut(books: &mut Books) -> &mut BTreeMap<String, Self> {
                &mut books.$field
            }
            fn changed(&mut self) -> &mut f64 {
                &mut self.changed
            }
        })+
        impl Books {
            pub fn has(kind: &str) -> bool {
                [$($kind),+].contains(&kind)
            }
            /// Takes in a record, or lets go of the one that was there when this one is deleted.
            pub fn take_in(&mut self, kind: &str, id: &str, text: &str) {
                self.revision += 1;
                match kind {
                    $($kind => {
                        self.$field.remove(id);
                        self.$field.extend(crate::store::read_record(text).map(|t| (id.to_owned(), t)));
                    })+
                    _ => {}
                }
            }
            /// A record as it is saved.
            pub fn text(&self, kind: &str, id: &str) -> Option<String> {
                match kind {
                    $($kind => self.$field.get(id).map(|t| crate::store::write_book(kind, t)),)+
                    _ => None,
                }
            }
        }
    };
}
books! {
    clients: Client = "client",
    cards: Card = "card",
    services: Service = "service",
    inspections: Inspection = "inspection",
    photos: Photo = "photo",
    shops: Shop = "shop",
    prices: Price = "price",
    invoices: Invoice = "invoice",
    estimates: Estimate = "estimate",
    repeats: Repeat = "repeat",
    payments: Payment = "payment",
    entries: Entry = "entry",
}
impl Books {
    /// Every page of work: invoices, estimates and those that repeat.
    pub fn pages(&self) -> impl Iterator<Item = &Invoice> {
        self.invoices.values().chain(self.estimates.values().map(|e| &e.page)).chain(self.repeats.values().map(|r| &r.page))
    }
    /// Nothing was written down for a visit.
    pub fn is_untouched(&self, visit: &str) -> bool {
        self.services.get(visit).is_none_or(|s| Service { changed: 0.0, ..s.clone() } == Service::default())
            && self.inspections.get(visit).is_none_or(|i| i.parts.is_empty())
            && !self.photos.values().any(|p| p.visit == visit)
            && !self.pages().any(|i| i.visit == visit)
    }
    pub fn shop(&self) -> Shop {
        self.shops.get(MAIN).cloned().unwrap_or_default()
    }
}
