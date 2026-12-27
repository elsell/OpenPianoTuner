//! The business itself: what stands at the top of an invoice, what it charges, and its tax.

use super::books::{MAIN, Price, Shop};
use super::money;
use crate::addresses::Whose;
use crate::generated::{Choice, Row, Screen, ShopState};
use crate::words::{Say, say};
use crate::{Core, Effect};

impl Core {
    /// The price list, in the order things were added.
    pub(super) fn prices(&self) -> Vec<(&str, &Price)> {
        let mut all: Vec<(&str, &Price)> = self.store.books.prices.iter().map(|(id, p)| (id.as_str(), p)).collect();
        // ids grow with time, so what was added first stays first
        all.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.0.cmp(b.0)));
        all
    }
    /// What the invoice of a tuning starts with.
    pub(super) fn usual_price(&self) -> Option<(&str, &Price)> {
        let all = self.prices();
        let usual = self.store.books.shop().usual;
        all.iter().find(|p| p.0 == usual).or(all.first()).copied()
    }
    pub(crate) fn shop_set(&mut self, change: impl FnOnce(&mut Shop)) {
        self.store.change(MAIN, change);
    }
    pub(crate) fn price_open(&mut self, id: &str) {
        self.desk.price = id.to_owned();
        self.desk_changed();
        self.effects.push(Effect::Open(Screen::Price));
    }
    pub(crate) fn price_add(&mut self) {
        // one that was begun and left empty is taken up again
        let empty = self.store.books.prices.iter().find(|p| p.1.name.trim().is_empty() && p.1.amount == 0).map(|p| p.0.clone());
        let id = empty.unwrap_or_else(|| self.store.new_id());
        self.store.change(&id, |_: &mut Price| {});
        self.price_open(&id);
    }
    pub(crate) fn price_set(&mut self, change: impl FnOnce(&mut Price)) {
        let id = self.desk.price.clone();
        if self.store.get::<Price>(&id).is_some() {
            self.store.change(&id, change);
        }
    }
    pub(crate) fn price_amount(&mut self, typed: f64) {
        let amount = self.currency().read(typed);
        self.price_set(|p| p.amount = amount);
    }
    pub(crate) fn price_usual(&mut self, yes: bool) {
        let id = if yes { self.desk.price.clone() } else { String::new() };
        self.shop_set(|s| s.usual = id);
    }
    pub(crate) fn price_remove(&mut self) {
        let id = std::mem::take(&mut self.desk.price);
        self.store.remove::<Price>(&id);
        self.effects.push(Effect::Back);
    }
    pub(super) fn view_shop(&self, s: &mut ShopState) {
        let shop = self.store.books.shop();
        let currency = self.currency();
        let prices = self.prices();
        let usual = self.usual_price().map_or("", |p| p.0);
        s.prices = prices
            .iter()
            .map(|(id, p)| Row {
                id: (*id).into(),
                title: if p.name.trim().is_empty() { self.word(say::invoice_line_empty()) } else { p.name.clone() },
                trailing: self.word(currency.say(p.amount)),
                badge: if *id == usual && prices.len() > 1 { self.word(say::price_usual_badge()) } else { String::new() },
                ..Row::default()
            })
            .collect();
        s.prices_detail = if prices.is_empty() { String::new() } else { self.word(Say::Count(prices.len())) };
        s.currency = currency.code.into();
        s.currency_options = money::currencies().map(|c| Choice { id: c.code.into(), title: c.code.into(), detail: String::new() }).collect();
        s.tax_rate = f64::from(shop.tax_rate) / 1000.0;
        s.has_tax = shop.tax_rate > 0;
        s.terms = shop.terms.to_string();
        s.terms_options = [0, 7, 14, 30, 45, 60].map(|d: usize| Choice { id: d.to_string(), title: self.word(if d == 0 { say::terms_at_once() } else { say::terms_days(d) }), detail: String::new() }).into();
        (s.name, s.address, s.phone, s.email) = (shop.name, shop.address, shop.phone, shop.email);
        s.address_rows = self.address_rows(Whose::Own);
        (s.tax_number, s.tax, s.how_to_pay) = (shop.tax_number, shop.tax, shop.how_to_pay);
        self.view_venmo(s);
        let p = self.store.get::<Price>(&self.desk.price).cloned().unwrap_or_default();
        (s.price_name, s.price_amount, s.price_taxed) = (p.name, currency.plain(p.amount), p.taxed);
        s.price_usual = self.desk.price == usual;
        s.price_unit = currency.code.into();
        s.price_step = currency.step();
    }
}
