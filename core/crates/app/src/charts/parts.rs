//! The smaller charts: time for each key, the gauge and log of checks, and where an octave lies.

use super::plot::{BAND, Plot, put, within, word_width, words, words_inside};
use super::{Core, ink};
use crate::curves::{self, IN_TUNE};
use crate::generated::{Ink, Tone, TypeRole};
use crate::ink::{Pen, Place};
use crate::octaves;
use crate::words::{Say, clock, exactly, number, say, signed};
use openpianotuner_dsp::IntervalVerdict;
use openpianotuner_tuning::octave::{self, OctaveType};

/// How long each key took, by how it was left; outlines are the visit before.
pub fn times(pen: &mut Pen, core: &Core) {
    let t = &core.timing;
    let before = t.before.as_ref().map(|b| &b.keys);
    let longest = t.now.keys.values().chain(before.into_iter().flat_map(|b| b.values())).map(|k| k.seconds).fold(30.0, f64::max).min(600.0);
    let p = Plot::over_keys(pen, 0.0, longest * 1.12);
    p.key_axis(pen);
    p.value_axis(pen, &[10.0, 15.0, 30.0, 60.0, 120.0, 300.0], |v| if v >= 60.0 { clock(1000.0 * v) } else { say::seconds(exactly(v)) });
    if t.now.keys.is_empty() && before.is_none() {
        return p.nothing(pen, say::drawing_time_empty());
    }
    pen.clip();
    let wide = (p.step() * 0.74).max(1.5);
    let place = |n: u8, s: f64| (p.x(f64::from(n)) - wide / 2.0, p.y_held(s));
    for (n, k) in before.into_iter().flatten() {
        let (x, y) = place(*n, k.seconds);
        pen.alpha(0.6).outline(Ink::TextMuted, 1.0, x, y, wide, p.bottom - y, 1.0);
    }
    pen.alpha(1.0);
    for (n, k) in &t.now.keys {
        let (x, y) = place(*n, k.seconds);
        pen.fill(ink(curves::tone(k.left)), x, y, wide, p.bottom - y, 1.0);
        // a tick over the bar for every time the key was gone back to
        for i in 1..k.goes.min(6) {
            pen.fill(Ink::TextSecondary, x, y - 3.5 * i as f32, wide, 1.5, 0.0);
        }
    }
    for n in &t.difficult {
        pen.dot(Ink::Near, p.x(f64::from(*n)), p.bottom - 3.0, (wide * 0.45).clamp(1.5, 3.0));
    }
    let (x, _) = place(core.tune.key, 0.0);
    pen.alpha(0.12).fill(Ink::Text, x - 1.0, p.top, wide + 2.0, p.bottom - p.top, 1.0);
    pen.alpha(1.0);
    pen.unclip();
}

/// Beats heard against beats expected, with the zone that counts as right.
pub fn check_gauge(pen: &mut Pen, core: &Core) {
    let Some(c) = core.current_check() else { return };
    let heard = core.check.result.flatten();
    let near = heard.map_or((0.07 * c.expected).max(0.3), |h| h.tolerance);
    let most = (2.0 * c.expected).max(1.5).max(heard.map_or(0.0, |h| h.rate * 1.15));
    let (w, h) = (pen.width, pen.height);
    let labels = h >= 34.0;
    let floor = if labels { h - 15.0 } else { h - 2.0 };
    let x = |v: f64| 8.0 + (v / most).clamp(0.0, 1.0) as f32 * (w - 16.0);
    let (a, b) = (x(c.expected - near), x(c.expected + near));
    pen.alpha(BAND + 0.04).fill(Ink::Good, a, 0.0, b - a, floor, 3.0);
    pen.alpha(1.0).line(Ink::Line, 1.0, &[(x(0.0), floor), (x(most), floor)]);
    let room = f64::from(w - 16.0) / most;
    let step = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0].into_iter().find(|s| s * room > f64::from(w / 16.0).max(34.0)).unwrap_or(20.0);
    let mut v = 0.0;
    while v <= most + 1e-9 {
        pen.line(Ink::TextMuted, 1.0, &[(x(v), floor - 5.0), (x(v), floor)]);
        if labels {
            let unit = if v == 0.0 { say::drawing_no_beats() } else { Say::Number(number(v, usize::from(step < 1.0))) };
            words_inside(pen, Ink::TextMuted, x(v), h, Place::End, unit);
        }
        v += step;
    }
    pen.dashed(Ink::TextSecondary, 1.5, 3.0, &[(x(c.expected), 0.0), (x(c.expected), floor)]);
    let Some(r) = heard.filter(|r| r.rate > 0.0) else { return };
    let color = match r.verdict {
        IntervalVerdict::Right | IntervalVerdict::TooSlowToTime => Ink::Good,
        IntervalVerdict::Off { .. } if (r.rate - c.expected).abs() < 3.0 * near => Ink::Near,
        IntervalVerdict::Off { .. } | IntervalVerdict::NotHeard => Ink::Off,
    };
    let (a, b) = (x(r.rate - r.sigma), x(r.rate + r.sigma));
    pen.alpha(0.2).fill(color, a, 0.0, b - a, floor, 2.0);
    pen.alpha(1.0).fill(color, x(r.rate) - 2.0, 0.0, 4.0, floor, 2.0);
}

/// Every check of the visit: how its beats compared with the ones expected.
pub fn check_chart(pen: &mut Pen, core: &Core) {
    // twice as fast is as far up as half as fast is down
    let rows = [(1.0, say::drawing_twice_as_fast()), (0.0, say::drawing_expected()), (-1.0, say::drawing_half_as_fast())];
    let widest = rows.iter().map(|r| word_width(&pen.word(r.1.clone()))).fold(0.0, f32::max);
    let p = Plot::new(pen, (widest + 4.0).clamp(58.0, 120.0), (0.0, 89.0), (-1.15, 1.15));
    p.key_axis(pen);
    let (a, b) = (p.y(1.07f64.log2()), p.y(0.93f64.log2()));
    pen.alpha(BAND).fill(Ink::Good, p.left, a - 1.0, p.right - p.left, b - a + 2.0, 2.0);
    pen.alpha(1.0);
    for (v, text) in rows {
        p.mark(pen, v, text);
    }
    let checks: Vec<_> = core.store.checks_in(&core.store.visit().id).collect();
    if checks.is_empty() {
        return words(pen, Ink::TextMuted, (p.left + p.right) / 2.0, (p.top + p.y(0.0)) / 2.0, Place::Middle, Place::Middle, say::drawing_checks_empty());
    }
    for c in checks {
        // both hardly beating is a match, not a ratio of two small numbers
        let ratio = if c.is_right() { ((c.heard + 0.3) / (c.expected + 0.3)).log2().clamp(-0.12, 0.12) } else { ((c.heard + 0.05) / (c.expected + 0.05)).log2() };
        let color = if c.is_right() { Ink::Good } else { Ink::Off };
        let x = p.x(f64::from(c.upper));
        if p.holds(ratio) { pen.dot(color, x, p.y(ratio), 3.5) } else { p.beyond(pen, color, x, ratio > 0.0) }
    }
}

/// Where the octave lies between the widths at which each pair of partials would be still.
pub fn octave_scale(pen: &mut Pen, core: &Core) {
    let Some(o) = core.octaves.latest() else { return };
    let r = &o.reading;
    let wanted = octave::target_width(core.curves.curve(), r.lower);
    let mut marks: Vec<(f64, String, Ink)> =
        [OctaveType::TwoOne, OctaveType::FourTwo, OctaveType::SixThree].iter().filter(|t| r.pairs.iter().any(|p| p.pair == **t)).map(|t| (r.still_width(*t), pen.word(octaves::pair_name(*t)), Ink::TextSecondary)).collect();
    marks.extend(wanted.map(|w| (w, pen.word(say::drawing_curve()), Ink::Good)));
    marks.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ends = marks.iter().map(|m| m.0).chain([r.width - o.sigma, r.width + o.sigma]);
    let (low, high) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let spare = (0.12 * (high - low)).max(0.8);
    let (low, high) = (low - spare, high + spare);
    let (w, h) = (pen.width, pen.height);
    let floor = h - 17.0;
    let rows = if h > 86.0 { 2 } else { 1 };
    let top = 14.0 * rows as f32 + 2.0;
    let p = Plot::new(pen, 12.0, (low, high), (0.0, 1.0));
    let x = |v: f64| p.x(v);
    if let Some(c) = wanted {
        let (a, b) = (x(c - IN_TUNE).max(0.0), x(c + IN_TUNE).min(w));
        pen.alpha(BAND).fill(Ink::Good, a, top, b - a, floor - top, 3.0);
        pen.alpha(1.0);
    }
    pen.line(Ink::Line, 1.0, &[(p.left, floor), (p.right, floor)]);
    let scale = f64::from(p.right - p.left) / (high - low);
    let step = [0.5, 1.0, 2.0, 5.0, 10.0].into_iter().find(|s| s * scale > f64::from(w / 14.0).max(32.0)).unwrap_or(20.0);
    let mut v = (low / step).ceil() * step;
    while v <= high {
        pen.line(Ink::TextMuted, 1.0, &[(x(v), floor), (x(v), floor + 4.0)]);
        words_inside(pen, Ink::TextMuted, x(v), h, Place::End, Say::Number(signed(v, usize::from(step < 1.0))));
        v += step;
    }
    // names that would touch go one row up; the third in a tight group is left to its line
    let mut free = vec![f32::NEG_INFINITY; rows];
    for (v, name, color) in &marks {
        let half = word_width(name) / 2.0 + 3.0;
        let at = within(x(*v), w, half);
        let row = (0..rows).find(|row| at - half > free[*row]);
        let from = row.map_or(top, |row| 14.0 * (rows - row) as f32 - 1.0);
        pen.alpha(0.8).dashed(*color, 1.25, 3.0, &[(x(*v), from), (x(*v), floor)]);
        pen.alpha(1.0);
        if let Some(row) = row {
            free[row] = at + half;
            put(pen, *color, at, 14.0 * (rows - row - 1) as f32, Place::Middle, Place::Start, name.clone());
        }
    }
    let color = ink(wanted.map_or(Tone::Plain, |c| curves::tone(r.width - c)));
    let (y, tall) = (top + 5.0, floor - top - 5.0);
    let (a, b) = (x(r.width - o.sigma), x(r.width + o.sigma));
    pen.alpha(0.2).fill(color, a, y, b - a, tall, 3.0);
    pen.alpha(1.0).fill(color, x(r.width) - 2.5, y, 5.0, tall, 2.5);
}

/// What came in each month of the last year, this month in the accent colour.
pub fn earnings(pen: &mut Pen, core: &Core) {
    let months = core.earned();
    let most = months.all.iter().map(|m| m.1).max().unwrap_or(0).max(0);
    let (top, bottom) = (20.0, pen.height - 20.0);
    let step = pen.width / months.all.len() as f32;
    pen.fill(Ink::Line, 0.0, bottom, pen.width, 1.0, 0.0);
    let last = months.all.len() - 1;
    let names: Vec<String> = months.all.iter().map(|m| pen.word(Say::Month(m.0))).collect();
    // every other month is named where all of them don't fit
    let every = if names.iter().any(|n| word_width(n) > step - 2.0) { 2 } else { 1 };
    let tall = |amount: i64| ((bottom - top) * amount as f32 / most as f32).max(2.0);
    for (i, (_, amount)) in months.all.iter().enumerate() {
        let x = i as f32 * step;
        let is_now = i == last;
        if *amount > 0 {
            let high = tall(*amount);
            let wide = (step * 0.62).min(40.0);
            pen.fill(if is_now { Ink::Accent } else { Ink::TextMuted }, x + (step - wide) / 2.0, bottom - high, wide, high, 3.0);
            // the best month and this one are written out, where one leaves the other room
            let in_the_way = last - i <= 2 && months.all[last].1 > 0 && high - tall(months.all[last].1) < 14.0;
            if is_now || (*amount == most && !in_the_way) {
                let word = pen.word(months.currency.say(*amount));
                let half = word_width(&word) / 2.0;
                // at the edge a word ends there, however wide a device draws it
                let (at, place) = match x + step / 2.0 {
                    m if m + half + 4.0 > pen.width => (pen.width - 1.0, Place::End),
                    m if m < half + 4.0 => (1.0, Place::Start),
                    m => (m, Place::Middle),
                };
                pen.words(if is_now { Ink::Accent } else { Ink::TextSecondary }, TypeRole::Chart, at, bottom - high - 4.0, place, Place::End, word);
            }
        }
        if (last - i).is_multiple_of(every) {
            pen.words(if is_now { Ink::Text } else { Ink::TextMuted }, TypeRole::Chart, x + step / 2.0, bottom + 6.0, Place::Middle, Place::Start, names[i].clone());
        }
    }
    if most == 0 {
        let word = pen.word(say::drawing_earnings_empty());
        pen.words(Ink::TextMuted, TypeRole::Chart, pen.width / 2.0, (top + bottom) / 2.0, Place::Middle, Place::Middle, word);
    }
}

/// The square that opens Venmo with the amount filled in, dark on light in both themes, because that is what cameras read.
pub fn pay_code(pen: &mut Pen, core: &Core) {
    let Some(text) = core.pay_code() else { return };
    let side = pen.width.min(pen.height);
    let edge = side / 10.0;
    let (left, top, size) = ((pen.width - side) / 2.0, (pen.height - side) / 2.0, side - 2.0 * edge);
    pen.fill(Ink::Paper, left, top, side, side, 12.0);
    for (x, y, w, h) in crate::business::pdf::code(&text) {
        // a hair wider, so that no light shows between two pieces
        pen.fill(Ink::Print, left + edge + x * size, top + edge + y * size, w * size + 0.25, h * size + 0.25, 0.0);
    }
}
