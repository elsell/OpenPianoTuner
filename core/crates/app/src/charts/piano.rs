//! A piano with its parts named: a grand from above, an upright from the front with its panels off. Each name is tapped to look at
//! that part, so the names stand beside the picture, far enough apart for a finger, and a line leads from each to its place.

use super::ink;
use super::plot::word_width;
use crate::Core;
use crate::generated::{Ink, Tone, TypeRole};
use crate::ink::{Pen, Place};
use crate::store::Kind;
use crate::words::say;

/// A part and its place on the picture, 0 to 1 from the left and from the top.
type Spot = (&'static str, f32, f32);

/// Names on the left and on the right, from the top down, in an order in which no two lines cross.
fn spots(kind: Kind) -> (&'static [Spot], &'static [Spot]) {
    match kind {
        Kind::Upright => (
            &[("case", 0.03, 0.05), ("hammers", 0.24, 0.27), ("dampers", 0.30, 0.34), ("action", 0.36, 0.41), ("keys", 0.20, 0.535), ("bridges", 0.33, 0.72), ("pedals", 0.45, 0.945)],
            &[("pins", 0.72, 0.12), ("plate", 0.90, 0.20), ("strings", 0.66, 0.47), ("soundboard", 0.82, 0.74), ("legs", 0.93, 0.97), ("room", 1.12, 1.02)],
        ),
        Kind::Grand => (
            &[("soundboard", 0.12, 0.13), ("bridges", 0.30, 0.27), ("dampers", 0.30, 0.625), ("hammers", 0.24, 0.69), ("action", 0.18, 0.80), ("keys", 0.22, 0.91), ("pedals", 0.47, 1.0)],
            &[("case", 0.60, 0.265), ("strings", 0.55, 0.40), ("plate", 0.80, 0.55), ("pins", 0.70, 0.755), ("legs", 0.97, 0.94), ("room", 1.12, 1.03)],
        ),
    }
}

/// The names are this large.
const ROLE: TypeRole = TypeRole::Label;
/// From a name to the picture, with the line between them.
const LINE: f32 = 26.0;

/// Where the piano stands in the room there is beside names this wide: left, top, width and height.
fn stand(kind: Kind, width: f32, height: f32, names: f32) -> (f32, f32, f32, f32) {
    let shape = match kind {
        Kind::Upright => 1.16,
        Kind::Grand => 0.86,
    };
    let (top, tall) = (8.0, height - 22.0);
    let wide = (tall * shape).min((width - 2.0 * (names + LINE)).max(width * 0.3));
    let tall = wide / shape;
    ((width - wide) / 2.0, top + (height - 22.0 - tall) / 2.0, wide, tall)
}
/// The middle of each name from the top.
fn row(at: usize, count: usize, height: f32) -> f32 {
    height * (at as f32 + 0.5) / count as f32
}

/// The part under a tap, 0 to 1 each way: the name on that side of the picture, or the nearest place on the picture itself.
pub fn part_at(kind: Kind, (width, height): (f32, f32), (l, t, r, b): (f32, f32, f32, f32), x: f64, y: f64) -> &'static str {
    let (left, right) = spots(kind);
    let (x, y) = (x as f32 * width, y as f32 * height);
    let (w, h) = (r - l, b - t);
    let named = |side: &[Spot]| side[((y / height * side.len() as f32) as usize).min(side.len() - 1)].0;
    if x < l {
        return named(left);
    }
    if x > l + w {
        return named(right);
    }
    let far = |s: &&Spot| (l + s.1 * w - x).hypot(t + s.2 * h - y);
    left.iter().chain(right).min_by(|a, b| far(a).total_cmp(&far(b))).map_or("case", |s| s.0)
}

pub fn parts(pen: &mut Pen, core: &Core) {
    let (kind, found) = core.parts_drawn();
    let (left, right) = spots(kind);
    let named = |part: &str| {
        let (_, tone, photos) = found.iter().find(|f| f.0 == part).copied().unwrap_or(("", None, 0));
        let name = pen.word(say::part_short(crate::business::known_part(part)));
        (tone, if photos == 0 { name } else { pen.word(say::part_name_photos(&name, photos)) })
    };
    let names: Vec<(Option<Tone>, String)> = left.iter().chain(right).map(|s| named(s.0)).collect();
    let longest = names.iter().map(|n| word_width(&n.1)).fold(0.0, f32::max) * ROLE.points() / TypeRole::Chart.points();
    let (l, t, w, h) = stand(kind, pen.width, pen.height, longest);
    pen.area = (l, t, l + w, t + h);
    let at = |x: f32, y: f32| (l + x * w, t + y * h);
    match kind {
        Kind::Upright => upright(pen, &at, w, h),
        Kind::Grand => grand(pen, &at, w, h),
    }
    let edge = w * 0.5 + LINE - 4.0;
    let mut names = names.into_iter();
    for (side, is_left) in [(left, true), (right, false)] {
        for (i, (part, x, y)) in side.iter().enumerate() {
            let y_name = row(i, side.len(), pen.height);
            let x_name = pen.width / 2.0 + if is_left { -edge } else { edge };
            let (tone, name) = names.next().expect("one for each");
            let color = tone.map(ink);
            let out = if is_left { -1.0 } else { 1.0 };
            let bend = (x_name - out * 8.0, y_name);
            // the room is all around the piano
            let spot = if *part == "room" { bend } else { at(*x, *y) };
            pen.alpha(0.75).line(color.unwrap_or(Ink::TextMuted), 1.0, &[(x_name + out * 1.0, y_name), bend, spot]);
            pen.alpha(1.0).dot(Ink::Surface, spot.0, spot.1, 4.2);
            pen.dot(color.unwrap_or(Ink::TextMuted), spot.0, spot.1, if color.is_some() { 3.4 } else { 2.4 });
            let across = if is_left { Place::End } else { Place::Start };
            pen.words(if color.is_some() { Ink::Text } else { Ink::TextSecondary }, ROLE, x_name + out * 4.0, y_name, across, Place::Middle, name);
        }
    }
}

type At<'a> = &'a dyn Fn(f32, f32) -> (f32, f32);

/// A box from one corner to the other, in shares of the picture.
fn fill(pen: &mut Pen, at: At, ink: Ink, alpha: f32, from: (f32, f32), to: (f32, f32), radius: f32) {
    let ((x, y), (r, b)) = (at(from.0, from.1), at(to.0, to.1));
    pen.alpha(alpha).fill(ink, x, y, r - x, b - y, radius);
}
fn outline(pen: &mut Pen, at: At, ink: Ink, width: f32, from: (f32, f32), to: (f32, f32), radius: f32) {
    let ((x, y), (r, b)) = (at(from.0, from.1), at(to.0, to.1));
    pen.alpha(1.0).outline(ink, width, x, y, r - x, b - y, radius);
}
/// The keyboard: white keys with the black ones in their twos and threes, as many octaves as can be told apart.
fn keyboard(pen: &mut Pen, at: At, from: (f32, f32), to: (f32, f32)) {
    fill(pen, at, Ink::Surface, 1.0, from, to, 1.0);
    let whites = 21;
    let step = (to.0 - from.0) / whites as f32;
    for i in 1..whites {
        let x = from.0 + step * i as f32;
        pen.alpha(0.5).line(Ink::TextMuted, 0.6, &[at(x, from.1), at(x, to.1)]);
        // no black key between E and F, and B and C
        if !matches!(i % 7, 3 | 0) {
            fill(pen, at, Ink::TextSecondary, 0.9, (x - 0.32 * step, from.1), (x + 0.32 * step, from.1 + 0.6 * (to.1 - from.1)), 0.0);
        }
    }
    outline(pen, at, Ink::TextSecondary, 1.0, from, to, 1.0);
}
fn row_of_dots(pen: &mut Pen, at: At, from: (f32, f32), to: (f32, f32), count: usize, size: f32) {
    for i in 0..count {
        let along = i as f32 / (count - 1) as f32;
        let (x, y) = at(from.0 + along * (to.0 - from.0), from.1 + along * (to.1 - from.1));
        pen.alpha(0.8).dot(Ink::TextSecondary, x, y, size);
    }
}
/// Strings from one line to another, the bass ones apart and thicker.
fn strings(pen: &mut Pen, at: At, from: ((f32, f32), (f32, f32)), to: ((f32, f32), (f32, f32)), count: usize, width: f32) {
    let between = |a: (f32, f32), b: (f32, f32), along: f32| at(a.0 + along * (b.0 - a.0), a.1 + along * (b.1 - a.1));
    for i in 0..count {
        let along = i as f32 / (count - 1) as f32;
        pen.alpha(0.55).line(Ink::TextMuted, width, &[between(from.0, from.1, along), between(to.0, to.1, along)]);
    }
}
fn curve(at: At, points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    // through the points, rounded (Catmull-Rom)
    let point = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
    let mut out = Vec::new();
    for i in 0..points.len() as isize - 1 {
        let [a, b, c, d] = [point(i - 1), point(i), point(i + 1), point(i + 2)];
        for step in 0..8 {
            let t = step as f32 / 8.0;
            let mix = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push(at(mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1)));
        }
    }
    let last = points[points.len() - 1];
    out.push(at(last.0, last.1));
    out
}

fn upright(pen: &mut Pen, at: At, w: f32, h: f32) {
    let small = (w / 160.0).clamp(0.8, 1.6);
    // the case with its lid, and what is behind the panels
    fill(pen, at, Ink::SurfaceSunken, 1.0, (0.0, 0.03), (1.0, 0.95), 3.0);
    fill(pen, at, Ink::Accent, 0.10, (0.06, 0.62), (0.94, 0.90), 2.0);
    fill(pen, at, Ink::Near, 0.16, (0.06, 0.08), (0.94, 0.50), 2.0);
    strings(pen, at, ((0.10, 0.17), (0.36, 0.17)), ((0.42, 0.88), (0.66, 0.88)), 7, 1.3 * small);
    strings(pen, at, ((0.38, 0.17), (0.92, 0.17)), ((0.12, 0.86), (0.90, 0.64)), 15, 0.7 * small);
    row_of_dots(pen, at, (0.10, 0.105), (0.92, 0.105), 24, 0.8 * small);
    row_of_dots(pen, at, (0.11, 0.135), (0.91, 0.135), 24, 0.8 * small);
    // hammers over dampers over the rest of the action
    for i in 0..30 {
        let x = 0.08 + 0.84 * i as f32 / 29.0;
        pen.alpha(0.9).line(Ink::TextSecondary, 0.8, &[at(x, 0.29), at(x, 0.42)]);
        fill(pen, at, Ink::Text, 0.75, (x - 0.008, 0.25), (x + 0.008, 0.30), 1.0);
    }
    fill(pen, at, Ink::TextMuted, 0.9, (0.07, 0.335), (0.93, 0.352), 0.0);
    fill(pen, at, Ink::TextMuted, 0.9, (0.07, 0.405), (0.93, 0.425), 0.0);
    let bridge = curve(at, &[(0.12, 0.80), (0.33, 0.72), (0.60, 0.70), (0.88, 0.66)]);
    pen.alpha(0.9).line(Ink::TextSecondary, 2.0 * small, &bridge);
    outline(pen, at, Ink::TextSecondary, 1.4, (0.0, 0.03), (1.0, 0.95), 3.0);
    fill(pen, at, Ink::TextSecondary, 1.0, (-0.025, 0.0), (1.025, 0.035), 2.0);
    // the keybed stands out in front
    fill(pen, at, Ink::TextSecondary, 1.0, (-0.03, 0.57), (1.03, 0.605), 1.5);
    keyboard(pen, at, (0.03, 0.495), (0.97, 0.575));
    for x in [0.42, 0.485, 0.55] {
        fill(pen, at, Ink::Text, 0.85, (x, 0.925), (x + 0.03, 0.965), 1.0);
    }
    for x in [0.05, 0.95] {
        let (x, y) = at(x, 0.95);
        pen.alpha(1.0).dot(Ink::TextSecondary, x, y + 0.025 * h, 0.025 * h);
    }
}

fn grand(pen: &mut Pen, at: At, w: f32, h: f32) {
    let small = (w / 130.0).clamp(0.8, 1.6);
    let rim = |inside: f32| {
        // the straight side, the tail, the curved side
        let i = inside;
        let mut line = vec![at(i, 0.86)];
        line.extend(curve(at, &[(i, 0.16), (0.045 + 0.8 * i, 0.05 + 0.6 * i), (0.20, i), (0.38 - 0.4 * i, 0.03 + 0.8 * i), (0.52 - 0.9 * i, 0.17 + 0.2 * i), (0.66 - 0.8 * i, 0.34 + 0.4 * i), (0.90 - 0.7 * i, 0.46 + 0.6 * i), (1.0 - i, 0.58 + 0.4 * i)]));
        line.push(at(1.0 - i, 0.86));
        line
    };
    let (outer, inner) = (rim(0.0), rim(0.045));
    pen.alpha(1.0).shape(Ink::SurfaceSunken, &outer);
    pen.alpha(0.12).shape(Ink::Accent, &inner);
    // the plate: its front, and the struts that reach to the tail
    fill(pen, at, Ink::Near, 0.20, (0.045, 0.60), (0.955, 0.80), 1.0);
    strings(pen, at, ((0.08, 0.72), (0.34, 0.72)), ((0.26, 0.07), (0.44, 0.19)), 7, 1.3 * small);
    strings(pen, at, ((0.36, 0.72), (0.92, 0.72)), ((0.08, 0.12), (0.92, 0.60)), 15, 0.7 * small);
    for (from, to) in [((0.35, 0.72), (0.30, 0.10)), ((0.60, 0.72), (0.50, 0.24)), ((0.82, 0.72), (0.76, 0.46))] {
        pen.alpha(0.55).line(Ink::Near, 2.4 * small, &[at(from.0, from.1), at(to.0, to.1)]);
    }
    let long = curve(at, &[(0.10, 0.19), (0.30, 0.27), (0.50, 0.42), (0.72, 0.55), (0.92, 0.62)]);
    pen.alpha(0.9).line(Ink::TextSecondary, 2.0 * small, &long);
    let bass = curve(at, &[(0.22, 0.10), (0.32, 0.14), (0.42, 0.21)]);
    pen.line(Ink::TextSecondary, 2.0 * small, &bass);
    // dampers lie on the strings, hammers under them
    for i in 0..22 {
        let x = 0.08 + 0.60 * i as f32 / 21.0;
        fill(pen, at, Ink::Text, 0.75, (x - 0.008, 0.61), (x + 0.008, 0.64), 0.0);
    }
    for i in 0..30 {
        let x = 0.08 + 0.84 * i as f32 / 29.0;
        fill(pen, at, Ink::TextSecondary, 0.7, (x - 0.007, 0.675), (x + 0.007, 0.70), 1.0);
    }
    row_of_dots(pen, at, (0.08, 0.74), (0.92, 0.74), 24, 0.8 * small);
    row_of_dots(pen, at, (0.09, 0.77), (0.91, 0.77), 24, 0.8 * small);
    let mut closed = outer.clone();
    closed.push(outer[0]);
    pen.alpha(1.0).line(Ink::TextSecondary, 1.6, &closed);
    fill(pen, at, Ink::TextSecondary, 0.35, (0.0, 0.80), (1.0, 0.85), 0.0);
    fill(pen, at, Ink::SurfaceSunken, 1.0, (0.0, 0.84), (1.0, 0.975), 2.0);
    keyboard(pen, at, (0.06, 0.85), (0.94, 0.955));
    outline(pen, at, Ink::TextSecondary, 1.6, (0.0, 0.84), (1.0, 0.975), 2.0);
    for x in [0.42, 0.485, 0.55] {
        fill(pen, at, Ink::Text, 0.85, (x, 0.985), (x + 0.03, 1.02), 1.0);
    }
    for x in [0.03, 0.97] {
        let (x, y) = at(x, 0.975);
        pen.alpha(1.0).dot(Ink::TextSecondary, x, y + 0.02 * h, 0.02 * h);
    }
}
