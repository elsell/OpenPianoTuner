//! Amounts of money. They are whole numbers of the currency's smallest coin, so that no sum is ever a fraction of a cent off.

use crate::Core;
use crate::words::{Say, exactly, number, say};

pub struct Currency {
    pub code: &'static str,
    /// What stands in front of an amount in English.
    sign: &'static str,
    /// Digits after the mark.
    pub places: usize,
}
const fn currency(code: &'static str, sign: &'static str, places: usize) -> Currency {
    Currency { code, sign, places }
}
// words-ok below: signs of money, and the codes of regions
/// The currencies there are to choose from, and the regions that use each.
static CURRENCIES: [(Currency, &str); 27] = [
    (currency("USD", "$", 2), "US PR EC SV"),
    (currency("EUR", "€", 2), "DE FR ES IT NL BE AT IE PT FI GR SK SI EE LV LT LU MT CY HR MC SM"),
    (currency("GBP", "£", 2), "GB"),
    (currency("CAD", "$", 2), "CA"),
    (currency("AUD", "$", 2), "AU"),
    (currency("NZD", "$", 2), "NZ"),
    (currency("CHF", "CHF ", 2), "CH LI"),
    (currency("SEK", "kr ", 2), "SE"),
    (currency("NOK", "kr ", 2), "NO"),
    (currency("DKK", "kr ", 2), "DK"),
    (currency("ISK", "kr ", 0), "IS"),
    (currency("PLN", "zł ", 2), "PL"),
    (currency("CZK", "Kč ", 2), "CZ"),
    (currency("HUF", "Ft ", 0), "HU"),
    (currency("RON", "lei ", 2), "RO"),
    (currency("JPY", "¥", 0), "JP"),
    (currency("KRW", "₩", 0), "KR"),
    (currency("CNY", "¥", 2), "CN"),
    (currency("TWD", "NT$", 0), "TW"),
    (currency("HKD", "HK$", 2), "HK"),
    (currency("SGD", "$", 2), "SG"),
    (currency("INR", "₹", 2), "IN"),
    (currency("BRL", "R$", 2), "BR"),
    (currency("MXN", "$", 2), "MX"),
    (currency("ZAR", "R ", 2), "ZA"),
    (currency("ILS", "₪", 2), "IL"),
    (currency("TRY", "₺", 2), "TR"),
];
/// Regions that write on Letter paper instead of A4.
// words-ok: their codes
const LETTER: &str = "US CA MX PH CL CO VE PR";
/// Regions that write the month before the day.
// words-ok: their codes
const MONTH_FIRST: &str = "US PR PH GU VI AS MP FM MH PW";

pub fn currencies() -> impl Iterator<Item = &'static Currency> {
    CURRENCIES.iter().map(|c| &c.0)
}
pub fn by_code(code: &str) -> &'static Currency {
    currencies().find(|c| c.code == code).unwrap_or(&CURRENCIES[0].0)
}
impl Currency {
    fn coins(&self) -> f64 {
        10f64.powi(self.places as i32)
    }
    /// An amount as a person types it, like 150 or 149.5, in coins.
    pub fn read(&self, typed: f64) -> i64 {
        (typed * self.coins()).round().clamp(-1e12, 1e12) as i64
    }
    pub fn plain(&self, amount: i64) -> f64 {
        amount as f64 / self.coins()
    }
    pub fn step(&self) -> f64 {
        1.0 / self.coins()
    }
    /// `$1,234.50`.
    pub fn say(&self, amount: i64) -> Say {
        let size = say::money(self.sign, Say::Amount(number(self.plain(amount.abs()), self.places)), self.code);
        if amount < 0 { say::money_below(size) } else { size }
    }
}

/// Part of an amount, in thousandths of a percent, rounded to the nearest coin.
pub fn share(amount: i64, rate: u32) -> i64 {
    let all = i128::from(amount) * i128::from(rate);
    ((all.abs() + 50_000) / 100_000) as i64 * all.signum() as i64
}
/// This much of an amount as one number is of another, rounded to the nearest coin.
pub fn part(amount: i64, of: i64, all: i64) -> i64 {
    let (top, all) = (i128::from(amount) * i128::from(of), i128::from(all));
    let size = (2 * top.abs() + all.abs()) / (2 * all.abs());
    (size * top.signum() * all.signum()) as i64
}
/// `8.875%`.
pub fn percent(rate: u32) -> Say {
    say::percent(exactly(f64::from(rate) / 1000.0))
}

impl Core {
    /// The part of the first language that says where the person is, like US.
    fn region(&self) -> String {
        let regions = self.device.languages.iter().filter_map(|l| l.split(['-', '_']).skip(1).find(|p| p.len() == 2));
        regions.map(str::to_uppercase).next().unwrap_or_else(|| "US".into())
    }
    /// `2/3/2025` is February 3 here, and not the second day of March.
    pub(super) fn writes_month_first(&self) -> bool {
        MONTH_FIRST.split(' ').any(|r| r == self.region())
    }
    /// What the person is paid in: what they picked, or what is used where they are.
    pub(super) fn currency(&self) -> &'static Currency {
        let picked = self.store.books.shop().currency;
        if picked.is_empty() {
            let region = self.region();
            return CURRENCIES.iter().find(|c| c.1.split(' ').any(|r| r == region)).map_or(&CURRENCIES[0].0, |c| &c.0);
        }
        by_code(&picked)
    }
    /// Width and height of the paper, in points.
    pub(super) fn paper(&self) -> (f32, f32) {
        if LETTER.split(' ').any(|r| r == self.region()) { (612.0, 792.0) } else { (595.0, 842.0) }
    }
}
