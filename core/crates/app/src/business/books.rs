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
    pub changed: f64,
}
impl Default for Shop {
    fn default() -> Self {
        Shop { every: 12, changed: 0.0 }
    }
}
pub const MAIN: &str = "main";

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
    pub changed: f64,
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
                    $($kind => self.$field.get(id).map(crate::store::write_book),)+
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
    entries: Entry = "entry",
}
impl Books {
    /// Nothing was written down for a visit.
    pub fn is_untouched(&self, visit: &str) -> bool {
        self.services.get(visit).is_none_or(|s| Service { changed: 0.0, ..s.clone() } == Service::default())
            && self.inspections.get(visit).is_none_or(|i| i.parts.is_empty())
            && !self.photos.values().any(|p| p.visit == visit)
    }
    pub fn shop(&self) -> Shop {
        self.shops.get(MAIN).cloned().unwrap_or_default()
    }
}
