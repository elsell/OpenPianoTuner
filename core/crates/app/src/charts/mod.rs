//! Every picture of the app. A picture that moves is worked out at each tick and sent when it differs from the last; a chart
//! is drawn again only when what it shows or the room it has changed.

mod curves;
pub mod keyboard;
pub mod live;
mod parts;
mod piano;
mod plot;
pub mod signal;

use crate::Core;
use crate::generated::{Drawing, Ink, Tone};
use crate::ink::{Pen, Picture};
use curves::Hit;
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// The colour of a tone.
pub fn ink(tone: Tone) -> Ink {
    match tone {
        Tone::Plain => Ink::Text,
        Tone::Secondary => Ink::TextSecondary,
        Tone::Muted => Ink::TextMuted,
        Tone::Accent => Ink::Accent,
        Tone::Good => Ink::Good,
        Tone::Near => Ink::Near,
        Tone::Off => Ink::Off,
    }
}

struct Showing {
    width: f32,
    height: f32,
    /// What the last picture showed, for charts.
    stamp: u64,
    /// Where the graph is inside its axes: left, top, right, bottom.
    area: (f32, f32, f32, f32),
    picture: Option<Picture>,
}

#[derive(Default)]
pub struct Charts {
    showing: BTreeMap<u8, (Drawing, Showing)>,
    pub signal: signal::Signal,
    /// How far the waves are scaled up now.
    pub waves: live::WaveScale,
    /// Where the dots of the client's plot and of the tuning curve are.
    client_hits: Vec<Hit>,
    curve_hits: Vec<Hit>,
}
impl Charts {
    pub fn place(&mut self, drawing: Drawing, width: f32, height: f32) {
        if width < 1.0 || height < 1.0 {
            self.showing.remove(&(drawing as u8));
        } else if self.showing.get(&(drawing as u8)).is_none_or(|s| s.1.width != width || s.1.height != height) {
            self.showing.insert(drawing as u8, (drawing, Showing { width, height, stamp: 0, area: (0.0, 0.0, width, height), picture: None }));
        }
    }
    /// Draws this one again even if nothing in it changed.
    pub fn again(&mut self, d: Drawing) {
        if let Some((_, s)) = self.showing.get_mut(&(d as u8)) {
            s.stamp = 0;
        }
    }
    pub fn all_again(&mut self) {
        for (_, s) in self.showing.values_mut() {
            s.stamp = 0;
        }
    }
    /// A spot of the picture as a share of the graph inside its axes, from the left and from the bottom, and how many graphs
    /// wide and high the picture is.
    pub fn inside(&self, d: Drawing, x: f64, y: f64) -> Option<(f64, f64, f64, f64)> {
        let s = &self.showing.get(&(d as u8))?.1;
        let (l, t, r, b) = s.area;
        let (wide, high) = (f64::from(s.width / (r - l).max(1.0)), f64::from(s.height / (b - t).max(1.0)));
        let at = |v: f64, size: f32, from: f32, times: f64| (v - f64::from(from / size)) * times;
        Some((at(x, s.width, l, wide).clamp(0.0, 1.0), (1.0 - at(y, s.height, t, high)).clamp(0.0, 1.0), wide, high))
    }
    /// The part of a piano under a tap on its picture.
    pub fn part_at(&self, kind: crate::store::Kind, x: f64, y: f64) -> Option<&'static str> {
        self.showing.get(&(Drawing::PianoParts as u8)).map(|(_, s)| piano::part_at(kind, (s.width, s.height), s.area, x, y))
    }
    fn is_showing(&self, drawing: Drawing) -> bool {
        self.showing.contains_key(&(drawing as u8))
    }
    /// The strike whose dot is nearest to a tap, if one is near enough.
    pub fn client_hit(&self, x: f64, y: f64) -> Option<(String, u8)> {
        self.hit(Drawing::ClientPlot, &self.client_hits, x, y, 28.0)
    }
    pub fn curve_hit(&self, x: f64, y: f64, near: f32) -> Option<(String, u8)> {
        self.hit(Drawing::TuneCurve, &self.curve_hits, x, y, near)
    }
    fn hit(&self, d: Drawing, hits: &[Hit], x: f64, y: f64, near: f32) -> Option<(String, u8)> {
        let s = &self.showing.get(&(d as u8))?.1;
        let (x, y) = (x as f32 * s.width, y as f32 * s.height);
        let far = |h: &&Hit| (h.0 - x).hypot(h.1 - y);
        hits.iter().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|h| far(h) < near).map(|h| (h.2.clone(), h.3))
    }
}

/// What a chart shows, boiled down to one number; None for a picture that moves by itself. A change of language draws them all again.
fn stamp(core: &Core, d: Drawing) -> Option<u64> {
    let mut h = DefaultHasher::new();
    let strikes = core.store.revision;
    let targets = core.curves.revision;
    let set = &core.store.settings;
    match d {
        Drawing::Meter | Drawing::Trace | Drawing::TraceBig | Drawing::BeatWave | Drawing::BeatWaveBig | Drawing::CheckWave | Drawing::OctaveWave | Drawing::Level => return None,
        Drawing::Waveform | Drawing::Filtered | Drawing::Spectrum | Drawing::Spectrogram | Drawing::Onsets => return None,
        Drawing::Keyboard if core.tab == crate::Screen::Check => (core.check.key, core.current_check().map(|c| c.lower), 1u8).hash(&mut h),
        Drawing::Keyboard => (strikes, targets, core.tune.key, core.tune.held_key(), core.timing.revision).hash(&mut h),
        Drawing::TuneCurve => {
            let t = &core.tune;
            let follow = t.following.and(t.shown.cents).map(|c| (c * 20.0) as i64);
            (strikes, targets, t.key, follow, raise_stamp(core)).hash(&mut h);
        }
        Drawing::TimeChart => (core.timing.revision, core.tune.key).hash(&mut h),
        Drawing::SweepKeyboard => (core.sweep.revision, core.sweep.key).hash(&mut h),
        Drawing::Inharmonicity | Drawing::Stiffness | Drawing::SweepCurve => (core.curves.live_is_current(&core.store), strikes, targets, core.sweep.revision, &core.store.aims().curve).hash(&mut h),
        Drawing::CheckGauge | Drawing::CheckChart => (core.check.revision, targets).hash(&mut h),
        Drawing::OctaveScale => (core.octaves.revision(), targets).hash(&mut h),
        Drawing::ClientPlot | Drawing::ClientKeyboard => (strikes, targets, core.client.revision, core.client_visit(), &set.client_view, core.client.playing_strike()).hash(&mut h),
        Drawing::MethodCurves => (core.compared.revision, targets, set.sweep_on_curves, strikes, core.sweep.pass as u8).hash(&mut h),
        Drawing::TemperamentCurves => (targets, &core.store.aims().temperament).hash(&mut h),
        Drawing::RaiseCurves => (strikes, targets, &core.store.aims().raise, &core.store.aims().cap, raise_stamp(core)).hash(&mut h),
        Drawing::LastTuning => core.last.revision.hash(&mut h),
        Drawing::OctaveKeys => {} // always the same
        Drawing::Earnings => (core.store.books.revision, core.today()).hash(&mut h),
        Drawing::InvoicePage | Drawing::PayCode => (core.store.books.revision, core.desk.revision(), core.today(), core.store.revision).hash(&mut h),
        Drawing::PianoParts => (strikes, targets, core.store.books.revision, core.desk.revision()).hash(&mut h),
        Drawing::Partials => core.tune.partials.as_ref().map(|p| (p.0, p.1.fundamental.to_bits(), p.1.partials.len())).hash(&mut h),
        Drawing::SelfCheckKeyboard => core.self_check.as_ref().map(|c| (c.key(), c.skipped.len())).hash(&mut h),
    }
    Some(h.finish().max(1))
}
fn raise_stamp(core: &Core) -> u64 {
    core.curves.raise.as_ref().map_or(0, |r| r.over.iter().fold(1, |a, v| a ^ v.to_bits().rotate_left(7)))
}

fn draw_one(core: &mut Core, d: Drawing, pen: &mut Pen) {
    match d {
        Drawing::Meter => live::meter(pen, &core.tune, &core.strings_shown()),
        Drawing::Trace | Drawing::TraceBig => live::trace(pen, &mut core.tune.trace, core.now),
        Drawing::BeatWave | Drawing::BeatWaveBig | Drawing::OctaveWave => live::wave(pen, core, None),
        Drawing::CheckWave => {
            let expected = core.current_check().map(|c| c.expected);
            live::wave(pen, core, expected);
        }
        Drawing::Level => live::level(pen, core),
        Drawing::Keyboard => keyboard::tune(pen, core),
        Drawing::SweepKeyboard => keyboard::sweep(pen, core),
        Drawing::ClientKeyboard => keyboard::client(pen, core),
        Drawing::SelfCheckKeyboard => keyboard::self_check(pen, core),
        Drawing::OctaveKeys => keyboard::octave(pen),
        Drawing::TuneCurve => core.charts.curve_hits = curves::tune(pen, core),
        Drawing::TimeChart => parts::times(pen, core),
        Drawing::Inharmonicity => curves::stiffness(pen, core),
        Drawing::Stiffness => curves::stiffness_and_curve(pen, core),
        Drawing::SweepCurve => curves::sweep(pen, core),
        Drawing::CheckGauge => parts::check_gauge(pen, core),
        Drawing::CheckChart => parts::check_chart(pen, core),
        Drawing::OctaveScale => parts::octave_scale(pen, core),
        Drawing::ClientPlot => core.charts.client_hits = curves::client(pen, core),
        Drawing::MethodCurves => curves::methods(pen, core),
        Drawing::TemperamentCurves => curves::temperaments(pen, core),
        Drawing::RaiseCurves => curves::raises(pen, core),
        Drawing::LastTuning => curves::last_tuning(pen, core),
        Drawing::PianoParts => piano::parts(pen, core),
        Drawing::Earnings => parts::earnings(pen, core),
        Drawing::InvoicePage => core.draw_invoice(pen),
        Drawing::PayCode => parts::pay_code(pen, core),
        Drawing::Waveform => signal::waveform(pen, core),
        Drawing::Filtered => signal::filtered(pen, core),
        Drawing::Spectrum => signal::spectrum(pen, core),
        Drawing::Spectrogram => signal::spectrogram(pen, core),
        Drawing::Partials => signal::partials(pen, core),
        Drawing::Onsets => signal::onsets(pen, core),
    }
}

/// The pictures that are showing and changed.
pub fn draw(core: &mut Core) -> Vec<Picture> {
    signal::listen(core);
    let places: Vec<(Drawing, f32, f32, u64)> = core.charts.showing.values().map(|(d, s)| (*d, s.width, s.height, s.stamp)).collect();
    let mut out = Vec::new();
    for (d, w, h, last) in places {
        let stamp = stamp(core, d);
        if stamp == Some(last) || (stamp.is_none() && last != 0 && !signal::is_due(core, d)) {
            continue;
        }
        let mut pen = Pen::new(w, h, core.words.clone());
        pen.view = core.graphs.view(d);
        draw_one(core, d, &mut pen);
        let area = pen.area;
        let picture = pen.finish(d);
        let Some((_, showing)) = core.charts.showing.get_mut(&(d as u8)) else { continue };
        showing.stamp = stamp.unwrap_or(1);
        showing.area = area;
        if showing.picture.as_ref() != Some(&picture) {
            showing.picture = Some(picture.clone());
            out.push(picture);
        }
    }
    out
}
