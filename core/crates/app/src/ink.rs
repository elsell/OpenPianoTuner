//! Drawings as lists of simple strokes, so every app shows the same picture on its own native canvas.
//!
//! A drawing is a flat list of numbers: a code, then that code's numbers. Positions are points from the top left of the
//! space the app gave. Colours are places in `Ink`, text roles are places in `TypeRole`, words are places in `words`.
//!
//! | code | what | numbers |
//! |---|---|---|
//! | 1 | line through points | colour, alpha, width, dash (0 = solid), n, then n x, y |
//! | 2 | filled rectangle | colour, alpha, x, y, w, h, corner radius |
//! | 3 | outlined rectangle | colour, alpha, width, x, y, w, h, corner radius |
//! | 4 | filled circle | colour, alpha, x, y, radius |
//! | 5 | outlined circle | colour, alpha, width, x, y, radius |
//! | 6 | words | colour, alpha, role, size, x, y, across (0 left, 0.5 middle, 1 right), down (0 top, 0.5 middle, 1 bottom), word. Top and middle go by the height of a capital; bottom keeps a quarter of the size free under the line for tails |
//! | 7 | filled shape | colour, alpha, n, then n x, y |
//! | 8 | heat map | x, y, w, h, columns, rows, then columns x rows heats 0 to 1, column by column from the bottom; 0 is surfaceSunken, 0.5 accent, 1 text, blended between |

use crate::generated::{Drawing, Ink, TypeRole};

/// One finished picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub drawing: Drawing,
    pub strokes: Vec<f32>,
    pub words: Vec<String>,
}

/// Where words sit against their point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Start,
    Middle,
    End,
}
impl Place {
    fn number(self) -> f32 {
        match self {
            Place::Start => 0.0,
            Place::Middle => 0.5,
            Place::End => 1.0,
        }
    }
}

pub struct Pen {
    pub width: f32,
    pub height: f32,
    strokes: Vec<f32>,
    words: Vec<String>,
    alpha: f32,
}
impl Pen {
    pub fn new(width: f32, height: f32) -> Pen {
        Pen { width, height, strokes: Vec::new(), words: Vec::new(), alpha: 1.0 }
    }
    /// How solid the next strokes are, 0 to 1.
    pub fn alpha(&mut self, alpha: f32) -> &mut Pen {
        self.alpha = alpha;
        self
    }
    pub fn line(&mut self, ink: Ink, width: f32, points: &[(f32, f32)]) {
        self.dashed(ink, width, 0.0, points);
    }
    pub fn dashed(&mut self, ink: Ink, width: f32, dash: f32, points: &[(f32, f32)]) {
        if points.len() < 2 {
            return;
        }
        self.strokes.extend([1.0, ink as u8 as f32, self.alpha, width, dash, points.len() as f32]);
        self.strokes.extend(points.iter().flat_map(|p| [p.0, p.1]));
    }
    pub fn fill(&mut self, ink: Ink, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.strokes.extend([2.0, ink as u8 as f32, self.alpha, x, y, w, h, radius]);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn outline(&mut self, ink: Ink, width: f32, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.strokes.extend([3.0, ink as u8 as f32, self.alpha, width, x, y, w, h, radius]);
    }
    pub fn dot(&mut self, ink: Ink, x: f32, y: f32, radius: f32) {
        self.strokes.extend([4.0, ink as u8 as f32, self.alpha, x, y, radius]);
    }
    pub fn ring(&mut self, ink: Ink, width: f32, x: f32, y: f32, radius: f32) {
        self.strokes.extend([5.0, ink as u8 as f32, self.alpha, width, x, y, radius]);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn words(&mut self, ink: Ink, role: TypeRole, x: f32, y: f32, across: Place, down: Place, words: impl Into<String>) {
        self.strokes.extend([6.0, ink as u8 as f32, self.alpha, role as u8 as f32, role.points(), x, y, across.number(), down.number(), self.words.len() as f32]);
        self.words.push(words.into());
    }
    pub fn shape(&mut self, ink: Ink, points: &[(f32, f32)]) {
        if points.len() < 3 {
            return;
        }
        self.strokes.extend([7.0, ink as u8 as f32, self.alpha, points.len() as f32]);
        self.strokes.extend(points.iter().flat_map(|p| [p.0, p.1]));
    }
    pub fn heat(&mut self, columns: usize, rows: usize, heats: impl Iterator<Item = f32>) {
        self.strokes.extend([8.0, 0.0, 0.0, self.width, self.height, columns as f32, rows as f32]);
        self.strokes.extend(heats.take(columns * rows));
    }
    pub fn finish(self, drawing: Drawing) -> Picture {
        Picture { drawing, strokes: self.strokes, words: self.words }
    }
}
