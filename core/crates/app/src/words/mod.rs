//! Everything the app says, in the person's language, and how numbers, keys, dates and times are written in it. Every app shows
//! these words as they are.
//!
//! The texts are in `words/`, one folder for each language, and nowhere else. `say` has a function for each. What it gives is a
//! `Say`: which text, and what goes in it. Only `Words` turns that into words, when they are shown, so that all of it changes at
//! once with the language. What is saved, sent or exported never goes through here, but for the names of pianos the app makes itself.

mod generated;

pub use generated::say;
use generated::{LANGUAGES, SHOWN};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::types::FluentNumberOptions;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_syntax::ast::Entry;
use icu_calendar::{Date, Gregorian};
use icu_datetime::fieldsets::{M, MD, T, YMD};
use icu_datetime::input::Time;
use icu_datetime::preferences::HourCycle;
use icu_datetime::{DateTimeFormatterPreferences, FixedCalendarDateTimeFormatter, NoCalendarFormatter};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_decimal::options::{DecimalFormatterOptions, GroupingStrategy};
use icu_list::ListFormatter;
use icu_list::options::{ListFormatterOptions, ListLength};
use icu_locale_core::Locale;
use intl_memoizer::concurrent::IntlLangMemoizer;
use serde::Deserialize;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Language {
    pub tag: Cow<'static, str>,
    /// What it calls itself.
    pub name: Cow<'static, str>,
    /// Made up to try the app with, and offered to nobody else.
    #[serde(default)]
    pub test: bool,
    pub right_to_left: bool,
    texts: Cow<'static, str>,
}
impl Language {
    /// The names of its texts, or None when they can't all be read.
    fn names(&self) -> Option<HashSet<String>> {
        self.tag.parse::<unic_langid::LanguageIdentifier>().ok()?;
        let file = FluentResource::try_new(self.texts.to_string()).ok()?;
        let mut names = HashSet::new();
        let once = file.entries().all(|e| match e {
            Entry::Message(m) => names.insert(m.id.name.to_owned()),
            Entry::Term(t) => names.insert(format!("-{}", t.id.name)),
            _ => true,
        });
        once.then_some(names)
    }
}

/// Every language there is, English first, and the names of the texts that screens and apps show as they are, each with what an app
/// fills in.
#[derive(Deserialize)]
pub struct Library {
    pub languages: Vec<Arc<Language>>,
    shown: Vec<(Cow<'static, str>, Vec<Cow<'static, str>>)>,
}
impl Library {
    /// What the app came with.
    pub fn built_in() -> Library {
        let shown = SHOWN.iter().map(|(id, given)| ((*id).into(), given.iter().map(|g| (*g).into()).collect())).collect();
        Library { languages: LANGUAGES.iter().cloned().map(Arc::new).collect(), shown }
    }
    /// Whether all of it can be read, and nothing is missing that the code asks for.
    pub fn is_whole(&self) -> bool {
        let english = LANGUAGES[0].names().unwrap_or_default();
        let theirs: Option<Vec<_>> = self.languages.iter().map(|l| l.names()).collect();
        let Some([first, ..]) = theirs.as_deref() else { return false };
        // names of screens' own texts come and go with the screens
        let own = |name: &String| SHOWN.iter().any(|s| s.0.split('.').next() == Some(name) && !name.starts_with("app-"));
        self.languages[0].tag == "en" && english.iter().all(|name| first.contains(name) || own(name)) && self.shown.iter().all(|s| first.contains(s.0.split('.').next().unwrap_or("")))
    }
}

/// Something to say, in no language yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Say {
    #[default]
    Nothing,
    /// One of the texts, with what it needs.
    Message(&'static str, Vec<(&'static str, Say)>),
    /// Words that aren't ours, like the name of a piano.
    Text(String),
    /// Which of the forms of a text is meant. Never shown.
    Word(&'static str),
    /// A key, 1 to 88.
    Key(u8),
    /// The same without its octave.
    Note(u8),
    Count(usize),
    Number(Number),
    /// A number with a mark between its thousands: `1,234.50`.
    Amount(Number),
    /// `Dec`, in milliseconds since 1970 like the others.
    Month(f64),
    /// `A4, C5 and D5`.
    List(Vec<Say>),
    /// `A4, C5, D5`.
    Series(Vec<Say>),
    /// `Dec 26`. This and the next are milliseconds since 1970.
    Day(f64),
    /// `Dec 26, 2026`.
    Date(f64),
    /// `2:14 PM` or `14:14`.
    Time(f64),
    /// `2:14:08`, for things that happened moments ago.
    TimeToSecond(f64),
}
impl Say {
    pub fn is_nothing(&self) -> bool {
        *self == Say::Nothing
    }
}

/// A number and how to round it. Digits and marks are the language's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    value: f64,
    places: usize,
    /// Digits before the mark at least, as in the seconds of 4:05.
    least: usize,
    signed: bool,
}
/// `4.0`, `440.36`.
pub fn number(value: f64, places: usize) -> Number {
    Number { value, places, least: 1, signed: false }
}
/// `+1.2`, `−6.8`, `0.0`.
pub fn signed(value: f64, places: usize) -> Number {
    let is_zero = value.abs() < 0.5 * 10f64.powi(-(places as i32));
    Number { value: if is_zero { value.abs() } else { value }, places, least: 1, signed: !is_zero }
}
/// `+1.2`: a distance in cents, always to a tenth.
pub fn cents(value: f64) -> Number {
    signed(value, 1)
}
/// As many places as it has: `0.5`, `20`.
pub fn exactly(value: f64) -> Number {
    number(value, format!("{value}").split_once('.').map_or(0, |p| p.1.len()))
}
fn two_digits(value: i64) -> Number {
    Number { least: 2, ..number(value as f64, 0) }
}

/// `+1.2 cents`.
pub fn cents_long(value: f64) -> Say {
    say::cents(cents(value))
}
/// `± 0.08 cents`, with a second digit only where it says something.
pub fn give_or_take(sigma: f64) -> Say {
    say::give_or_take(number(sigma, if sigma < 0.095 { 2 } else { 1 }))
}
/// `1.4/s`.
pub fn beats(rate: f64) -> Say {
    say::beats(number(rate, 1))
}
/// `0.4 a second`, or `no beat`.
pub fn beats_long(rate: f64) -> Say {
    if rate < 0.05 { say::beats_none() } else { say::beats_long(number(rate, 1)) }
}
pub fn seconds(s: f64) -> Say {
    say::seconds(number(s, 1))
}
/// `4:10`.
pub fn clock(ms: f64) -> Say {
    let s = (ms / 1000.0).round().max(0.0) as i64;
    say::clock(number((s / 60) as f64, 0), two_digits(s % 60))
}
/// `45 s`, `2 min 05 s`.
pub fn how_long(s: f64) -> Say {
    let s = s.round() as i64;
    if s >= 60 { say::minutes_and_seconds(number((s / 60) as f64, 0), two_digits(s % 60)) } else { say::seconds(number(s as f64, 0)) }
}
/// `12.0 cents flat`.
pub fn flat_or_sharp(cents: f64) -> Say {
    say::flat_or_sharp(number(cents.abs(), 1), way(cents, 0.05))
}
/// Which side of its place something lies on, nearer than `least` counting as neither.
pub fn way(cents: f64, least: f64) -> &'static str {
    match cents {
        c if c.abs() < least => "level",
        c if c < 0.0 => "flat",
        _ => "sharp",
    }
}
/// `A0 to B2`, or one key.
pub fn key_range(from: u8, to: u8) -> Say {
    if from == to { Say::Key(from) } else { say::key_range(from, to) }
}
/// `A0 to B2, D♯3`: keys in runs.
pub fn runs(keys: &[u8]) -> Vec<Say> {
    let mut out = Vec::new();
    for run in keys.chunk_by(|a, b| *b == a + 1) {
        match run {
            [from, _, .., to] => out.push(say::key_range(*from, *to)),
            few => out.extend(few.iter().map(|k| Say::Key(*k))),
        }
    }
    out
}

/// How keys are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyNames {
    /// C D E F G A B.
    Letters,
    /// C D E F G A H.
    German,
    /// Do re mi, as the language writes them.
    Syllables,
}
impl KeyNames {
    pub const ALL: [KeyNames; 3] = [KeyNames::Letters, KeyNames::German, KeyNames::Syllables];
    pub fn id(self) -> &'static str {
        match self {
            KeyNames::Letters => "letters",
            KeyNames::German => "german",
            KeyNames::Syllables => "syllables",
        }
    }
    pub fn from_id(id: &str) -> Option<KeyNames> {
        KeyNames::ALL.into_iter().find(|n| n.id() == id)
    }
}
/// The seven white keys from C.
const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
const SYLLABLES: [&str; 7] = ["syllable-c", "syllable-d", "syllable-e", "syllable-f", "syllable-g", "syllable-a", "syllable-b"];
/// For each of the twelve keys from C, which white key it is named after, and whether it is that one's sharp.
const KEYS: [(usize, bool); 12] = [(0, false), (0, true), (1, false), (1, true), (2, false), (3, false), (3, true), (4, false), (4, true), (5, false), (5, true), (6, false)];

/// The name of a key that a text writes as `KEY("F♯4")`, or of a note without its octave.
fn named(key: &str, names: &[String; 7], more: i32, digits: &[String; 11]) -> String {
    let mut rest = key.chars();
    let white = rest.next().and_then(|c| LETTERS.iter().position(|l| l.starts_with(c)));
    let Some(white) = white else { return String::new() };
    let octave = rest.clone().last().and_then(|c| c.to_digit(10));
    let sharp = if key.contains('♯') { "♯" } else { "" };
    let octave = octave.and_then(|o| digits.get((o as i32 + more + 1) as usize)).map_or("", String::as_str);
    format!("{}{sharp}{octave}", names[white])
}

/// What the device and the person chose. Empty where the choice is the device's or the language's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub language: String,
    pub key_names: String,
    /// What the device asks for, best first.
    pub device: Vec<String>,
    /// Minutes the local clock is ahead of UTC.
    pub minutes_from_utc: i32,
    pub clock_24_hours: bool,
}
impl Choice {
    /// Every language the person can pick. Those for tests are there when the device asks for one.
    fn languages<'a>(&self, all: &'a Library) -> impl Iterator<Item = &'a Arc<Language>> + use<'a> {
        let testing = self.device.iter().any(|d| all.languages.iter().any(|l| l.test && l.tag.eq_ignore_ascii_case(d)));
        all.languages.iter().filter(move |l| testing || !l.test)
    }
    /// The first language asked for that there is, or English.
    fn language(&self, all: &Library) -> Arc<Language> {
        std::iter::once(&self.language).chain(&self.device).find_map(|asked| self.find(all, asked)).unwrap_or(&all.languages[0]).clone()
    }
    /// Whose rules numbers and dates follow: Spanish has 1,5 in Spain and 1.5 in Mexico, with the same texts. It is the region the device
    /// names beside the language, or else the one it is in. English is written one way.
    fn rules(&self, language: &Language) -> String {
        let tag = &*language.tag;
        if tag == "en" || tag.contains('-') {
            return tag.to_owned();
        }
        let same = self.device.iter().filter(|d| d.split(['-', '_']).next().is_some_and(|first| first.eq_ignore_ascii_case(tag)));
        same.chain(&self.device).find_map(|d| region(d)).map_or(tag.to_owned(), |r| format!("{tag}-{r}"))
    }
    /// `pt-BR` itself, else `pt`, else any other Portuguese.
    fn find<'a>(&self, all: &'a Library, asked: &str) -> Option<&'a Arc<Language>> {
        let same = |tag: &str| self.languages(all).find(|l| l.tag.eq_ignore_ascii_case(tag));
        let mut tag = asked;
        loop {
            if tag.is_empty() {
                return None;
            }
            if let Some(l) = same(tag) {
                return Some(l);
            }
            match tag.rfind('-') {
                Some(at) => tag = &tag[..at],
                None => return self.languages(all).find(|l| !l.test && l.tag.split('-').next().is_some_and(|first| first.eq_ignore_ascii_case(tag))),
            }
        }
    }
}

/// The part of a language that says where: US, or 419 for all of Latin America.
pub fn region(tag: &str) -> Option<String> {
    let is_one = |p: &&str| p.len() == 2 || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()));
    tag.split(['-', '_']).skip(1).find(is_one).map(str::to_uppercase)
}

/// Writes numbers by the rules of one language.
struct Digits {
    plain: DecimalFormatter,
    grouped: DecimalFormatter,
}
impl Digits {
    fn new(tag: &str) -> Digits {
        let make = |grouping| {
            let mut options = DecimalFormatterOptions::default();
            options.grouping_strategy = Some(grouping);
            DecimalFormatter::try_new(locale(tag).into(), options).expect("rules for every language")
        };
        Digits { plain: make(GroupingStrategy::Never), grouped: make(GroupingStrategy::Auto) }
    }
    /// The octaves from −1 to 9.
    fn octaves(&self) -> [String; 11] {
        std::array::from_fn(|i| self.write(number(i as f64 - 1.0, 0), false))
    }
    fn write(&self, n: Number, grouped: bool) -> String {
        if !n.value.is_finite() {
            return String::new();
        }
        let rounded = format!("{:.*}", n.places, n.value);
        let mut d: Decimal = rounded.parse().expect("a number");
        if d.absolute.is_zero() {
            d.apply_sign_display(icu_decimal::input::SignDisplay::Never); // no −0.0
        }
        d.absolute.pad_start(n.least as i16);
        if n.signed && n.value > 0.0 {
            d.apply_sign_display(icu_decimal::input::SignDisplay::ExceptZero);
        }
        let text = if grouped { &self.grouped } else { &self.plain }.format(&d).to_string();
        // a hyphen is too short beside a plus, and a line may break after it
        text.replace('-', "\u{2212}")
    }
}
impl intl_memoizer::Memoizable for Digits {
    type Args = ();
    type Error = ();
    fn construct(language: unic_langid::LanguageIdentifier, (): ()) -> Result<Digits, ()> {
        Ok(Digits::new(&language.to_string()))
    }
}
/// Fluent has no option for a plus, so ours travels where it keeps the currency, which we never have.
const PLUS: &str = "+";
fn fluent_number(n: Number, grouped: bool) -> FluentValue<'static> {
    let options = FluentNumberOptions { use_grouping: grouped, minimum_integer_digits: Some(n.least), minimum_fraction_digits: Some(n.places), currency: n.signed.then(|| PLUS.to_owned()), ..FluentNumberOptions::default() };
    // rounded here, so that 1.04 counts as "1.0" where a language asks which form of a word belongs to it
    let value = format!("{:.*}", n.places, n.value).parse().unwrap_or(n.value);
    FluentValue::Number(fluent_bundle::types::FluentNumber::new(value, options))
}
/// How Fluent writes a number inside a text.
fn write_number(value: &FluentValue, rules: &IntlLangMemoizer) -> Option<String> {
    let FluentValue::Number(n) = value else { return None };
    let o = &n.options;
    let number = Number { value: n.value, places: o.minimum_fraction_digits.unwrap_or(0), least: o.minimum_integer_digits.unwrap_or(1), signed: o.currency.as_deref() == Some(PLUS) };
    rules.with_try_get::<Digits, _, _>((), |d| d.write(number, o.use_grouping)).ok()
}

fn locale(tag: &str) -> Locale {
    tag.parse().unwrap_or(Locale::UNKNOWN)
}
type Texts = FluentBundle<FluentResource>;
/// Its texts, with numbers written by the rules of a tag.
fn read(l: &Language, rules: &str) -> Texts {
    let mut texts = FluentBundle::new_concurrent(vec![rules.parse().or_else(|_| l.tag.parse()).expect("a language")]);
    // Marks around what goes into a text keep a key or a number in one piece where words run the other way.
    texts.set_use_isolating(l.right_to_left);
    texts.set_formatter(Some(write_number));
    texts.add_builtins().expect("only once");
    let file = FluentResource::try_new(l.texts.to_string()).unwrap_or_else(|(some, _)| some);
    texts.add_resource(file).expect("no text twice");
    texts
}
/// Takes the marks off numbers without a sign. They need none, and with them 3:51 would read 51:3.
fn bare_numbers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\u{2068}') {
        let inside = &rest[at + '\u{2068}'.len_utf8()..];
        let is_number = |s: &str| s.starts_with(char::is_numeric) && s.chars().all(|c| c.is_numeric() || matches!(c, '.' | ',' | '\u{66b}' | '\u{66c}'));
        out += &rest[..at];
        match inside.split_once('\u{2069}') {
            Some((number, after)) if is_number(number) => {
                out += number;
                rest = after;
            }
            _ => {
                out.push('\u{2068}');
                rest = inside;
            }
        }
    }
    out + rest
}
/// Texts that run from right to left, whatever is around them.
fn runs_right_to_left(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}'))
}

/// The person's language.
pub struct Words {
    choice: Choice,
    pub language: Arc<Language>,
    library: Arc<Library>,
    texts: Texts,
    /// For what isn't translated yet.
    english: Option<Texts>,
    digits: Digits,
    list: ListFormatter,
    series: ListFormatter,
    month: FixedCalendarDateTimeFormatter<Gregorian, M>,
    day: FixedCalendarDateTimeFormatter<Gregorian, MD>,
    date: FixedCalendarDateTimeFormatter<Gregorian, YMD>,
    time: NoCalendarFormatter<T>,
    time_to_second: NoCalendarFormatter<T>,
    /// The seven white keys from C, and what is added to the number of an octave.
    names: [String; 7],
    octave: i32,
}
impl Words {
    pub fn new(choice: Choice, library: Arc<Library>) -> Words {
        let language = choice.language(&library);
        let rules = choice.rules(&language);
        let of = || locale(&rules);
        let clock = |hours| {
            let mut wants: DateTimeFormatterPreferences = of().into();
            wants.hour_cycle = Some(hours);
            wants
        };
        let hours = if choice.clock_24_hours { HourCycle::H23 } else { HourCycle::H12 };
        // English here has no comma before "and"
        let lists = || locale(if language.tag == "en" { "en-GB" } else { &language.tag });
        let short = ListFormatterOptions::default().with_length(ListLength::Wide);
        let mut words = Words {
            texts: read(&language, &rules),
            english: (language.tag != "en").then(|| read(&library.languages[0], "en")),
            digits: Digits::new(&rules),
            list: ListFormatter::try_new_and(lists().into(), short).expect("rules for every language"),
            series: ListFormatter::try_new_unit(lists().into(), short).expect("rules for every language"),
            month: FixedCalendarDateTimeFormatter::try_new(of().into(), M::medium()).expect("rules for every language"),
            day: FixedCalendarDateTimeFormatter::try_new(of().into(), MD::medium()).expect("rules for every language"),
            date: FixedCalendarDateTimeFormatter::try_new(of().into(), YMD::medium()).expect("rules for every language"),
            time: NoCalendarFormatter::try_new(clock(hours), T::hm()).expect("rules for every language"),
            time_to_second: NoCalendarFormatter::try_new(clock(HourCycle::H23), T::hms()).expect("rules for every language"),
            names: LETTERS.map(str::to_owned),
            octave: 0,
            choice,
            language,
            library,
        };
        match KeyNames::from_id(&words.choice.key_names).unwrap_or(words.usual_names()) {
            KeyNames::Letters => {}
            KeyNames::German => words.names[6] = "H".into(),
            KeyNames::Syllables => {
                words.names = SYLLABLES.map(|id| words.message(id, &[]));
                words.octave = words.message("syllable-middle-octave", &[]).trim().parse::<i32>().map_or(0, |n| n - 4);
            }
        }
        let (names, octave, digits) = (words.names.clone(), words.octave, words.digits.octaves());
        for texts in std::iter::once(&mut words.texts).chain(&mut words.english) {
            let names = names.clone();
            let digits = digits.clone();
            texts.add_function("KEY", move |given, _| match given.first() {
                Some(FluentValue::String(key)) => named(key, &names, octave, &digits).into(),
                _ => FluentValue::Error,
            }).expect("only once");
        }
        words
    }
    /// What the language calls keys itself.
    fn usual_names(&self) -> KeyNames {
        KeyNames::from_id(self.message("key-names", &[]).trim()).unwrap_or(KeyNames::Letters)
    }
    /// Whether these are still the ones for this choice.
    pub fn are_for(&self, choice: &Choice, library: &Arc<Library>) -> bool {
        self.choice == *choice && Arc::ptr_eq(&self.library, library)
    }
    /// Every language the person can pick.
    pub fn languages(&self) -> impl Iterator<Item = &Arc<Language>> {
        self.choice.languages(&self.library)
    }

    pub fn say(&self, what: &Say) -> String {
        match what {
            Say::Nothing => String::new(),
            Say::Message(id, args) => self.message(id, args),
            Say::Text(t) if runs_right_to_left(t) != self.language.right_to_left => format!("\u{2068}{t}\u{2069}"),
            Say::Text(t) => t.clone(),
            Say::Word(w) => (*w).to_owned(),
            Say::Key(n) => self.left_to_right(self.key(*n)),
            Say::Note(n) => {
                let (letter, sharp, _) = self.key_parts(*n);
                self.left_to_right(letter + &sharp)
            }
            Say::Count(n) => self.left_to_right(self.digits.write(number(*n as f64, 0), true)),
            Say::Number(n) => self.left_to_right(self.digits.write(*n, false)),
            Say::Amount(n) => self.left_to_right(self.digits.write(*n, true)),
            Say::Month(ms) => self.month.format(&self.local(*ms).0).to_string(),
            Say::List(all) => self.list.format(all.iter().map(|s| self.say(s))).to_string(),
            Say::Series(all) => self.series.format(all.iter().map(|s| self.say(s))).to_string(),
            Say::Day(ms) => self.day.format(&self.local(*ms).0).to_string(),
            Say::Date(ms) => self.date.format(&self.local(*ms).0).to_string(),
            Say::Time(ms) => self.hours(self.time.format(&self.local(*ms).1).to_string()),
            Say::TimeToSecond(ms) => {
                let mut time = self.local(*ms).1;
                if !self.choice.clock_24_hours {
                    // moments ago, so it needs no AM or PM
                    let twelve = (time.hour.number() + 11) % 12 + 1;
                    time.hour = twelve.try_into().unwrap_or(time.hour);
                }
                self.hours(self.time_to_second.format(&time).to_string())
            }
        }
    }
    /// Keeps the sign before its number and the octave after its key.
    fn left_to_right(&self, text: String) -> String {
        if self.language.right_to_left && !text.is_empty() { format!("\u{2066}{text}\u{2069}") } else { text }
    }
    /// English writes 9:05 also where the clock has 24 hours, and an ordinary space before PM.
    fn hours(&self, time: String) -> String {
        if self.language.tag != "en" {
            return time;
        }
        time.strip_prefix('0').unwrap_or(&time).replace('\u{202f}', " ")
    }
    fn message(&self, id: &str, args: &[(&str, Say)]) -> String {
        let (name, attribute) = id.split_once('.').map_or((id, None), |(n, a)| (n, Some(a)));
        let given: FluentArgs = args.iter().map(|(k, v)| (*k, self.value(v))).collect();
        for texts in std::iter::once(&self.texts).chain(&self.english) {
            let pattern = texts.get_message(name).and_then(|m| match attribute {
                Some(a) => Some(m.get_attribute(a)?.value()),
                None => m.value(),
            });
            if let Some(pattern) = pattern {
                let text = texts.format_pattern(pattern, Some(&given), &mut Vec::new()).into_owned();
                return if self.language.right_to_left { bare_numbers(&text) } else { text };
            }
        }
        debug_assert!(false, "no text {id}");
        String::new()
    }
    fn value(&self, s: &Say) -> FluentValue<'static> {
        match s {
            Say::Number(n) => fluent_number(*n, false),
            Say::Count(n) => fluent_number(number(*n as f64, 0), true),
            other => FluentValue::from(self.say(other)),
        }
    }
    /// The name of a key, 1 to 88: `A4`.
    pub fn key(&self, n: u8) -> String {
        let (letter, sharp, octave) = self.key_parts(n);
        letter + &sharp + &octave
    }
    /// Letter, accidental and octave of a key.
    pub fn key_parts(&self, n: u8) -> (String, String, String) {
        if !(1..=88).contains(&n) {
            return Default::default();
        }
        // key 4 is C1
        let from_c0 = usize::from(n) + 8;
        let (white, is_sharp) = KEYS[from_c0 % 12];
        let octave = (from_c0 / 12) as i32 + self.octave;
        (self.names[white].clone(), if is_sharp { "♯".into() } else { String::new() }, self.digits.write(number(f64::from(octave), 0), false))
    }
    /// What a choice of key names is called: `C D E F G A H`.
    pub fn key_names(&self, names: KeyNames) -> String {
        let mut all = LETTERS.map(str::to_owned);
        match names {
            KeyNames::Letters => {}
            KeyNames::German => all[6] = "H".into(),
            KeyNames::Syllables => all = SYLLABLES.map(|id| self.message(id, &[])),
        }
        let [c, d, e, f, g, a, b] = &all;
        self.say(&say::key_names_row(c, d, e, f, g, a, b))
    }
    /// The texts that screens and apps show as they are, for the app to look up by name.
    pub fn shown(&self) -> Value {
        let all: serde_json::Map<String, Value> = self.library.shown.iter().map(|(id, given)| {
            // an app puts what it is given in place of `{graph}`
            let given: Vec<_> = given.iter().map(|g| (&**g, Say::Text(format!("{{{g}}}")))).collect();
            (id.to_string(), self.message(id, &given).into())
        }).collect();
        json!({ "language": self.language.tag, "rules": self.choice.rules(&self.language), "rightToLeft": self.language.right_to_left, "texts": all })
    }

    fn local(&self, ms: f64) -> (Date<Gregorian>, Time) {
        let (year, month, day, minutes) = parts(ms, self.choice.minutes_from_utc);
        let second = (ms / 1000.0).floor().rem_euclid(60.0) as u8;
        let date = Date::try_new_gregorian(year as i32, month as u8 + 1, day as u8).expect("a day there is");
        (date, Time::try_new((minutes / 60) as u8, (minutes % 60) as u8, second, 0).expect("a time there is"))
    }
}

/// Year, month from 0, day and minute of the day, on a clock this many minutes ahead of UTC.
pub fn parts(ms: f64, minutes_from_utc: i32) -> (i64, usize, i64, i64) {
    let minutes = (ms / 60_000.0).floor() as i64 + i64::from(minutes_from_utc);
    // days to a date, counting years from March so that leap days come last
    let z = minutes.div_euclid(1440) + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 2 } else { month - 10 };
    let year = year_of_era + era * 400 + i64::from(month < 2);
    (year, month as usize, day, minutes.rem_euclid(1440))
}
/// `2026-12-26-14-14`, for file names in any language.
pub fn stamp(ms: f64, minutes_from_utc: i32) -> String {
    let (year, month, day, minutes) = parts(ms, minutes_from_utc);
    format!("{year}-{:02}-{day:02}-{:02}-{:02}", month + 1, minutes / 60, minutes % 60)
}
/// The number of a key, 1 to 88.
pub fn n(key: openpianotuner_dsp::Key) -> u8 {
    key.number() as u8
}
