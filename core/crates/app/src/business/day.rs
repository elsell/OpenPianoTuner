//! Days as a calendar has them, with no time and no time zone: when an invoice was written or a tuning is due.

use crate::words::parts;
use serde::{Deserialize, Serialize};

/// Days since January 1, 1970. Written down as `2026-12-27`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", from = "String")] // words-ok: the name of a type
pub struct Day(i64);

impl Day {
    /// The day on a clock this many minutes ahead of UTC.
    pub fn of(ms: f64, minutes_from_utc: i32) -> Day {
        Day(((ms / 60_000.0).floor() as i64 + i64::from(minutes_from_utc)).div_euclid(1440))
    }
    /// Noon of the day, so that no clock change turns it into another.
    pub fn noon(self, minutes_from_utc: i32) -> f64 {
        (self.0 as f64 * 1440.0 + 720.0 - f64::from(minutes_from_utc)) * 60_000.0
    }
    /// Year, month from 1, and day.
    pub fn date(self) -> (i64, i64, i64) {
        let (year, month, day, _) = parts(self.0 as f64 * 86_400_000.0, 0);
        (year, month as i64 + 1, day)
    }
    /// None for a day there isn't, like February 30.
    pub fn from_date(year: i64, month: i64, day: i64) -> Option<Day> {
        if !(1..=12).contains(&month) || !(1900..3000).contains(&year) {
            return None;
        }
        // years from March, so that leap days come last
        let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
        let found = Day(365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1 - 719_468);
        (found.date() == (year, month, day)).then_some(found)
    }
    pub fn read(text: &str) -> Option<Day> {
        let mut numbers = text.split('-').map(|n| n.parse::<i64>().ok());
        let (year, month, day) = (numbers.next()??, numbers.next()??, numbers.next()??);
        if numbers.next().is_some() { None } else { Day::from_date(year, month, day) }
    }
    pub fn plus(self, days: i64) -> Day {
        Day(self.0 + days)
    }
    /// The same day some months later. The last day of a month stays in it: a month after January 31 is February 28.
    pub fn plus_months(self, months: i64) -> Day {
        let (year, month, day) = self.date();
        let all = year * 12 + month - 1 + months;
        let (year, month) = (all.div_euclid(12), all.rem_euclid(12) + 1);
        (0..4).find_map(|less| Day::from_date(year, month, day - less)).unwrap_or(self)
    }
    /// Days from another one to this.
    pub fn since(self, other: Day) -> i64 {
        self.0 - other.0
    }
}
impl From<Day> for String {
    fn from(d: Day) -> String {
        let (year, month, day) = d.date();
        format!("{year}-{month:02}-{day:02}")
    }
}
impl From<String> for Day {
    fn from(text: String) -> Day {
        Day::read(&text).unwrap_or_default()
    }
}
