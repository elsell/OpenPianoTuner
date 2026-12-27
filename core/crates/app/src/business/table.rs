//! Reads a table that a person pasted or saved from a spreadsheet: which column is what, and the day and amount in each line. It knows
//! nothing of clients or visits.

use super::day::Day;

/// The words that tell columns apart, in small letters.
pub struct Headings {
    pub day: Vec<String>,
    pub client: Vec<String>,
    pub charge: Vec<String>,
    pub note: Vec<String>,
}
pub struct Rules {
    pub headings: Headings,
    /// How each month begins, in every language that counts, with its number.
    pub months: Vec<(String, i64)>,
    /// `2/3/2025` is February 3 where the person is. A list that can only be the other way round is read so.
    pub month_first: bool,
}

/// One line. What can't be read is kept as it stands there.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Counted from 1 in the text.
    pub number: usize,
    pub client: String,
    pub day: Result<Day, String>,
    /// In whole units of money. 0 where there is none.
    pub charge: Result<f64, String>,
    pub note: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub lines: Vec<Line>,
    /// The headings of columns that weren't taken.
    pub left_out: Vec<String>,
}

/// What stands between two columns.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    Mark(char),
    /// Two or more: what is left of tabs in some places.
    Spaces,
}
const BETWEEN: [Between; 5] = [Between::Mark('\t'), Between::Mark(','), Between::Mark(';'), Between::Mark('|'), Between::Spaces];

/// Where each column is.
#[derive(Clone, Copy, Debug, Default)]
struct Columns {
    day: Option<usize>,
    client: Option<usize>,
    charge: Option<usize>,
    note: Option<usize>,
}
impl Columns {
    fn all(&self) -> [Option<usize>; 4] {
        [self.day, self.client, self.charge, self.note]
    }
    fn has(&self, at: usize) -> bool {
        self.all().contains(&Some(at))
    }
}

/// The table in this text, or None when it holds no line with a day and a name.
pub fn read(text: &str, rules: &Rules) -> Option<Table> {
    let good = |t: &Table| t.lines.iter().filter(|l| l.day.is_ok() && !l.client.is_empty()).count();
    let mut best: Option<Table> = None;
    for between in BETWEEN {
        let table = read_between(text, between, rules);
        if best.as_ref().is_none_or(|b| good(&table) > good(b)) {
            best = Some(table);
        }
    }
    best.filter(|t| good(t) > 0)
}

fn read_between(text: &str, between: Between, rules: &Rules) -> Table {
    let mut rows = cells(text, between);
    let headed = rows.iter().enumerate().find_map(|(at, r)| Some((at, by_headings(&r.1, rules)?)));
    let mut left_out = Vec::new();
    // how many columns there are, where headings say so
    let mut width = None;
    let columns = match headed {
        Some((at, columns)) => {
            // whatever stands over the headings is no part of the table
            let head = rows.drain(..=at).next_back().map_or(Vec::new(), |r| r.1);
            left_out = head.iter().enumerate().filter(|(i, h)| !columns.has(*i) && !h.is_empty()).map(|(_, h)| h.clone()).collect();
            width = Some(head.len());
            columns
        }
        None => by_content(&rows, rules),
    };
    let month_first = order(rows.iter().filter_map(|r| r.1.get(columns.day?)), rules);
    let cell = |row: &[String], at: Option<usize>| at.and_then(|at| row.get(at)).cloned().unwrap_or_default();
    let line = |(number, row): (usize, Vec<String>)| {
        let (day, charge) = (cell(&row, columns.day), cell(&row, columns.charge));
        let note = match (columns.note, between) {
            // commas in the last column are the person's own when nothing says otherwise
            (Some(at), Between::Mark(mark)) if width == Some(at + 1) && row.len() > at + 1 => row[at..].join(&if mark == ',' { ", ".to_owned() } else { mark.to_string() }),
            (at, _) => cell(&row, at),
        };
        Line { number, client: words(&cell(&row, columns.client)), day: read_day(&day, month_first, rules).ok_or(day), charge: read_amount(&charge).ok_or(charge), note }
    };
    Table { lines: rows.into_iter().map(line).collect(), left_out }
}

/// With one space between any two words.
pub fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---- cells ----

/// The filled lines with their numbers, each cut into cells. A cell in quotes can hold anything, more lines too.
fn cells(text: &str, between: Between) -> Vec<(usize, Vec<String>)> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace(['\r', '\u{2028}'], "\n").replace('\u{a0}', " ");
    let Between::Mark(mark) = between else {
        let cut = |l: &str| l.split("  ").map(str::trim).filter(|c| !c.is_empty()).map(str::to_owned).collect::<Vec<_>>();
        return text.lines().enumerate().map(|(i, l)| (i + 1, cut(l))).filter(|r| !r.1.is_empty()).collect();
    };
    let mut rows = Vec::new();
    let (mut rest, mut number) = (text.as_str(), 1);
    while !rest.is_empty() {
        let (mut row, started) = (Vec::new(), number);
        loop {
            let (cell, after) = match quoted(rest, mark) {
                Some((cell, after)) => {
                    number += rest[..rest.len() - after.len()].matches('\n').count();
                    (cell, after)
                }
                None => {
                    let end = rest.find([mark, '\n']).unwrap_or(rest.len());
                    (rest[..end].trim().to_owned(), &rest[end..])
                }
            };
            row.push(cell);
            match after.strip_prefix(mark) {
                Some(next) => rest = next,
                None => {
                    rest = after.strip_prefix('\n').unwrap_or("");
                    number += 1;
                    break;
                }
            }
        }
        if row.iter().any(|c| !c.is_empty()) {
            rows.push((started, row));
        }
    }
    rows
}
/// The cell in quotes that a text begins with, and what comes after it. None when the quotes are part of the words.
fn quoted(text: &str, mark: char) -> Option<(String, &str)> {
    let mut rest = text.trim_start_matches(' ').strip_prefix('"')?;
    let mut cell = String::new();
    loop {
        let end = rest.find('"')?;
        cell += &rest[..end];
        rest = &rest[end + 1..];
        match rest.strip_prefix('"') {
            Some(more) => {
                cell.push('"');
                rest = more;
            }
            None => break,
        }
    }
    let rest = rest.trim_start_matches(' ');
    (rest.is_empty() || rest.starts_with([mark, '\n'])).then(|| (cell.trim().to_owned(), rest))
}

// ---- which column is what ----

/// The columns by their headings. Some lines may stand over them, and the first heading may hang on to the words before it.
fn by_headings(row: &[String], rules: &Rules) -> Option<Columns> {
    let plain: Vec<String> = row.iter().map(|c| words(&c.to_lowercase()).trim_end_matches([':', '.', '*']).to_owned()).collect();
    let h = &rules.headings;
    let mut columns = Columns::default();
    for whole in [true, false] {
        for (which, names) in [&h.day, &h.client, &h.charge, &h.note].into_iter().enumerate() {
            let is = |c: &str| names.iter().any(|n| c == n || !whole && (c.strip_suffix(n.as_str()).is_some_and(|c| c.ends_with(' ')) || c.strip_prefix(n.as_str()).is_some_and(|c| c.starts_with(' '))));
            if columns.all()[which].is_none() {
                let at = plain.iter().enumerate().position(|(i, c)| !columns.has(i) && is(c));
                *[&mut columns.day, &mut columns.client, &mut columns.charge, &mut columns.note][which] = at;
            }
        }
    }
    let found = columns.all().iter().flatten().count();
    let is_head = found >= 2 && (columns.day.is_some() || columns.client.is_some()) && !row.iter().any(|c| read_day(c, true, rules).is_some());
    is_head.then_some(columns)
}
/// The columns of a table without headings, by what is in most of their cells.
fn by_content(rows: &[(usize, Vec<String>)], rules: &Rules) -> Columns {
    let width = rows.iter().map(|r| r.1.len()).max().unwrap_or(0);
    let share = |at: usize, is: &dyn Fn(&str) -> bool| rows.iter().filter(|r| r.1.get(at).is_some_and(|c| is(c))).count() * 2 > rows.len();
    let mut columns = Columns::default();
    let is_day = |c: &str| read_day(c, true, rules).or_else(|| read_day(c, false, rules)).is_some();
    let is_amount = |c: &str| c.contains(|c: char| c.is_ascii_digit()) && read_amount(c).is_some();
    let is_text = |c: &str| c.chars().filter(|c| c.is_alphabetic()).count() > 1;
    let first = |columns: &Columns, is: &dyn Fn(&str) -> bool| (0..width).find(|at| !columns.has(*at) && share(*at, is));
    columns.day = first(&columns, &is_day);
    columns.charge = first(&columns, &is_amount);
    columns.client = first(&columns, &is_text);
    columns.note = first(&columns, &is_text);
    columns
}

// ---- days ----

/// Numbers, and words in small letters.
fn tokens(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut last = ' ';
    for c in text.to_lowercase().chars() {
        if c.is_alphanumeric() {
            match all.last_mut().filter(|_| last.is_alphanumeric() && last.is_numeric() == c.is_numeric()) {
                Some(t) => t.push(c),
                None => all.push(c.to_string()),
            }
        }
        last = c;
    }
    all
}
/// Whether the month comes first in days such as `2/3/2025`: what the list itself shows, or else what is usual.
fn order<'a>(days: impl Iterator<Item = &'a String>, rules: &Rules) -> bool {
    let (mut month, mut day) = (false, false);
    for text in days {
        if let [a, b, _, ..] = tokens(text).iter().map(|t| t.parse::<i64>().unwrap_or(0)).collect::<Vec<_>>()[..] {
            (month, day) = (month || a <= 12 && b > 12 && a > 0, day || a > 12 && a <= 31 && b <= 12 && b > 0);
        }
    }
    if month == day { rules.month_first } else { month }
}
fn read_day(text: &str, month_first: bool, rules: &Rules) -> Option<Day> {
    let tokens = tokens(text);
    let is_year = |t: &str| t.len() == 4;
    let year = |t: &str| t.parse::<i64>().ok().filter(|_| t.len() == 4 || t.len() == 2).map(|y| if t.len() == 2 { 2000 + y } else { y });
    let number = |t: &str| t.parse::<i64>().ok().filter(|_| t.len() <= 2);
    let month = |t: &str| rules.months.iter().find(|m| t.starts_with(m.0.as_str())).map(|m| m.1);
    let numbers: Vec<&str> = tokens.iter().map(String::as_str).filter(|t| t.starts_with(|c: char| c.is_ascii_digit())).collect();
    let first_word = tokens.iter().take(4).filter_map(|t| month(t)).next();
    // `Feb 23, 2025`, `Sun 23 Feb 2025`
    if let (Some(month), [a, b, ..]) = (first_word, numbers.as_slice()) {
        return if is_year(a) { Day::from_date(year(a)?, month, number(b)?) } else { Day::from_date(year(b)?, month, number(a)?) };
    }
    let [a, b, c, ..] = tokens.as_slice() else { return None };
    if is_year(a) {
        return Day::from_date(year(a)?, number(b)?, number(c)?);
    }
    let (a, b) = (number(a)?, number(b)?);
    let (month, day) = if month_first { (a, b) } else { (b, a) };
    Day::from_date(year(c)?, month, day)
}

// ---- amounts ----

/// `$1,234.50`, `1.234,50 €`, `150`. Nothing at all is 0, and so is a dash.
fn read_amount(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() || matches!(text, "-" | "–" | "—") {
        return Some(0.0);
    }
    // a code such as USD may stand beside it, and nothing else
    if text.chars().filter(|c| c.is_alphabetic()).count() > 3 || text.contains(['-', '\u{2212}', '(', '/', ':', '%']) {
        return None;
    }
    let mut last = ' ';
    let mut digits = String::new();
    for c in text.chars() {
        // the point of `Rs. 50` belongs to the letters
        if c.is_ascii_digit() || matches!(c, '.' | ',') && !last.is_alphabetic() {
            digits.push(c);
        }
        last = c;
    }
    let digits = digits.trim_end_matches(['.', ',']);
    let last = digits.rfind(['.', ',']);
    let is_thousands = |at: usize| {
        let mark = &digits[at..=at];
        digits.len() - at == 4 && !digits.contains(if mark == "." { ',' } else { '.' })
    };
    let (whole, rest) = match last {
        Some(at) if !is_thousands(at) => (&digits[..at], &digits[at + 1..]),
        _ => (digits, ""),
    };
    let whole: String = whole.chars().filter(char::is_ascii_digit).collect();
    format!("{}.{}", if whole.is_empty() { "0" } else { &whole }, if rest.is_empty() { "0" } else { rest }).parse().ok().filter(|_| digits.contains(|c: char| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(month_first: bool) -> Rules {
        let all = |t: &str| t.split(", ").map(str::to_owned).collect();
        let months = "jan, feb, mar, apr, may, jun, jul, aug, sep, oct, nov, dec".split(", ").enumerate().map(|(i, m)| (m.to_owned(), i as i64 + 1));
        Rules { headings: Headings { day: all("date, day"), client: all("customer, client"), charge: all("charge, price"), note: all("notes, note") }, months: months.collect(), month_first }
    }
    fn day(text: &str) -> Day {
        Day::read(text).unwrap()
    }

    #[test]
    fn days_are_read_as_they_were_meant() {
        let us = rules(true);
        for text in ["2/3/2025", "02/03/25", "2-3-2025", "2025-02-03", "2025-02-03T10:30:00", "Feb 3, 2025", "February 3rd, 2025", "Mon 3 Feb 2025", "3-Feb-25", "2/3/2025 10:30 AM"] {
            assert_eq!(read_day(text, true, &us), Some(day("2025-02-03")), "{text}");
        }
        assert_eq!(read_day("2.3.2025", false, &us), Some(day("2025-03-02")));
        for text in ["", "2/30/2025", "Tuning", "2/3", "440", "1,510.00"] {
            assert_eq!(read_day(text, true, &us), None, "{text}");
        }
    }
    #[test]
    fn a_list_says_itself_which_number_is_the_month() {
        let text = "Date,Client\n03/02/2025,Ada\n25/02/2025,Bo";
        assert_eq!(read(text, &rules(true)).unwrap().lines[0].day, Ok(day("2025-02-03")));
        let text = "Date,Client\n03/02/2025,Ada\n02/25/2025,Bo";
        assert_eq!(read(text, &rules(false)).unwrap().lines[0].day, Ok(day("2025-03-02")));
    }
    #[test]
    fn amounts_are_exact() {
        for (text, amount) in [("$75.00", 75.0), ("1,234.50", 1234.5), ("1.234,50 €", 1234.5), ("USD 1,250", 1250.0), ("1.250", 1250.0), ("1,250,000", 1_250_000.0), ("99.5", 99.5), ("12,5", 12.5), (".50", 0.5), ("Rs. 50", 50.0), ("", 0.0), ("-", 0.0), ("$0.00", 0.0)] {
            assert_eq!(read_amount(text), Some(amount), "{text}");
        }
        for text in ["-20", "(20)", "free", "ask", "10%"] {
            assert_eq!(read_amount(text), None, "{text}");
        }
    }
    #[test]
    fn the_same_table_however_it_was_copied() {
        let lines = [["Date", "Customer", "Charge", "Notes"], ["2/3/2025", "Ada Bell", "$75.00", "Tuning; A=435, in two passes"], ["12/20/2025", "Bo Reed", "$0.00", "Said \"never again\""]];
        let tabs = lines.map(|l| l.join("\t")).join("\n");
        let wanted = read(&tabs, &rules(true)).unwrap();
        assert_eq!(wanted.lines[0], Line { number: 2, client: "Ada Bell".into(), day: Ok(day("2025-02-03")), charge: Ok(75.0), note: "Tuning; A=435, in two passes".into() });
        assert_eq!(wanted.lines[1].note, "Said \"never again\"");
        let quoted = lines.map(|l| l.map(|c| format!("\"{}\"", c.replace('"', "\"\""))).join(",")).join("\r\n");
        for (name, text) in [("commas", lines.map(|l| l.join(",")).join("\n")), ("quotes", quoted), ("spaces", lines.map(|l| l.join("    ")).join("\n")), ("words before", format!("Please keep this for me {tabs}\n\n")), ("bars", lines.map(|l| l.join(" | ")).join("\n"))] {
            assert_eq!(read(&text, &rules(true)).unwrap(), wanted, "{name}");
        }
        let bare = lines[1..].iter().map(|l| l.join("\t")).collect::<Vec<_>>().join("\n");
        let bare = read(&bare, &rules(true)).unwrap();
        assert_eq!(bare.lines.iter().map(|l| &l.note).collect::<Vec<_>>(), wanted.lines.iter().map(|l| &l.note).collect::<Vec<_>>());
    }
    #[test]
    fn nothing_is_dropped_unseen() {
        let text = "Date,Client,Phone,Charge\n2/3/2025,Ada,555 0100,80\n,Bo,,90\nsoon,Cy,,ask\n\nTotal,,,170";
        let t = read(text, &rules(true)).unwrap();
        assert_eq!(t.left_out, ["Phone"]);
        assert_eq!(t.lines.len(), 4);
        assert_eq!((t.lines[1].day.clone(), t.lines[2].charge.clone(), t.lines[3].number), (Err(String::new()), Err("ask".into()), 6));
        assert_eq!(read("Hello there, how are you?\nFine.", &rules(true)), None);
        // two lines in one cell
        let t = read("Date,Client,Notes\n2/3/2025,Ada,\"One\nTwo\"\n2/4/2025,Bo,x", &rules(true)).unwrap();
        assert_eq!((t.lines[0].note.as_str(), t.lines[1].number), ("One\nTwo", 4));
    }
}
