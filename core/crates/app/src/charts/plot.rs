//! Axes. Words on an axis are left out when they would touch their neighbour or leave the picture.

use crate::curves::IN_TUNE;
use crate::generated::{Ink, TypeRole};
use crate::ink::{Pen, Place};
use crate::words::{Say, signed};

/// Room left of a chart for its cents, above it, right of it, and below it for the key names.
const LEFT: f32 = 30.0;
pub const TOP: f32 = 6.0;
const RIGHT: f32 = 8.0;
pub const BOTTOM: f32 = 17.0;
/// Shortest chart that has room for words below it.
pub const LOW: f32 = 64.0;
/// Least distance between two words in a row.
const GAP: f32 = 7.0;
pub const FAINT: f32 = 0.55;
pub const BAND: f32 = 0.18;
/// The zone of "in tune" is drawn at least this far either way, so that it can be seen on any scale.
const THINNEST: f32 = 2.5;

/// About how wide words come out in the chart's type.
pub fn word_width(words: &str) -> f32 {
    let wide = |c: char| match c {
        ' ' | '.' | ',' | 'l' | 'i' | 'I' | '/' | '\'' => 3.4,
        // marks over other letters, and those that only say which way words run
        '\u{300}'..='\u{36f}' | '\u{591}'..='\u{5bd}' | '\u{64b}'..='\u{65f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => 0.0,
        '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{d7ff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ff60}' => 11.0,
        _ => 6.6,
    };
    words.chars().map(wide).sum()
}
/// Small words of a chart.
pub fn words(pen: &mut Pen, ink: Ink, x: f32, y: f32, across: Place, down: Place, text: Say) {
    let text = pen.word(text);
    put(pen, ink, x, y, across, down, text);
}
/// The same for words that were measured first.
pub fn put(pen: &mut Pen, ink: Ink, x: f32, y: f32, across: Place, down: Place, text: String) {
    pen.words(ink, TypeRole::Chart, x, y, across, down, text);
}
/// This far from both ends of a stretch that starts at 0, or in its middle where that is too short: while a screen is laid out, a
/// drawing can be a few points wide or high.
pub fn within(v: f32, all: f32, edge: f32) -> f32 {
    let edge = edge.min(all / 2.0);
    v.clamp(edge, all - edge)
}
/// Words centred on `x`, moved just enough to stay inside.
pub fn words_inside(pen: &mut Pen, ink: Ink, x: f32, y: f32, down: Place, text: Say) {
    let text = pen.word(text);
    let half = word_width(&text) / 2.0 + 2.0;
    let x = within(x, pen.width, half);
    put(pen, ink, x, y, Place::Middle, down, text);
}
/// What an empty picture says.
pub fn nothing(pen: &mut Pen, text: Say) {
    in_the_middle(pen, 0.0, pen.width, pen.height / 2.0, text);
}
/// Words in the middle of a stretch, with room made for them in what lies behind; on two lines when one is too short.
fn in_the_middle(pen: &mut Pen, left: f32, right: f32, y: f32, text: Say) {
    let text = pen.word(text);
    let text = text.as_str();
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
        put(pen, Ink::TextMuted, x, y - tall / 2.0 + 8.0 + 16.0 * i as f32, Place::Middle, Place::Middle, (*line).to_owned());
    }
}

pub struct Plot {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    x: (f64, f64),
    y: (f64, f64),
    zoomed: bool,
}
impl Plot {
    /// A chart with the keyboard along the bottom.
    pub fn over_keys(pen: &mut Pen, low: f64, high: f64) -> Plot {
        Plot::new(pen, LEFT, (0.0, 89.0), (low, high))
    }
    pub fn new(pen: &mut Pen, left: f32, x: (f64, f64), y: (f64, f64)) -> Plot {
        let room = if pen.height < LOW { 3.0 } else { BOTTOM };
        Plot::inside(pen, (left, TOP, pen.width - RIGHT, pen.height - room), x, y)
    }
    /// A chart in this part of the picture: left, top, right, bottom. A zoomed one shows a part of what it holds.
    pub fn inside(pen: &mut Pen, area: (f32, f32, f32, f32), x: (f64, f64), y: (f64, f64)) -> Plot {
        pen.area = area;
        let part = |whole: (f64, f64), share: (f64, f64)| (whole.0 + (whole.1 - whole.0) * share.0, whole.0 + (whole.1 - whole.0) * share.1);
        let zoomed = pen.view != crate::ink::View::WHOLE;
        Plot { left: area.0, top: area.1, right: area.2, bottom: area.3, x: part(x, pen.view.x), y: part(y, pen.view.y), zoomed }
    }
    pub fn x(&self, v: f64) -> f32 {
        self.left + ((v - self.x.0) / (self.x.1 - self.x.0)) as f32 * (self.right - self.left)
    }
    pub fn y(&self, v: f64) -> f32 {
        self.bottom - ((v - self.y.0) / (self.y.1 - self.y.0)) as f32 * (self.bottom - self.top)
    }
    /// The same, held at the edge when it is outside. A zoomed chart runs on past its edge, where the pen stops.
    pub fn y_held(&self, v: f64) -> f32 {
        if self.zoomed { self.y(v).clamp(-1e4, 1e4) } else { self.y(v.clamp(self.y.0, self.y.1)) }
    }
    /// This spot across the chart is in view.
    pub fn shows(&self, x: f64) -> bool {
        (self.x.0..=self.x.1).contains(&x)
    }
    pub fn holds(&self, v: f64) -> bool {
        (self.y.0..=self.y.1).contains(&v)
    }
    /// Width of one key.
    pub fn step(&self) -> f32 {
        self.x(2.0) - self.x(1.0)
    }

    /// Names the C's along the bottom, with hairlines up from them, and more keys when they are far apart.
    pub fn key_axis(&self, pen: &mut Pen) {
        let mut last = f32::NEG_INFINITY;
        let every = [1, 3, 6].into_iter().find(|e| self.step() * *e as f32 >= 30.0).unwrap_or(12);
        for n in (1..=88).filter(|n| (n + 8) % every == 0 && self.shows(f64::from(*n))) {
            let x = self.x(f64::from(n));
            pen.alpha(FAINT).line(Ink::Line, 1.0, &[(x, self.top), (x, self.bottom)]);
            pen.alpha(1.0);
            let name = pen.word(Say::Key(n as u8));
            let half = word_width(&name) / 2.0;
            if pen.height >= LOW && x - half > last + GAP && x + half <= pen.width {
                put(pen, Ink::TextMuted, x, pen.height, Place::Middle, Place::End, name);
                last = x + half;
            }
        }
    }
    /// Marks values on the left, as many as have room, with hairlines across.
    pub fn value_axis(&self, pen: &mut Pen, steps: &[f64], write: impl Fn(f64) -> Say) {
        let scale = (self.bottom - self.top) as f64 / (self.y.1 - self.y.0);
        // a tall chart has fewer lines than would fit
        let rows = f64::from(17.0 + (pen.height - 110.0) * 0.08).clamp(17.0, 32.0);
        let step = steps.iter().copied().find(|s| s * scale >= rows).unwrap_or(steps[steps.len() - 1]);
        let mut v = (self.y.0 / step).ceil() * step;
        while v <= self.y.1 + 1e-9 {
            self.mark(pen, v, write(v));
            v += step;
        }
    }
    /// Marks values along the bottom, as many as have room, with hairlines up from them.
    pub fn across_axis(&self, pen: &mut Pen, steps: &[f64], write: impl Fn(f64) -> Say) {
        let scale = f64::from(self.right - self.left) / (self.x.1 - self.x.0);
        let step = steps.iter().copied().find(|s| s * scale >= 58.0).unwrap_or(steps[steps.len() - 1]);
        let mut last = f32::NEG_INFINITY;
        let (from, to) = ((self.x.0 / step - 1e-9).ceil() as i64, (self.x.1 / step + 1e-9).floor() as i64);
        for i in from..=to {
            let x = self.x(i as f64 * step);
            pen.alpha(FAINT).line(Ink::Line, 1.0, &[(x, self.top), (x, self.bottom)]);
            pen.alpha(1.0);
            let text = pen.word(write(i as f64 * step));
            let half = word_width(&text) / 2.0;
            let at = x.min(pen.width - half - 1.0).max(half + 1.0);
            if pen.height >= LOW && at - half > last + GAP {
                put(pen, Ink::TextMuted, at, pen.height, Place::Middle, Place::End, text);
                last = at + half;
            }
        }
    }
    pub fn mark(&self, pen: &mut Pen, v: f64, text: Say) {
        let y = self.y(v);
        pen.alpha(if v.abs() < 1e-9 { 1.0 } else { FAINT }).line(Ink::Line, 1.0, &[(self.left, y), (self.right, y)]);
        pen.alpha(1.0);
        // half a line of words has to fit above and below
        let y = within(y, pen.height, 6.0);
        words(pen, Ink::TextMuted, self.left - 5.0, y, Place::End, Place::Middle, text);
    }
    /// The zone where a key counts as in tune, around a curve.
    pub fn band(&self, pen: &mut Pen, curve: &[f64; 88]) {
        let half = (self.y(0.0) - self.y(IN_TUNE)).max(THINNEST);
        let edge = |by: f32| curve.iter().enumerate().map(move |(i, v)| (self.x(i as f64 + 1.0), (self.y_held(*v) + by).max(if self.zoomed { -1e4 } else { self.top }).min(if self.zoomed { 1e4 } else { self.bottom })));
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
    pub fn nothing(&self, pen: &mut Pen, text: Say) {
        in_the_middle(pen, self.left, self.right, (self.top + self.bottom) / 2.0, text);
    }
    /// A small triangle at the edge for a dot that lies outside.
    pub fn beyond(&self, pen: &mut Pen, ink: Ink, x: f32, above: bool) {
        if self.zoomed {
            return;
        }
        let (y, d) = if above { (self.top, 6.0) } else { (self.bottom, -6.0) };
        pen.shape(ink, &[(x, y), (x - 4.0, y + d), (x + 4.0, y + d)]);
    }
}

/// Limits for a chart of cents that hold these values, on round numbers.
pub fn cents_range(values: impl Iterator<Item = f64>, least: f64, most: f64) -> (f64, f64) {
    let (low, high) = values.fold((-least, least), |(a, b), v| (a.min(v), b.max(v)));
    let step = if high - low > 60.0 { 10.0 } else { 5.0 };
    (((low.max(-most)) / step).floor() * step, ((high.min(most)) / step).ceil() * step)
}
pub const CENT_STEPS: [f64; 9] = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
/// Whole cents, unless a zoomed chart marks parts of one.
pub fn few_cents(v: f64) -> Say {
    Say::Number(signed(v, usize::from((v - v.round()).abs() > 0.01)))
}
