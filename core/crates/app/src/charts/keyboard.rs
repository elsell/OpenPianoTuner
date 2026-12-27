//! The piano's keyboard: which keys are read, how close they are, and which one is meant.

use super::ink;
use super::plot::{within, word_width};
use crate::generated::{Ink, Screen, TypeRole};
use crate::ink::{Pen, Place};
use crate::sweep::Quality;
use crate::words::Say;
use crate::{Core, self_check};

const WHITE: usize = 52;
/// Share of the height a black key takes, and of a white key's width.
const BLACK_HEIGHT: f32 = 0.62;
const BLACK_WIDTH: f32 = 0.66;
/// Colour lies thinner on a white key, so that the black ones stand out in any colour.
const WHITE_STRENGTH: f32 = 0.62;
/// Room under the keys for the mark of the one that is meant.
const MARK: f32 = 7.0;

pub fn is_black(n: u8) -> bool {
    matches!((n - 1) % 12, 1 | 4 | 6 | 9 | 11)
}
/// How many white keys lie left of a key.
fn whites_before(n: u8) -> usize {
    (1..n).filter(|n| !is_black(*n)).count()
}

/// How one key looks: a colour, and how strong it is.
#[derive(Clone, Copy, Default)]
struct Paint {
    fill: Option<(Ink, f32)>,
    dot: Option<Ink>,
}

struct Keys {
    /// Left edge, width and height of each key.
    boxes: Vec<(f32, f32, f32)>,
    height: f32,
}
impl Keys {
    fn new(width: f32, height: f32) -> Keys {
        let step = width / WHITE as f32;
        let boxes = (1..=88)
            .map(|n| {
                let x = whites_before(n) as f32 * step;
                if is_black(n) { (x - step * BLACK_WIDTH / 2.0, step * BLACK_WIDTH, height * BLACK_HEIGHT) } else { (x, step, height) }
            })
            .collect();
        Keys { boxes, height }
    }
    fn middle(&self, n: u8) -> f32 {
        let (x, w, _) = self.boxes[usize::from(n) - 1];
        x + w / 2.0
    }
    fn draw(&self, pen: &mut Pen, paint: impl Fn(u8) -> Paint) {
        let gap = if pen.width > 600.0 { 1.0 } else { 0.7 };
        for n in (1..=88).filter(|n| !is_black(*n)) {
            let (x, w, h) = self.boxes[usize::from(n) - 1];
            let p = paint(n);
            let (color, alpha) = p.fill.unwrap_or((Ink::SurfaceSunken, 1.0));
            pen.alpha(1.0).fill(Ink::SurfaceSunken, x + gap / 2.0, 0.0, w - gap, h, 1.5);
            pen.alpha(alpha * WHITE_STRENGTH).fill(color, x + gap / 2.0, 0.0, w - gap, h, 1.5);
        }
        for n in (1..=88).filter(|n| is_black(*n)) {
            let (x, w, h) = self.boxes[usize::from(n) - 1];
            // a rim in the panel's colour keeps black keys apart from their neighbours
            pen.alpha(1.0).fill(Ink::Surface, x - 0.7, 0.0, w + 1.4, h + 0.7, 1.5);
            let (color, alpha) = paint(n).fill.unwrap_or((Ink::TextSecondary, 0.85));
            pen.fill(Ink::Surface, x, 0.0, w, h, 1.0);
            pen.alpha(alpha).fill(color, x, 0.0, w, h, 1.0);
            // coloured black keys stay the stronger ones
            pen.alpha(0.22).fill(Ink::Text, x, 0.0, w, h, 1.0);
        }
        pen.alpha(1.0);
        for n in 1..=88 {
            if let Some(color) = paint(n).dot {
                let (_, w, h) = self.boxes[usize::from(n) - 1];
                let r = (w * 0.3).clamp(1.4, 3.0);
                pen.dot(Ink::Surface, self.middle(n), h - r - 2.0, r + 0.9);
                pen.dot(color, self.middle(n), h - r - 2.0, r);
            }
        }
    }
    /// Points at a key from below, and frames it.
    fn mark(&self, pen: &mut Pen, n: u8) {
        let (x, w, h) = self.boxes[usize::from(n) - 1];
        pen.alpha(1.0).outline(Ink::Text, 1.5, x - 0.3, 0.8, w + 0.6, h - 0.8, 1.5);
        let m = within(self.middle(n), pen.width, 4.0);
        pen.shape(Ink::Text, &[(m, self.height + 1.5), (m - 4.0, self.height + MARK), (m + 4.0, self.height + MARK)]);
    }
    /// Its name, under the mark.
    fn name(&self, pen: &mut Pen, n: u8) {
        let name = pen.word(Say::Key(n));
        let half = word_width(&name);
        let x = within(self.middle(n), pen.width, half);
        pen.words(Ink::Accent, TypeRole::Value, x, pen.height, Place::Middle, Place::End, name);
    }
}
fn keys(pen: &Pen) -> Keys {
    Keys::new(pen.width, pen.height - MARK)
}

/// The key under a tap, from its place in the picture, 0 to 1 each way.
pub fn key_at(x: f64, y: f64) -> u8 {
    let keys = Keys::new(1.0, 1.0);
    let under = |n: &u8| {
        let (left, w, h) = keys.boxes[usize::from(*n) - 1];
        (left..left + w).contains(&(x as f32)) && y as f32 <= h
    };
    (1..=88).filter(|n| is_black(*n)).find(under).unwrap_or_else(|| {
        let white = ((x * WHITE as f64) as usize).min(WHITE - 1);
        (1..=88).filter(|n| !is_black(*n)).nth(white).unwrap_or(1)
    })
}

/// The key a sliding finger is at, 0 to 1 across and as far up or down as it likes: black and white keys alike get their
/// turn. The key it was at keeps it a little past its own edges, so that a finger lying still picks one key and not two by turns.
pub fn key_beside(x: f64, was: u8) -> u8 {
    let keys = Keys::new(1.0, 1.0);
    let x = x.clamp(0.0, 1.0) as f32;
    let (left, w, _) = keys.boxes[usize::from(was) - 1];
    if (x - left - w / 2.0).abs() <= w / 2.0 + 0.1 / WHITE as f32 {
        return was;
    }
    let far = |n: &u8| (keys.middle(*n) - x).abs();
    (1..=88).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(was)
}

/// Every key coloured by how close it is; on Check, the two keys of the interval.
pub fn tune(pen: &mut Pen, core: &Core) {
    let k = keys(pen);
    if core.tab == Screen::Check {
        let lower = core.current_check().map(|c| c.lower.number() as u8);
        k.draw(pen, |n| Paint { fill: (n == core.check.key || Some(n) == lower).then_some((Ink::Accent, 1.0)), dot: None });
        return k.mark(pen, core.check.key);
    }
    let strikes = core.store.by_key(&core.store.visit().id);
    let held = core.tune.held_key();
    k.draw(pen, |n| {
        let tone = strikes.get(&n).and_then(|k| k.best()).map(|s| ink(core.curves.strike_tone(s)));
        let waiting = (held == Some(n) && tone.is_none()).then_some(Ink::Accent);
        Paint { fill: tone.or(waiting).map(|i| (i, 0.9)), dot: core.timing.difficult.contains(&n).then_some(Ink::Near) }
    });
    k.mark(pen, core.tune.key);
}
pub fn sweep(pen: &mut Pen, core: &Core) {
    let k = keys(pen);
    k.draw(pen, |n| {
        let fill = core.sweep.keys.get(&n).and_then(|k| match k.quality {
            Quality::Waiting => None,
            Quality::Good => Some((Ink::Good, 0.9)),
            Quality::Weak => Some((Ink::Near, 0.9)),
            Quality::PitchOnly => Some((Ink::Good, 0.45)),
            Quality::Skipped => Some((Ink::Off, 0.35)),
        });
        Paint { fill, dot: None }
    });
    k.mark(pen, core.sweep.key);
}
pub fn client(pen: &mut Pen, core: &Core) {
    let k = keys(pen);
    let strikes = core.store.by_key(&core.client_visit());
    k.draw(pen, |n| Paint { fill: strikes.get(&n).and_then(|k| core.client_tone(k)).map(|t| (ink(t), 0.9)), dot: None });
    if let Some(n) = core.client.playing_key().or(core.client.heard) {
        k.mark(pen, n);
    }
}
/// An octave to start with: A3 and A4, lit and named.
pub fn octave(pen: &mut Pen) {
    let k = Keys::new(pen.width, pen.height - MARK - 20.0);
    let lit = [37, 49];
    k.draw(pen, |n| Paint { fill: lit.contains(&n).then_some((Ink::Accent, 1.0)), dot: None });
    for n in lit {
        k.mark(pen, n);
        k.name(pen, n);
    }
}
/// The key to press, lit, with its name; the other keys of the check are hinted at.
pub fn self_check(pen: &mut Pen, core: &Core) {
    let named = pen.height > 60.0;
    let k = Keys::new(pen.width, pen.height - if named { MARK + 20.0 } else { MARK });
    let check = core.self_check.as_ref();
    let lit = check.and_then(|c| c.key());
    let skipped = check.map_or(&[][..], |c| &c.skipped);
    let done = |n: u8| check.is_some() && self_check::KEYS.iter().take_while(|k| Some(k.0) != lit).any(|k| k.0 == n);
    k.draw(pen, |n| {
        let asked = self_check::KEYS.iter().any(|k| k.0 == n);
        let fill = match () {
            () if Some(n) == lit => Some((Ink::Accent, 1.0)),
            () if skipped.contains(&n) => None,
            () if done(n) => Some((Ink::Good, 0.8)),
            () if asked && lit.is_some() => Some((Ink::Accent, 0.25)),
            () => None,
        };
        Paint { fill, dot: None }
    });
    let Some(n) = lit else { return };
    k.mark(pen, n);
    if named {
        k.name(pen, n);
    }
}
