//! Photos of a piano and its parts. The core only keeps what is known of each. The picture itself, a JPEG, goes to the device as a
//! record called image/ and the photo's id; it isn't given back at the start, because hundreds of them would fill the memory. The
//! app shows it straight from there, and hands it over once more (`Effect::Load`) when it has to be sent.

use super::activity::About;
use super::books::Photo;
use super::inspection::PARTS;
use crate::generated::{Choice, PhotoState, Row, Screen};
use crate::words::{Say, say};
use crate::{Core, Effect};

impl Core {
    /// Asks the app for photos of the part looked at, or of the whole piano.
    pub(crate) fn photo_ask(&mut self, camera: bool, whole: bool) {
        let part = if whole { String::new() } else { self.desk.part.clone() };
        let (piano, visit) = self.visit_on_desk();
        self.desk.photo_for = Photo { piano: piano.id.clone(), visit: visit.id.clone(), part, ..Photo::default() };
        self.desk.photo_trouble = None;
        self.desk_changed();
        self.effects.push(Effect::TakePhoto { camera });
    }
    /// No photo came of it: the person doesn't let this app use the camera, or what they picked can't be opened here. Nothing has to be
    /// said when they changed their mind.
    pub fn no_photo(&mut self, camera_refused: bool) {
        self.desk.photo_trouble = Some(if camera_refused { say::photo_no_camera() } else { say::photo_unreadable() });
        self.desk_changed();
        self.stale = true;
    }
    /// A photo the person took or picked, as a JPEG: at most `LARGEST` bytes, turned the right way up, and with nothing in it of
    /// where it was taken.
    pub fn photo(&mut self, jpeg: Vec<u8>) {
        if !self.has_begun() || self.desk.photo_for.piano.is_empty() || jpeg.is_empty() || jpeg.len() > Core::LARGEST_PHOTO {
            return;
        }
        let photo = Photo { at: self.now, ..self.desk.photo_for.clone() };
        let id = self.store.new_id();
        self.store.change(&id, |p: &mut Photo| *p = photo.clone());
        self.store.keep_image(&id, jpeg);
        self.log("photo", About { piano: &photo.piano, visit: &photo.visit, ..About::default() });
        self.stale = true;
    }
    /// The most bytes a photo may have. It goes to other devices over whatever connection there is.
    pub const LARGEST_PHOTO: usize = 600_000;

    pub(crate) fn photo_open(&mut self, id: &str) {
        self.desk.photo = id.to_owned();
        self.desk.ask_delete = false;
        self.desk_changed();
        if self.store.sounds.fetch.contains(&format!("image/{id}")) {
            let _ = self.fetch_now(&format!("image/{id}")); // the page shows an empty frame until it is here
        }
        self.effects.push(Effect::Open(Screen::Photo));
    }
    fn change_photo(&mut self, change: impl FnOnce(&mut Photo)) {
        let id = self.desk.photo.clone();
        if self.store.get::<Photo>(&id).is_some() {
            self.store.change(&id, change);
        }
    }
    pub(crate) fn photo_note(&mut self, note: String) {
        self.change_photo(|p| p.note = note);
    }
    pub(crate) fn photo_part(&mut self, part: String) {
        self.change_photo(|p| p.part = part);
    }
    pub(crate) fn photo_shared(&mut self, shared: bool) {
        self.change_photo(|p| p.shared = shared);
    }
    pub(crate) fn photo_ask_delete(&mut self, ask: bool) {
        self.desk.ask_delete = ask;
        self.desk_changed();
    }
    pub(crate) fn photo_delete(&mut self) {
        let id = std::mem::take(&mut self.desk.photo);
        self.store.remove_photo(&id);
        self.photo_ask_delete(false);
        self.effects.push(Effect::Back);
    }

    /// Photos, newest first, each by its part or by its day.
    pub(super) fn photo_rows(&self, which: impl Fn(&Photo) -> bool, by_part: bool) -> Vec<Row> {
        let mut all: Vec<(&String, &Photo)> = self.store.books.photos.iter().filter(|p| which(p.1)).collect();
        all.sort_by(|a, b| b.1.at.total_cmp(&a.1.at));
        let title = |p: &Photo| self.word(if by_part { say::part_name(known(&p.part)) } else { self.near(p.at) });
        all.into_iter().map(|(id, p)| Row { id: id.clone(), title: title(p), detail: p.note.clone(), ..Row::default() }).collect()
    }
    pub(super) fn view_photo(&self, s: &mut PhotoState) {
        s.camera = self.device.camera;
        s.has_trouble = self.desk.photo_trouble.is_some();
        s.trouble = self.desk.photo_trouble.as_ref().map_or(String::new(), |t| self.words.say(t));
        let Some(p) = self.store.get::<Photo>(&self.desk.photo) else { return };
        let piano = self.store.piano_by_id(&p.piano).map_or("", |p| &p.name);
        s.title = self.word(say::part_name(known(&p.part)));
        s.subtitle = self.word(say::two_facts(Say::Text(piano.into()), Say::Date(p.at)));
        s.one = vec![Row { id: self.desk.photo.clone(), title: s.title.clone(), detail: p.note.clone(), ..Row::default() }];
        s.note = p.note.clone();
        (s.can_share, s.shared) = (self.is_shared(&p.piano), p.shared);
        s.part = known(&p.part).into();
        s.part_options = std::iter::once("whole").chain(PARTS).map(|part| Choice { id: part.into(), title: self.word(say::part_name(part)), detail: String::new() }).collect();
        s.ask_delete = self.desk.ask_delete;
    }
}

/// A part this app has words for.
pub fn known(part: &str) -> &'static str {
    PARTS.into_iter().find(|p| *p == part).unwrap_or("whole")
}
