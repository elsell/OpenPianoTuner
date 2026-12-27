//! What's new, newest first. The notes come from the commits, by way of the Deliver workflow (docs/releases.md).

use crate::Core;
use crate::generated::{NewsState, Row};
use crate::words::say;

struct News {
    version: &'static str,
    day: &'static str,
    note: &'static str,
}
/// One line for each note: version, day and words, with tabs between them. A build made anywhere else has none.
fn all() -> impl Iterator<Item = News> {
    option_env!("OPENTUNER_NEWS").unwrap_or_default().lines().filter_map(|line| {
        let mut parts = line.splitn(3, '\t');
        Some(News { version: parts.next()?, day: parts.next()?, note: parts.next()? })
    })
}

impl Core {
    pub(crate) fn read_news(&mut self) {
        // what was new stays marked while the list is open
        self.news_seen.get_or_insert(self.store.settings.news.clone());
        if let Some(newest) = all().next().filter(|n| n.version != self.store.settings.news) {
            self.store.settings.news = newest.version.into();
            self.store.save_settings();
        }
    }
    pub(crate) fn view_news(&self, s: &mut NewsState) {
        s.unread = all().next().is_some_and(|newest| newest.version != self.store.settings.news);
        let seen = self.news_seen.as_ref().unwrap_or(&self.store.settings.news);
        let unread = all().take_while(|n| n.version != seen).count();
        s.list = all()
            .enumerate()
            .map(|(i, n)| Row {
                id: i.to_string(),
                title: n.note.into(),
                detail: format!("{}, {}", n.version, n.day),
                badge: if i < unread { self.word(say::news_new()) } else { String::new() },
                ..Row::default()
            })
            .collect();
    }
}
