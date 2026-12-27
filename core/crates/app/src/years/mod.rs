//! The year a piano was built, from its maker and its serial number. The table is made in `piano-years/` and lies in the app, so that it
//! works with no connection. A year is never given alone: the table says how far off it may be and whether anything checks it.

use serde::Deserialize;
use std::sync::LazyLock;

static MAKERS: LazyLock<Vec<Maker>> = LazyLock::new(|| serde_json::from_str(include_str!("table.json")).expect("it is ours"));

#[derive(Deserialize)]
struct Maker {
    /// How its name may be written, each folded as `folded` does it.
    names: Vec<String>,
    /// A letter that isn't in the table means another count, so no year can be given.
    strict: bool,
    /// Letters that only name the model.
    model: Vec<String>,
    counts: Vec<Count>,
}
/// Makers number some pianos apart: another factory, grands, or pianos that a later owner of the name built.
#[derive(Deserialize)]
struct Count {
    kind: String,
    letters: String,
    /// The letters are often left out.
    optional: bool,
    rows: Vec<Row>,
}
/// From this number on: its date in years, how many years off that may be, and how it was checked. The last one only ends the count.
#[derive(Clone, Copy, Deserialize)]
struct Row(u64, f64, f64, u8);

/// What the table says about one count that has this number.
#[derive(Clone, Debug, PartialEq)]
pub struct Built {
    /// Which count, as words/ knows it, or "only" for a maker's usual one.
    pub kind: &'static str,
    pub year: i32,
    pub from: i32,
    pub to: i32,
    /// More than one source that don't copy each other cover it.
    pub sources: bool,
    /// Pianos whose year is known in another way were compared with it.
    pub pianos: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Nothing to look up yet.
    Nothing,
    NoMaker,
    /// The number has letters that aren't in the table.
    Letters,
    /// Below the first number in the table, which is from this year.
    Below(i32),
    /// Past the last one.
    Past(i32),
    /// Between two counts, or not a number at all.
    NoNumber,
    Built(Vec<Built>),
}

/// Looks up a serial number as it was typed. The maker can stand anywhere in `make`, like "Yamaha U1".
pub fn look_up(make: &str, serial: &str) -> Answer {
    if serial.trim().is_empty() || make.trim().is_empty() {
        return Answer::Nothing;
    }
    let Some(maker) = maker_in(make) else { return Answer::NoMaker };
    let Some(typed) = Typed::read(serial) else { return Answer::NoNumber };
    let own: Vec<&Count> = maker.counts.iter().filter(|c| !c.letters.is_empty() && c.letters == typed.letters).collect();
    let usual = || maker.counts.iter().filter(|c| c.letters.is_empty() || c.optional).collect::<Vec<_>>();
    if own.is_empty() {
        let fine = typed.letters.is_empty() || !maker.strict || maker.model.contains(&typed.letters);
        return if fine { in_counts(&usual(), typed.number) } else { Answer::Letters };
    }
    let found = in_counts(&own, typed.number);
    // A letter that stands apart can also be the model or the finish, not the factory.
    if typed.apart && !matches!(found, Answer::Built(_)) {
        let other = in_counts(&usual(), typed.number);
        if matches!(other, Answer::Built(_)) {
            return other;
        }
    }
    found
}

fn in_counts(counts: &[&'static Count], number: u64) -> Answer {
    let mut built: Vec<Built> = Vec::new();
    let mut doubts: Vec<f64> = Vec::new();
    for c in counts {
        let Some((row, next)) = c.rows.iter().zip(&c.rows[1..]).find(|(row, next)| (row.0..next.0).contains(&number)) else { continue };
        let date = row.1 + (number - row.0) as f64 / (next.0 - row.0) as f64 * (next.1 - row.1);
        let year = |date: f64| date.floor() as i32;
        let b = Built { kind: &c.kind, year: year(date), from: year(date - row.2), to: year(date + row.2), sources: row.3 & 2 != 0, pianos: row.3 & 1 != 0 };
        match built.iter().position(|other| other.kind == b.kind) {
            Some(i) if doubts[i] <= row.2 => {}
            Some(i) => (built[i], doubts[i]) = (b, row.2),
            None => {
                built.push(b);
                doubts.push(row.2);
            }
        }
    }
    if !built.is_empty() {
        built.sort_by_key(|b| b.year);
        return Answer::Built(built);
    }
    let first = counts.iter().map(|c| c.rows[0]).min_by_key(|r| r.0);
    let last = counts.iter().map(|c| c.rows[c.rows.len() - 1]).max_by_key(|r| r.0);
    match (first, last) {
        (Some(first), _) if number < first.0 => Answer::Below(first.1.floor() as i32),
        // The last date is the end of the last year, such as 2024.0 for a list that ends with 2023.
        (_, Some(last)) if number >= last.0 => Answer::Past((last.1 - 0.001).floor() as i32),
        _ => Answer::NoNumber,
    }
}

/// The maker whose name is in this text: the longest name, and of two as long the first.
fn maker_in(text: &str) -> Option<&'static Maker> {
    let words = folded(text);
    let mut best: Option<(usize, usize, &Maker)> = None;
    for maker in MAKERS.iter() {
        for name in &maker.names {
            let name: Vec<&str> = name.split(' ').collect();
            let Some(at) = words.windows(name.len()).position(|w| w.iter().eq(&name)) else { continue };
            if best.is_none_or(|(long, first, _)| (name.len(), first) > (long, at)) {
                best = Some((name.len(), at, maker));
            }
        }
    }
    best.map(|b| b.2)
}
/// The words of a name in small letters, without accents and without "and".
fn folded(text: &str) -> Vec<String> {
    let mut plain = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => plain.push('a'),
            'ç' | 'ć' | 'č' => plain.push('c'),
            'ď' | 'đ' => plain.push('d'),
            'è'..='ë' | 'ē' | 'ę' | 'ě' => plain.push('e'),
            'ì'..='ï' | 'ī' => plain.push('i'),
            'ł' | 'ľ' => plain.push('l'),
            'ñ' | 'ń' | 'ň' => plain.push('n'),
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => plain.push('o'),
            'ř' => plain.push('r'),
            'ś' | 'š' => plain.push('s'),
            'ť' => plain.push('t'),
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => plain.push('u'),
            'ý' | 'ÿ' => plain.push('y'),
            'ź' | 'ż' | 'ž' => plain.push('z'),
            'ß' => plain.push_str("ss"),
            'æ' => plain.push_str("ae"),
            'œ' => plain.push_str("oe"),
            // An accent that was typed as a character of its own.
            '\u{300}'..='\u{36f}' => {}
            c => plain.push(c),
        }
    }
    plain.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !["and", "et", "und", "y"].contains(w)).map(str::to_owned).collect()
}

/// A serial number as it stands on the piano: J 12 345 678, No. 45,210 or K123456.
struct Typed {
    letters: String,
    number: u64,
    /// There is room between the letters and the number.
    apart: bool,
}
impl Typed {
    fn read(text: &str) -> Option<Typed> {
        let text = text.to_uppercase();
        let start = text.find(|c: char| c.is_ascii_digit())?;
        let (before, rest) = text.split_at(start);
        let end = rest.rfind(|c: char| c.is_ascii_digit())? + 1;
        let groups: Vec<&str> = rest[..end].split(|c: char| !c.is_ascii_digit()).filter(|g| !g.is_empty()).collect();
        // Letters or an odd group in the middle make it another kind of number, such as a date or a part's.
        let in_groups = groups[0].len() <= 4 && groups[1..].iter().all(|g| g.len() == 3);
        if groups.len() > 1 && !in_groups || rest[..end].contains(char::is_alphabetic) {
            return None;
        }
        // "No.", "Nr", "Nº", "S/N", "Serial" and "Núm. de serie" say only that a number follows.
        let words = |part: &str| part.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        let told = ["NO", "NR", "N", "Nº", "NUM", "NÚM", "NUMBER", "NÚMERO", "NUMERO", "SERIAL", "SER", "SERIE", "DE", "SN"];
        let is_told = |w: &String| told.contains(&w.as_str());
        let mut letters = words(before);
        if letters.starts_with(&["S".into(), "N".into()]) {
            letters.drain(..2);
        }
        letters.retain(|w| !is_told(w));
        letters.extend(words(&rest[end..]));
        Some(Typed { letters: letters.concat(), number: groups.concat().parse().ok()?, apart: !before.ends_with(char::is_alphabetic) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(make: &str, serial: &str) -> Vec<(&'static str, i32)> {
        match look_up(make, serial) {
            Answer::Built(all) => all.iter().map(|b| (b.kind, b.year)).collect(),
            other => panic!("{make} {serial}: {other:?}"),
        }
    }

    /// Steinway gave no. 100,000 to the White House in 1903 and no. 500,000 in 1988.
    #[test]
    fn known_pianos_are_inside() {
        for (make, serial, year) in [("Steinway & Sons", "100,000", 1903), ("STEINWAY", "No. 500 000", 1988)] {
            let Answer::Built(all) = look_up(make, serial) else { panic!("{serial}") };
            assert!((all[0].from..=all[0].to).contains(&year), "{serial}: {all:?}");
        }
    }
    #[test]
    fn letters_choose_the_factory() {
        assert_eq!(kinds("Yamaha U1", "J 30500000")[0].0, "indonesia");
        assert_eq!(kinds("Yamaha U1", "T123456")[0].0, "usa");
        assert_eq!(kinds("Yamaha U1", "3500000")[0].0, "japan");
        // A model letter that stands apart isn't Hangzhou's H.
        assert_eq!(kinds("Yamaha U3", "H 3500000"), kinds("Yamaha U3", "3500000"));
        assert_eq!(look_up("Samick", "IJABG0123"), Answer::Letters);
        assert_eq!(kinds("Kemble", "K150000"), kinds("Kemble", "150000"));
    }
    #[test]
    fn one_number_can_mean_several_years() {
        assert_eq!(kinds("Broadwood", "5000").len(), 5);
        assert_eq!(kinds("Baldwin", "L 123456").len(), 2);
    }
    #[test]
    fn makers_are_found_as_people_write_them() {
        for (one, other) in [("BLÜTHNER", "Julius Bluthner"), ("Mason and Hamlin A", "Mason & Hamlin"), ("K. Kawai KG-2", "Shigeru Kawai"), ("J.&C. Fischer", "Fischer")] {
            assert_eq!(kinds(one, "50000"), kinds(other, "50000"), "{one}");
        }
        assert_eq!(look_up("Boston, designed by Steinway", "100"), look_up("Boston", "100"));
        assert_eq!(look_up("Somebody", "1234"), Answer::NoMaker);
    }
    #[test]
    fn no_year_beyond_the_table() {
        assert!(matches!(look_up("Petrof", "9999999"), Answer::Past(_)));
        assert!(matches!(look_up("Steinway", "12"), Answer::Below(_)));
        assert_eq!(look_up("Yamaha", "12-1999"), Answer::NoNumber);
        assert_eq!(look_up("Yamaha", " "), Answer::Nothing);
    }
}
