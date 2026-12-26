//! What's new, newest first.

use crate::Core;
use crate::generated::{NewsState, Row};

struct News {
    version: &'static str,
    title: &'static str,
    detail: &'static str,
    day: &'static str,
}
const NEWS: [News; 1] = [News { version: "0.1.0", title: "The first OpenTuner", detail: "The prototype, rebuilt as an app for the web, iPhone, iPad and Android.", day: "Dec 26" }];

impl Core {
    pub(crate) fn read_news(&mut self) {
        // what was new stays marked while the list is open
        self.news_seen.get_or_insert(self.store.settings.news.clone());
        if self.store.settings.news != NEWS[0].version {
            self.store.settings.news = NEWS[0].version.into();
            self.store.save_settings();
        }
    }
    pub(crate) fn view_news(&self, s: &mut NewsState) {
        let seen = self.news_seen.as_ref().unwrap_or(&self.store.settings.news);
        let unread = NEWS.iter().position(|n| n.version == seen).unwrap_or(NEWS.len());
        s.list = NEWS
            .iter()
            .enumerate()
            .map(|(i, n)| Row { id: n.version.into(), title: n.title.into(), detail: n.detail.into(), trailing: n.day.into(), badge: if i < unread { "New".into() } else { String::new() }, ..Row::default() })
            .collect();
    }
}
