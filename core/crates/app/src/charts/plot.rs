//! Axes. Words on an axis are left out when they would touch their neighbour or leave the picture.

use crate::curves::IN_TUNE;
use crate::generated::{Ink, TypeRole};
use crate::ink::{Pen, Place};
use crate::wording;

/// Room left of a chart for its cents, above it, right of it, and below it for the key names.
const LEFT: f32 = 30.0;
const TOP: f32 = 6.0;
const RIGHT: f32 = 8.0;
const BOTTOM: f32 = 17.0;
/// Shortest chart that has room for words below it.
const LOW: f32 = 64.0;
/// Least distance between two words in a row.
const GAP: f32 = 7.0;
pub const FAINT: f32 = 0.55;
pub const BAND: f32 = 0.18;
/// The zone of "in tune" is drawn at least this far either way, so that it can be seen on any scale.
const THINNEST: f32 = 2.5;

/// About how wide words come out in the chart's type.
pub fn word_width(words: &str) -> f32 {
    words.chars().map(|c| if matches!(c, ' ' | '.' | ',' | 'l' | 'i' | 'I' | '/' | '\'') { 3.4 } else { 6.6 }).sum()
}
/// Small words of a chart.
pub fn words(pen: &mut Pen, ink: Ink, x: f32, y: f32, across: Place, down: Place, text: impl Into<String>) {
    pen.words(ink, TypeRole::Chart, x, y, across, down, text);
}
/// Words centred on `x`, moved just enough to stay inside.
pub fn words_inside(pen: &mut Pen, ink: Ink, x: f32, y: f32, down: Place, text: &str) {
    let half = word_width(text) / 2.0 + 2.0;
    let x = x.clamp(half.min(pen.width / 2.0), (pen.width - half).max(pen.width / 2.0));
    words(pen, ink, x, y, Place::Middle, down, text);
}
/// What an empty picture says.
pub fn nothing(pen: &mut Pen, text: &str) {
    say(pen, 0.0, pen.width, pen.height / 2.0, text);
}
/// Words in the middle of a stretch, with room made for them in what lies behind; on two lines when one is too short.
fn say(pen: &mut Pen, left: f32, right: f32, y: f32, text: &str) {
    let x = (left + right) / 2.0;
    let lines = if word_width(text) + 16.0 <= right - left || pen.height < 40.0 {
        vec![text]
    } else {
        let middle = text.len() / 2;
        let at = text.match_indices(' ').map(|m| m.0).min_by_key(|i| i.abs_diff(middle)).unwrap_or(text.len());
        vec![&text[..at], text[at..].trim_start()]
    };
    let wide = lines.iter().map(|l| word_width(l)).fold(0.0, f32::max) + 14.0;
    let tall = 16.0 * lines.len() as f32;
    pen.alpha(1.0).fill(Ink::Surface, x - wide / 2.0, y - tall / 2.0 - 1.0, wide, tall + 2.0, 4.0);
    for (i, line) in lines.iter().enumerate() {
        words(pen, Ink::TextMuted, x, y - tall / 2.0 + 8.0 + 16.0 * i as f32, Place::Middle, Place::Middle, *line);
    }
}

pub struct Plot {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    x: (f64, f64),
    y: (f64, f64),
}
impl Plot {
    /// A chart with the keyboard along the bottom.
    pub fn over_keys(pen: &Pen, low: f64, high: f64) -> Plot {
        let room = if pen.height < LOW { 3.0 } else { BOTTOM };
        Plot { left: LEFT, right: pen.width - RIGHT, top: TOP, bottom: pen.height - room, x: (0.0, 89.0), y: (low, high) }
    }
    pub fn new(pen: &Pen, left: f32, x: (f64, f64), y: (f64, f64)) -> Plot {
        Plot { left, ..Plot { x, ..Plot::over_keys(pen, y.0, y.1) } }
    }
    pub fn x(&self, v: f64) -> f32 {
        self.left + ((v - self.x.0) / (self.x.1 - self.x.0)) as f32 * (self.right - self.left)
    }
    pub fn y(&self, v: f64) -> f32 {
        self.bottom - ((v - self.y.0) / (self.y.1 - self.y.0)) as f32 * (self.bottom - self.top)
    }
    /// The same, held at the edge when it is outside.
    pub fn y_held(&self, v: f64) -> f32 {
        self.y(v.clamp(self.y.0, self.y.1))
    }
    pub fn holds(&self, v: f64) -> bool {
        (self.y.0..=self.y.1).contains(&v)
    }
    /// Width of one key.
    pub fn step(&self) -> f32 {
        self.x(2.0) - self.x(1.0)
    }

    /// Names the C's along the bottom, with hairlines up from them.
    pub fn key_axis(&self, pen: &mut Pen) {
        let mut last = f32::NEG_INFINITY;
        for n in (4..=88).step_by(12) {
            let x = self.x(f64::from(n));
            pen.alpha(FAINT).line(Ink::Line, 1.0, &[(x, self.top), (x, self.bottom)]);
            pen.alpha(1.0);
            let name = wording::name(n);
            let half = word_width(&name) / 2.0;
            if pen.height >= LOW && x - half > last + GAP && x + half <= pen.width {
                words(pen, Ink::TextMuted, x, pen.height, Place::Middle, Place::End, name);
                last = x + half;
            }
        }
    }
    /// Marks values on the left, as many as have room, with hairlines across.
    pub fn value_axis(&self, pen: &mut Pen, steps: &[f64], write: impl Fn(f64) -> String) {
        let scale = (self.bottom - self.top) as f64 / (self.y.1 - self.y.0);
        // a tall chart has fewer lines than would fit
        let rows = f64::from(17.0 + (pen.height - 110.0) * 0.08).clamp(17.0, 32.0);
        let step = steps.iter().copied().find(|s| s * scale >= rows).unwrap_or(steps[steps.len() - 1]);
        let mut v = (self.y.0 / step).ceil() * step;
        while v <= self.y.1 + 1e-9 {
            self.mark(pen, v, &write(v));
            v += step;
        }
    }
    pub fn mark(&self, pen: &mut Pen, v: f64, text: &str) {
        let y = self.y(v);
        pen.alpha(if v.abs() < 1e-9 { 1.0 } else { FAINT }).line(Ink::Line, 1.0, &[(self.left, y), (self.right, y)]);
        pen.alpha(1.0);
        // half a line of words has to fit above and below
        let y = y.clamp(6.0, pen.height - 6.0);
        words(pen, Ink::TextMuted, self.left - 5.0, y, Place::End, Place::Middle, text);
    }
    /// The zone where a key counts as in tune, around a curve.
    pub fn band(&self, pen: &mut Pen, curve: &[f64; 88]) {
        let half = (self.y(0.0) - self.y(IN_TUNE)).max(THINNEST);
        let edge = |by: f32| curve.iter().enumerate().map(move |(i, v)| (self.x(i as f64 + 1.0), (self.y(*v) + by).clamp(self.top, self.bottom)));
        let points: Vec<(f32, f32)> = edge(-half).chain(edge(half).rev()).collect();
        pen.alpha(BAND).shape(Ink::Good, &points);
        pen.alpha(1.0);
    }
    pub fn curve(&self, pen: &mut Pen, ink: Ink, width: f32, dash: f32, curve: &[f64; 88]) {
        let points: Vec<(f32, f32)> = curve.iter().enumerate().map(|(i, v)| (self.x(i as f64 + 1.0), self.y_held(*v))).collect();
        pen.dashed(ink, width, dash, &points);
    }
    /// The same around zero.
    pub fn flat_band(&self, pen: &mut Pen) {
        let half = (self.y(0.0) - self.y(IN_TUNE)).max(THINNEST);
        pen.alpha(BAND).fill(Ink::Good, self.left, self.y(0.0) - half, self.right - self.left, 2.0 * half, 2.0);
        pen.alpha(1.0);
    }
    /// What an empty chart says.
    pub fn nothing(&self, pen: &mut Pen, text: &str) {
        say(pen, self.left, self.right, (self.top + self.bottom) / 2.0, text);
    }
    /// A small triangle at the edge for a dot that lies outside.
    pub fn beyond(&self, pen: &mut Pen, ink: Ink, x: f32, above: bool) {
        let (y, d) = if above { (self.top, 6.0) } else { (self.bottom, -6.0) };
        pen.shape(ink, &[(x, y), (x - 4.0, y + d), (x + 4.0, y + d)]);
    }
}

/// The key under a tap in a chart over the keyboard.
pub fn key_at(x: f64, width: f32) -> Option<u8> {
    let at = (x as f32 * width - LEFT) / (width - LEFT - RIGHT) * 89.0;
    (0.0..=89.0).contains(&at).then(|| at.round().clamp(1.0, 88.0) as u8)
}
/// Limits for a chart of cents that hold these values, on round numbers.
pub fn cents_range(values: impl Iterator<Item = f64>, least: f64, most: f64) -> (f64, f64) {
    let (low, high) = values.fold((-least, least), |(a, b), v| (a.min(v), b.max(v)));
    let step = if high - low > 60.0 { 10.0 } else { 5.0 };
    (((low.max(-most)) / step).floor() * step, ((high.min(most)) / step).ceil() * step)
}
pub const CENT_STEPS: [f64; 6] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
pub fn whole_cents(v: f64) -> String {
    wording::signed(v, 0)
}
