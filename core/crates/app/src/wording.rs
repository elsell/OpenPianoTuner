//! How numbers, keys, dates and times are written. Every app shows these words as they are.

use opentuner_dsp::Key;

const MINUS: char = '\u{2212}';
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// `+1.2`, `−6.8`, `0.0`.
pub fn signed(value: f64, places: usize) -> String {
    let unit = 0.5 * 10f64.powi(-(places as i32));
    let size = format!("{:.places$}", value.abs());
    if !value.is_finite() {
        "".into()
    } else if value.abs() < unit {
        size
    } else if value > 0.0 {
        format!("+{size}")
    } else {
        format!("{MINUS}{size}")
    }
}
/// `+1.2`: a distance in cents, always to a tenth.
pub fn cents(value: f64) -> String {
    signed(value, 1)
}
pub fn cents_long(value: f64) -> String {
    format!("{} cents", cents(value))
}
/// `± 0.08 cents`, with a second digit only where it says something.
pub fn give_or_take(sigma: f64) -> String {
    if sigma < 0.095 { format!("± {sigma:.2} cents") } else { format!("± {sigma:.1} cents") }
}
/// `4 cents apart`: how far the strings of a key are from each other.
pub fn strings_apart(cents: f64) -> String {
    format!("{cents:.0} cents apart")
}
/// `1.4/s`.
pub fn beats(rate: f64) -> String {
    format!("{rate:.1}/s")
}
/// `0.4 a second`, or `no beat`.
pub fn beats_long(rate: f64) -> String {
    if rate < 0.05 { "no beat".into() } else { format!("{rate:.1} a second") }
}
pub fn seconds(s: f64) -> String {
    format!("{s:.1} s")
}
/// `4:10`.
pub fn clock(ms: f64) -> String {
    let s = (ms / 1000.0).round().max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}
/// `45 s`, `2 min 05 s`.
pub fn how_long(s: f64) -> String {
    let s = s.round() as i64;
    if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{s} s") }
}
/// `48,000`.
pub fn thousands(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("{MINUS}{out}") } else { out }
}
/// `1 strike`, `88 strikes`.
pub fn count(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", thousands(n as i64), if n == 1 { one } else { many })
}
/// `A4, C5 and D5`.
pub fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}
/// `A0 to B2, D♯3`: keys in runs.
pub fn runs(keys: &[u8]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        let mut j = i;
        while j + 1 < keys.len() && keys[j + 1] == keys[j] + 1 {
            j += 1;
        }
        out.push(match j - i {
            0 => name(keys[i]),
            1 => format!("{}, {}", name(keys[i]), name(keys[j])),
            _ => format!("{} to {}", name(keys[i]), name(keys[j])),
        });
        i = j + 1;
    }
    out.join(", ")
}
pub fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// The name of a key, 1 to 88.
pub fn name(key: u8) -> String {
    Key::new(i32::from(key)).map_or("".into(), Key::name)
}
/// Letter, accidental and octave of a key.
pub fn name_parts(key: u8) -> (String, String, String) {
    let name = name(key);
    let sharp = name.contains('♯');
    let octave = name.chars().last().filter(char::is_ascii_digit);
    (name.chars().take(1).collect(), if sharp { "♯".into() } else { String::new() }, octave.map_or(String::new(), String::from))
}

/// Dates and times as the person's own clock shows them.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub minutes_from_utc: i32,
    pub clock_24_hours: bool,
}
impl Local {
    pub fn parts(self, ms: f64) -> (i64, usize, i64, i64) {
        let minutes = (ms / 60_000.0).floor() as i64 + i64::from(self.minutes_from_utc);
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
    /// `Dec 26`.
    pub fn day(self, ms: f64) -> String {
        let (_, month, day, _) = self.parts(ms);
        format!("{} {day}", MONTHS[month])
    }
    /// `Dec 26, 2026`.
    pub fn date(self, ms: f64) -> String {
        format!("{}, {}", self.day(ms), self.parts(ms).0)
    }
    /// `2:14 PM` or `14:14`.
    pub fn time(self, ms: f64) -> String {
        let minutes = self.parts(ms).3;
        let (h, m) = (minutes / 60, minutes % 60);
        if self.clock_24_hours { format!("{h}:{m:02}") } else { format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }) }
    }
    /// `2:14:08`, for things that happened moments ago.
    pub fn time_to_second(self, ms: f64) -> String {
        let minutes = self.parts(ms).3;
        let h = minutes / 60;
        let s = (ms / 1000.0).floor().rem_euclid(60.0) as i64;
        format!("{}:{:02}:{s:02}", if self.clock_24_hours { h } else { (h + 11) % 12 + 1 }, minutes % 60)
    }
    /// `just now`, `2 minutes ago`, `on Dec 26`.
    pub fn ago(self, then: f64, now: f64) -> String {
        match ((now - then) / 60_000.0).max(0.0) as usize {
            0 => "just now".into(),
            m @ 1..60 => format!("{} ago", count(m, "minute", "minutes")),
            m @ 60..1440 => format!("{} ago", count(m / 60, "hour", "hours")),
            _ => format!("on {}", self.day(then)),
        }
    }
    /// `2026-12-26-14-14`, for file names.
    pub fn stamp(self, ms: f64) -> String {
        let (year, month, day, minutes) = self.parts(ms);
        format!("{year}-{:02}-{day:02}-{:02}-{:02}", month + 1, minutes / 60, minutes % 60)
    }
}
