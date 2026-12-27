//! What's new, by version, the newest first. The notes come from the commits, by way of the Deliver workflow (docs/releases.md).

use crate::Core;
use crate::generated::{NewsState, Row};
use crate::words::{Say, say};

/// The kinds of commit that say something here, in the order they stand.
const KINDS: [&str; 4] = ["feat", "fix", "perf", "revert"];

struct Note<'a> {
    version: &'a str,
    day: &'a str,
    kind: &'a str,
    text: &'a str,
}
struct Version<'a> {
    name: &'a str,
    day: &'a str,
    notes: Vec<Note<'a>>,
}
/// One line for each note: version, day (2026-12-27), kind of change and words, with tabs between them. A build made anywhere else has
/// none. What came with newer screens stands first, under the version they belong to.
fn all(newer: &str) -> Vec<Version<'_>> {
    let mut versions: Vec<Version> = Vec::new();
    for line in newer.lines().chain(option_env!("OPENPIANOTUNER_NEWS").unwrap_or_default().lines()) {
        let mut parts = line.splitn(4, '\t');
        let (Some(version), Some(day), Some(kind), Some(text)) = (parts.next(), parts.next(), parts.next(), parts.next()) else { continue };
        let note = Note { version, day, kind, text };
        match versions.last_mut().filter(|v| v.name == note.version) {
            Some(v) => v.notes.push(note),
            None => versions.push(Version { name: version, day: note.day, notes: vec![note] }),
        }
    }
    for v in &mut versions {
        // each kind together, also when newer screens added to what the version brought
        v.notes.sort_by_key(|n| KINDS.iter().position(|k| *k == n.kind));
    }
    versions
}
/// The first sentence, without its full stop, and what follows it: a heading, and what explains it.
fn parted(text: &str) -> (&str, &str) {
    let end = text.match_indices(". ").map(|(i, _)| i).find(|i| text[i + 2..].starts_with(|c: char| !c.is_lowercase()));
    match end {
        Some(i) => (&text[..i], &text[i + 2..]),
        None => (text.strip_suffix('.').unwrap_or(text), ""),
    }
}

impl Core {
    pub(crate) fn read_news(&mut self) {
        // what was new stays marked while the app is open
        self.news_seen.get_or_insert(self.store.settings.news.clone());
        self.news_turned.clear();
        if let Some(newest) = all(self.packs.news()).first().map(|v| v.name.to_owned()).filter(|n| *n != self.store.settings.news) {
            self.store.settings.news = newest;
            self.store.save_settings();
        }
    }
    pub(crate) fn turn_news(&mut self, version: String) {
        match self.news_turned.iter().position(|v| *v == version) {
            Some(i) => drop(self.news_turned.remove(i)),
            None => self.news_turned.push(version),
        }
    }
    pub(crate) fn view_news(&self, s: &mut NewsState) {
        let versions = all(self.packs.news());
        s.unread = versions.first().is_some_and(|newest| newest.name != self.store.settings.news);
        let seen = self.news_seen.as_ref().unwrap_or(&self.store.settings.news);
        let unread = versions.iter().take_while(|v| v.name != seen).count();
        s.list.clear();
        for (i, v) in versions.iter().enumerate() {
            // the newest is open; the others say what they begin with, so that a few missed versions fit in one look
            let open = (i == 0) != self.news_turned.iter().any(|t| t == v.name);
            let day = crate::sync::from_iso(&format!("{}T12:00:00", v.day)).unwrap_or(self.now);
            let mut about = self.word(say::news_about(day, v.notes.len()));
            if !open {
                let first = parted(v.notes[0].text).0;
                about = format!("{about}\n{}", first.split_once(": ").map_or(first, |(what, _)| what));
            }
            s.list.push(Row {
                id: v.name.into(),
                title: self.word(say::news_version(v.name)),
                detail: about,
                badge: if i < unread { self.word(say::news_new()) } else { String::new() },
                selected: open,
                heading: true,
                ..Row::default()
            });
            if !open {
                continue;
            }
            let mut before = "feat";
            for (n, note) in v.notes.iter().enumerate() {
                let (title, detail) = parted(note.text);
                let over: Option<Say> = match note.kind {
                    kind if kind == before => None,
                    "fix" => Some(say::news_fixed()),
                    "perf" => Some(say::news_faster()),
                    "revert" => Some(say::news_taken_back()),
                    _ => None,
                };
                before = note.kind;
                s.list.push(Row {
                    id: format!("{}-{n}", v.name),
                    title: title.into(),
                    detail: detail.into(),
                    badge: over.map_or_else(String::new, |o| self.word(o)),
                    ..Row::default()
                });
            }
        }
    }
}
