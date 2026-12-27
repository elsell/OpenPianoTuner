//! A plain PDF: pages of words, lines and rules in Helvetica, which every reader has. Words can be found and copied in it. The same page
//! can be drawn on a screen, so what a person looks at first is what the client gets.

use super::letters::LETTERS;
use crate::generated::Ink;
use crate::ink::Pen;
use qrcodegen::{QrCode, QrCodeEcc};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Where words are set from.
#[derive(Clone, Copy, PartialEq)]
pub enum From {
    Left,
    Right,
}
#[derive(Clone, Copy)]
pub struct Type {
    pub size: f32,
    pub bold: bool,
    /// How dark, 0 for black to 1 for white.
    pub gray: f32,
}

/// One thing on a page. Places are points from its top left.
enum Mark {
    /// One line of words, with its foot at `y`.
    Words { x: f32, y: f32, t: Type, words: String },
    Rule { x: f32, y: f32, to: f32, thick: f32, gray: f32 },
    /// Black.
    Block { x: f32, y: f32, w: f32, h: f32 },
    /// A place to tap, which opens an address.
    Link { x: f32, y: f32, w: f32, h: f32, to: String },
}

pub struct Pdf {
    pub width: f32,
    pub height: f32,
    pages: Vec<Vec<Mark>>,
}
fn letter(c: char) -> Option<&'static (char, &'static str, u16, u16)> {
    LETTERS.binary_search_by_key(&c, |l| l.0).ok().map(|at| &LETTERS[at])
}
/// The same words in letters the page can have. The apps' own signs become plain ones, and what is left shows as a question mark.
fn plain(words: &str) -> impl Iterator<Item = char> + '_ {
    words.chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).map(|c| match c {
        '\u{a0}' | '\u{202f}' | '\u{2009}' | '\t' => ' ',
        '♯' => '#',
        '♭' => 'b',
        '\u{2010}' | '\u{2011}' => '-',
        c if letter(c).is_some() => c,
        _ => '?',
    })
}

impl Pdf {
    pub fn new((width, height): (f32, f32)) -> Pdf {
        Pdf { width, height, pages: vec![Vec::new()] }
    }
    pub fn new_page(&mut self) {
        self.pages.push(Vec::new());
    }
    pub fn pages(&self) -> usize {
        self.pages.len()
    }
    fn mark(&mut self, mark: Mark) {
        self.pages.last_mut().expect("there always is one").push(mark);
    }
    pub fn wide(words: &str, t: Type) -> f32 {
        plain(words).filter_map(letter).map(|l| f32::from(if t.bold { l.3 } else { l.2 })).sum::<f32>() * t.size / 1000.0
    }
    /// One line, with its foot at `y` from the top.
    pub fn words(&mut self, x: f32, y: f32, from: From, t: Type, words: &str) {
        let x = if from == From::Right { x - Pdf::wide(words, t) } else { x };
        self.mark(Mark::Words { x, y, t, words: words.into() });
    }
    /// Lines no wider than this, broken between words.
    pub fn lines(words: &str, t: Type, width: f32) -> Vec<String> {
        let mut out = Vec::new();
        for line in words.lines() {
            let mut now = String::new();
            for word in line.split_whitespace() {
                let longer = if now.is_empty() { word.to_owned() } else { format!("{now} {word}") };
                if Pdf::wide(&longer, t) > width && !now.is_empty() {
                    out.push(std::mem::replace(&mut now, word.to_owned()));
                } else {
                    now = longer;
                }
            }
            out.push(now);
        }
        out
    }
    pub fn rule(&mut self, x: f32, y: f32, to: f32, thick: f32, gray: f32) {
        self.mark(Mark::Rule { x, y, to, thick, gray });
    }
    pub fn link(&mut self, x: f32, y: f32, w: f32, h: f32, to: &str) {
        self.mark(Mark::Link { x, y, w, h, to: to.into() });
    }
    /// A square for a phone's camera, which reads this in it. It needs a white edge around it of a ninth of its size.
    pub fn code(&mut self, x: f32, y: f32, size: f32, text: &str) {
        for (cx, cy, w, h) in code(text) {
            self.mark(Mark::Block { x: x + cx * size, y: y + cy * size, w: w * size, h: h * size });
        }
    }

    /// Draws one page as large as it fits, on a sheet of paper.
    pub fn draw(&self, page: usize, pen: &mut Pen) {
        let scale = ((pen.width - 2.0) / self.width).min((pen.height - 2.0) / self.height);
        let (w, h) = (self.width * scale, self.height * scale);
        let (left, top) = ((pen.width - w) / 2.0, ((pen.height - h) / 2.0).min(12.0));
        pen.fill(Ink::Paper, left, top, w, h, 0.0);
        pen.outline(Ink::Line, 1.0, left, top, w, h, 0.0);
        for mark in self.pages.get(page).into_iter().flatten() {
            match mark {
                Mark::Words { x, y, t, words } => {
                    pen.alpha(1.0 - t.gray);
                    pen.print(Ink::Print, t.size * scale, t.bold, left + x * scale, top + y * scale, Pdf::wide(words, *t) * scale, words.clone());
                }
                Mark::Rule { x, y, to, thick, gray } => {
                    pen.alpha(1.0 - gray);
                    pen.line(Ink::Print, (thick * scale).max(0.5), &[(left + x * scale, top + y * scale), (left + to * scale, top + y * scale)]);
                }
                Mark::Block { x, y, w, h } => {
                    pen.alpha(1.0);
                    pen.fill(Ink::Print, left + x * scale, top + y * scale, w * scale, h * scale, 0.0);
                }
                Mark::Link { .. } => {}
            }
        }
        pen.alpha(1.0);
    }

    // words-ok below: the language PDF is written in
    pub fn finish(self, title: &str) -> Vec<u8> {
        // the letters used, each with its place in the font: 1 to 255
        let mut letters: BTreeMap<char, u8> = BTreeMap::new();
        let mut written: Vec<(String, Vec<String>)> = Vec::new();
        for marks in &self.pages {
            let (mut page, mut links) = (String::new(), Vec::new());
            for mark in marks {
                let _ = match mark {
                    Mark::Words { x, y, t, words } => {
                        let mut codes = String::new();
                        for c in plain(words) {
                            let next = letters.len() as u8 + 1;
                            // a page with more than 254 different letters doesn't happen in one language
                            let code = if letters.len() < 254 { *letters.entry(c).or_insert(next) } else { letters.get(&c).copied().unwrap_or(1) };
                            let _ = write!(codes, "{code:02x}");
                        }
                        writeln!(page, "BT {:.2} g /{} {:.1} Tf {x:.2} {:.2} Td <{codes}> Tj ET", t.gray, if t.bold { "B" } else { "R" }, t.size, self.height - y)
                    }
                    Mark::Rule { x, y, to, thick, gray } => {
                        let y = self.height - y;
                        writeln!(page, "{gray:.2} G {thick:.2} w {x:.2} {y:.2} m {to:.2} {y:.2} l S")
                    }
                    Mark::Block { x, y, w, h } => writeln!(page, "0 g {x:.3} {:.3} {w:.3} {h:.3} re f", self.height - y - h),
                    Mark::Link { x, y, w, h, to } => {
                        links.push(format!("<< /Type /Annot /Subtype /Link /Border [0 0 0] /Rect [{x:.2} {:.2} {:.2} {:.2}] /A << /S /URI /URI ({to}) >> >>", self.height - y - h, x + w, self.height - y));
                        Ok(())
                    }
                };
            }
            written.push((page, links));
        }
        let mut by_code: Vec<(u8, char)> = letters.iter().map(|(c, code)| (*code, *c)).collect();
        by_code.sort_unstable();
        let known = |c: char| letter(c).expect("only letters it has");
        let names: String = by_code.iter().map(|(_, c)| format!("/{}", known(*c).1)).collect();
        let widths = |bold: bool| by_code.iter().map(|(_, c)| if bold { known(*c).3 } else { known(*c).2 }.to_string()).collect::<Vec<_>>().join(" ");
        let last = by_code.len().max(1);
        // what each place stands for, so that words can be found and copied
        let mut means = String::from("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /Letters def /CMapType 2 def\n1 begincodespacerange <00> <ff> endcodespacerange\n");
        for some in by_code.chunks(100) {
            let _ = writeln!(means, "{} beginbfchar", some.len());
            for (code, c) in some {
                let _ = writeln!(means, "<{code:02x}> <{:04x}>", *c as u32);
            }
            means.push_str("endbfchar\n");
        }
        means.push_str("endcmap CMapName currentdict /CMap defineresource pop end end");
        let stream = |text: &str| format!("<< /Length {} >>\nstream\n{text}\nendstream", text.len());
        let font = |name: &str, bold: bool| {
            format!("<< /Type /Font /Subtype /Type1 /BaseFont /{name} /FirstChar 1 /LastChar {last} /Widths [{}] /ToUnicode 5 0 R /Encoding << /Type /Encoding /Differences [1 {names}] >> >>", if by_code.is_empty() { "0".into() } else { widths(bold) })
        };
        // UTF-16, as the titles of a PDF are written
        let title: String = title.encode_utf16().map(|u| format!("{u:04x}")).collect();
        let kids: Vec<String> = (0..written.len()).map(|i| format!("{} 0 R", 7 + 2 * i)).collect();
        let mut things = vec![
            "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /DisplayDocTitle true >> >>".to_owned(),
            format!("<< /Type /Pages /Kids [{}] /Count {} /MediaBox [0 0 {} {}] /Resources << /Font << /R 3 0 R /B 4 0 R >> >> >>", kids.join(" "), kids.len(), self.width, self.height),
            font("Helvetica", false),
            font("Helvetica-Bold", true),
            stream(&means),
            format!("<< /Title <feff{title}> /Producer (Open Piano Tuner) >>"),
        ];
        for (i, (page, links)) in written.iter().enumerate() {
            things.push(format!("<< /Type /Page /Parent 2 0 R /Contents {} 0 R /Annots [{}] >>", 8 + 2 * i, links.join(" ")));
            things.push(stream(page));
        }
        let mut out = String::from("%PDF-1.4\n");
        let mut places = Vec::new();
        for (i, thing) in things.iter().enumerate() {
            places.push(out.len());
            let _ = write!(out, "{} 0 obj\n{thing}\nendobj\n", i + 1);
        }
        let table = out.len();
        let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", things.len() + 1);
        for at in places {
            let _ = write!(out, "{at:010} 00000 n \n");
        }
        let _ = write!(out, "trailer\n<< /Size {} /Root 1 0 R /Info 6 0 R >>\nstartxref\n{table}\n%%EOF\n", things.len() + 1);
        out.into_bytes()
    }
}

/// The dark parts of such a square, as shares of its size: left, top, width and height, each row's neighbours in one piece.
pub fn code(text: &str) -> Vec<(f32, f32, f32, f32)> {
    let Ok(code) = QrCode::encode_text(text, QrCodeEcc::Medium) else { return Vec::new() };
    let size = code.size();
    let one = 1.0 / size as f32;
    let mut all = Vec::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            let wide = (x..size).take_while(|x| code.get_module(*x, y)).count() as i32;
            if wide > 0 {
                all.push((x as f32 * one, y as f32 * one, wide as f32 * one, one));
            }
            x += wide + 1;
        }
    }
    all
}
