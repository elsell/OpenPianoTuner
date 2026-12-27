//! The pictures that move while a key rings. Everything eases with time, not with frames, so they look the same at any rate.

use super::plot::{BAND, BOTTOM, CENT_STEPS, LOW, Plot, TOP, few_cents, word_width, put, words, words_inside};
use super::{Core, ink};
use crate::curves::{self, IN_TUNE};
use crate::generated::{Ink, Tone};
use crate::ink::{Pen, Place, View};
use crate::tune::{Look, Tune};
use crate::words::{Say, cents, exactly, number, say, signed};
use std::collections::VecDeque;

/// Half widths of the scale in cents. The scale opens at once and closes only after a while, so it never flickers.
const RANGES: [f64; 3] = [5.0, 20.0, 50.0];
const CLOSE_AFTER: f64 = 700.0;
/// Seconds of easing: of the needle (the tracker is smooth already) and of the scale.
const NEEDLE: f64 = 0.035;
const SCALE: f64 = 0.12;

fn ease(from: f64, to: f64, dt: f64, time: f64) -> f64 {
    let next = from + (to - from) * (1.0 - (-dt / time).exp());
    // arrive, so that a still picture stays the same picture
    if (next - to).abs() < 1e-3 * (1.0 + to.abs()) { to } else { next }
}
/// Values to mark on a scale of cents this wide either way: every mark, and those with a number.
fn marks(range: f64) -> (&'static [f64], &'static [f64]) {
    match range {
        r if r < 9.0 => (&[1.0, 2.0, 3.0, 4.0, 5.0], &[1.0, 3.0, 5.0]),
        r if r < 28.0 => (&[2.0, 5.0, 10.0, 15.0, 20.0], &[5.0, 10.0, 20.0]),
        _ => (&[10.0, 20.0, 30.0, 40.0, 50.0], &[10.0, 30.0, 50.0]),
    }
}
/// The smallest scale that holds a value.
fn range_for(reach: f64) -> f64 {
    let want = [(4.2, RANGES[0]), (17.0, RANGES[1])];
    want.into_iter().find(|w| reach <= w.0).map_or(RANGES[2], |w| w.1)
}

/// The needle and its scale, eased.
#[derive(Clone, Copy, Debug)]
pub struct Needle {
    pub value: Option<f64>,
    sigma: f64,
    range: f64,
    wanted: f64,
    /// Since when a smaller scale would do.
    small_since: Option<f64>,
}
impl Default for Needle {
    fn default() -> Self {
        Needle { value: None, sigma: 0.0, range: RANGES[1], wanted: RANGES[1], small_since: None }
    }
}
impl Needle {
    pub fn tick(&mut self, target: Option<f64>, sigma: f64, now: f64, dt: f64) {
        let Some(target) = target else {
            *self = Needle { value: None, small_since: None, ..*self };
            return;
        };
        self.value = Some(self.value.map_or(target, |v| ease(v, target, dt, NEEDLE)));
        self.sigma = ease(self.sigma, sigma, dt, SCALE);
        let want = range_for(target.abs() + sigma);
        if want > self.wanted {
            self.wanted = want;
        }
        if want < self.wanted {
            if now - *self.small_since.get_or_insert(now) > CLOSE_AFTER {
                self.wanted = want;
                self.small_since = None;
            }
        } else {
            self.small_since = None;
        }
        self.range = ease(self.range, self.wanted, dt, SCALE);
    }
}

/// How far off the note is, flat on the left and sharp on the right. Its strings are dots on the scale: full while they sound,
/// rings while they are muted.
pub fn meter(pen: &mut Pen, tune: &Tune, strings: &[(f64, bool)]) {
    let (w, h) = (pen.width, pen.height);
    let n = &tune.needle;
    let (middle, half) = (w / 2.0, w / 2.0 - 12.0);
    let x = |c: f64| middle + (c / n.range).clamp(-1.0, 1.0) as f32 * half;
    let labels = h >= 34.0;
    let floor = if labels { h - 15.0 } else { h - 2.0 };
    pen.alpha(BAND + 0.04).fill(Ink::Good, x(-IN_TUNE), 0.0, x(IN_TUNE) - x(-IN_TUNE), floor, 3.0);
    pen.alpha(1.0).line(Ink::Line, 1.0, &[(x(-n.range), floor), (x(n.range), floor)]);
    let (all, named) = marks(n.range);
    let mut last = 0.0;
    pen.line(Ink::TextSecondary, 1.5, &[(middle, floor - 9.0), (middle, floor)]);
    if labels {
        words(pen, Ink::TextSecondary, middle, h, Place::Middle, Place::End, Say::Number(number(0.0, 0)));
    }
    for &c in all.iter().filter(|c| **c <= n.range + 0.01) {
        let big = named.contains(&c);
        for side in [-c, c] {
            pen.line(Ink::TextMuted, 1.0, &[(x(side), floor - if big { 7.0 } else { 4.0 }), (x(side), floor)]);
        }
        let text = Say::Number(signed(c, 0));
        let room = word_width(&pen.word(text.clone())) + 6.0;
        if labels && big && (x(c) - middle) - last > room {
            last = x(c) - middle;
            words_inside(pen, Ink::TextMuted, x(c), h, Place::End, text);
            words_inside(pen, Ink::TextMuted, x(-c), h, Place::End, Say::Number(signed(-c, 0)));
        }
    }
    let Some(v) = n.value else {
        words(pen, Ink::TextMuted, 2.0, 0.0, Place::Start, Place::Start, say::drawing_flat());
        words(pen, Ink::TextMuted, w - 2.0, 0.0, Place::End, Place::Start, say::drawing_sharp());
        return;
    };
    let color = match tune.shown.look {
        Look::Nothing | Look::Live => Ink::TextMuted,
        Look::Unsure => Ink::Accent,
        Look::First | Look::Whole | Look::Follow => ink(tune.tone(v)),
    };
    let at = x(v);
    if n.sigma > 0.0 {
        let (a, b) = (x(v - n.sigma), x(v + n.sigma));
        pen.alpha(0.18).fill(color, a, 0.0, b - a, floor, 2.0);
    }
    pen.alpha(1.0);
    if v.abs() > n.range * 1.001 {
        // beyond the scale: an arrow that points on
        let d = if v > 0.0 { 9.0 } else { -9.0 };
        let y = floor / 2.0;
        pen.shape(color, &[(at + d, y), (at, y - 8.0), (at, y + 8.0)]);
    } else {
        pen.fill(color, at - 2.0, 0.0, 4.0, floor, 2.0);
    }
    for (c, sounding) in strings {
        let (at, y) = (x(*c), floor / 2.0);
        pen.dot(Ink::Surface, at, y, 6.0);
        if *sounding { pen.dot(Ink::TextSecondary, at, y, 4.0) } else { pen.ring(Ink::TextSecondary, 1.5, at, y, 3.5) }
    }
}

#[derive(Clone, Copy, Debug)]
struct Point {
    at: f64,
    cents: f64,
    sigma: f64,
}
/// The readings of one key over the last seconds.
#[derive(Clone, Debug)]
pub struct Trace {
    key: u8,
    points: VecDeque<Point>,
    dots: VecDeque<Point>,
    range: f64,
    drawn_at: f64,
}
impl Default for Trace {
    fn default() -> Self {
        Trace { key: 0, points: VecDeque::new(), dots: VecDeque::new(), range: RANGES[1], drawn_at: 0.0 }
    }
}
impl Trace {
    const SECONDS: f64 = 6.0;
    /// A gap in the live line longer than this many ms breaks it.
    const GAP: f64 = 250.0;
    /// How long a last value is drawn on after the live line stopped, in ms.
    const STANDS: f64 = 3000.0;

    pub fn clear(&mut self) {
        *self = Trace { range: self.range, drawn_at: self.drawn_at, ..Trace::default() };
    }
    fn on(&mut self, key: u8) {
        if self.key != key {
            self.clear();
            self.key = key;
        }
    }
    pub fn live(&mut self, key: u8, at: f64, cents: f64, sigma: f64) {
        self.on(key);
        // several values of one block of sound arrive at once
        if self.points.back().is_none_or(|p| at - p.at > 8.0) {
            self.points.push_back(Point { at, cents, sigma });
        }
    }
    pub fn reading(&mut self, key: u8, at: f64, cents: f64, sigma: f64) {
        self.on(key);
        self.dots.push_back(Point { at, cents, sigma });
    }
    fn forget(&mut self, now: f64) {
        let old = now - 1000.0 * (Trace::SECONDS + 1.0);
        for list in [&mut self.points, &mut self.dots] {
            while list.front().is_some_and(|p| p.at < old) {
                list.pop_front();
            }
        }
    }
    /// Cents a second over the last 0.6 s, from a straight line through them.
    pub fn trend(&self, now: f64) -> Option<f64> {
        let p: Vec<&Point> = self.points.iter().filter(|p| p.at > now - 600.0).collect();
        let (first, last) = (p.first()?.at, p.last()?.at);
        if p.len() < 6 || last - first < 300.0 || now - last > 200.0 {
            return None;
        }
        let n = p.len() as f64;
        let (t, c) = (p.iter().map(|p| p.at - first).sum::<f64>() / n, p.iter().map(|p| p.cents).sum::<f64>() / n);
        let (num, den) = p.iter().fold((0.0, 0.0), |(a, b), p| (a + (p.at - first - t) * (p.cents - c), b + (p.at - first - t).powi(2)));
        (den > 0.0).then(|| 1000.0 * num / den)
    }
}

const SECOND_STEPS: [f64; 6] = [0.05, 0.1, 0.2, 0.5, 1.0, 2.0];
/// Marks seconds along the bottom, `now` on the right.
pub fn time_axis(pen: &mut Pen, p: &Plot) {
    p.across_axis(pen, &SECOND_STEPS, |v| if v.abs() < 1e-6 { say::drawing_now() } else { say::drawing_seconds_ago(exactly((-v * 100.0).round() / 100.0)) });
}

/// Cents of the key over the last six seconds: the live line, and a dot for each strike.
pub fn trace(pen: &mut Pen, t: &mut Trace, now: f64) {
    t.forget(now);
    let seen = now - 1000.0 * Trace::SECONDS;
    let reach = t.points.iter().chain(&t.dots).filter(|p| p.at >= seen).map(|p| p.cents.abs() + p.sigma).reduce(f64::max);
    let dt = ((now - t.drawn_at) / 1000.0).clamp(0.0, 0.1);
    t.drawn_at = now;
    // the scale stands still under a zoomed view
    if let Some(reach) = reach.filter(|_| pen.view == View::WHOLE) {
        t.range = ease(t.range, range_for(reach), dt, SCALE);
    }
    let r = t.range;
    let zoomed = pen.view != View::WHOLE;
    let p = Plot::new(pen, 30.0, (-Trace::SECONDS, 0.12), (-r * 1.15, r * 1.15));
    time_axis(pen, &p);
    if zoomed {
        p.value_axis(pen, &CENT_STEPS, few_cents);
    } else {
        let mut last = p.y(0.0);
        p.mark(pen, 0.0, Say::Number(number(0.0, 0)));
        for &c in marks(r).1.iter().filter(|c| **c <= r * 1.01) {
            if last - p.y(c) >= 14.0 {
                last = p.y(c);
                p.mark(pen, c, Say::Number(signed(c, 0)));
                p.mark(pen, -c, Say::Number(signed(-c, 0)));
            }
        }
    }
    pen.clip();
    p.flat_band(pen);
    pen.line(Ink::TextMuted, 1.0, &[(p.left, p.y(0.0)), (p.right, p.y(0.0))]);
    if t.points.is_empty() && t.dots.is_empty() {
        p.nothing(pen, say::drawing_trace_empty());
        return pen.unclip();
    }
    let x = |at: f64| p.x((at - now) / 1000.0);
    // while strings beat too much to be followed the last value stands: dashes
    let mut known: Vec<&Point> = t.points.iter().chain(&t.dots).filter(|p| p.at >= seen).collect();
    known.sort_by(|a, b| a.at.total_cmp(&b.at));
    pen.alpha(0.7);
    for (i, k) in known.iter().enumerate() {
        let until = known.get(i + 1).map_or(now, |n| n.at);
        if until - k.at > Trace::GAP {
            let y = p.y_held(k.cents);
            pen.dashed(Ink::TextMuted, 1.5, 4.0, &[(x(k.at), y), (x(until.min(k.at + Trace::STANDS)), y)]);
        }
    }
    pen.alpha(1.0);
    let points: Vec<&Point> = t.points.iter().filter(|p| p.at >= seen).collect();
    let mut from = 0;
    for i in 1..=points.len() {
        if i < points.len() && points[i].at - points[i - 1].at <= Trace::GAP {
            continue;
        }
        let run = &points[from..i];
        from = i;
        let edge = |by: f64| run.iter().map(move |q| (q.at, q.cents + by * q.sigma));
        let around: Vec<(f32, f32)> = edge(1.0).chain(edge(-1.0).collect::<Vec<_>>().into_iter().rev()).map(|(at, c)| (x(at), p.y_held(c))).collect();
        pen.alpha(0.13).shape(Ink::Text, &around);
        let line: Vec<(f32, f32)> = run.iter().map(|q| (x(q.at), p.y_held(q.cents))).collect();
        pen.alpha(1.0).line(Ink::Text, 2.0, &line);
    }
    for d in t.dots.iter().filter(|d| d.at >= seen) {
        let color = ink(curves::tone(d.cents));
        let (px, py) = (x(d.at), p.y_held(d.cents));
        if d.sigma > 0.0 {
            pen.line(color, 1.5, &[(px, p.y_held(d.cents + d.sigma)), (px, p.y_held(d.cents - d.sigma))]);
        }
        pen.dot(Ink::Surface, px, py, 5.5);
        pen.dot(color, px, py, 4.0);
        if !zoomed && !p.holds(d.cents) {
            let (y, down) = if d.cents > 0.0 { (py + 8.0, Place::Start) } else { (py - 8.0, Place::End) };
            words_inside(pen, Ink::TextSecondary, px, y, down, Say::Number(cents(d.cents)));
        }
    }
    if let Some(q) = points.last().filter(|q| now - q.at < 400.0) {
        let (px, py) = (x(now.min(q.at + 30.0)), p.y_held(q.cents));
        pen.dot(Ink::Surface, px, py, 6.0);
        pen.dot(ink(curves::tone(q.cents)), px, py, 4.5);
    }
    pen.unclip();
}

/// The height a wave is drawn at: it jumps up with a strike and comes down slowly, so that the ring's own fading stays visible.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaveScale {
    peak: f64,
    at: f64,
}

/// The last three seconds of one partial. Strings that beat swell and fade; a clean unison only fades.
pub fn wave(pen: &mut Pen, core: &mut Core, expected: Option<f64>) {
    let columns: Vec<(f32, f32)> = core.ear.wave.columns().map(|c| (c.min, c.max)).collect();
    let peak = columns.iter().fold(0f32, |p, c| p.max(-c.0).max(c.1));
    let scale = &mut core.charts.waves;
    let dt = ((core.now - scale.at) / 1000.0).clamp(0.0, 0.1);
    scale.at = core.now;
    let target = f64::from(peak).max(1e-3);
    scale.peak = ease(scale.peak.max(1e-3), target, dt, if target > scale.peak { 0.04 } else { 0.8 });
    let room = if pen.height < LOW { 3.0 } else { BOTTOM };
    let area = (2.0, TOP, pen.width - 2.0, pen.height - room);
    let p = Plot::inside(pen, area, (-3.0, 0.0), (-1.05, 1.05));
    time_axis(pen, &p);
    pen.clip();
    let y0 = p.y(0.0);
    pen.line(Ink::Line, 1.0, &[(p.left, y0), (p.right, y0)]);
    if peak < 1e-5 {
        p.nothing(pen, if core.tune.shown.key.is_some() { say::drawing_beats_empty_key() } else { say::drawing_beats_empty() });
        return pen.unclip();
    }
    let n = columns.len();
    let x = |i: usize| p.x(-3.0 + 3.0 * i as f64 / (n - 1) as f64);
    let y = |v: f32| p.y_held(f64::from(v) / scale.peak);
    // a wave thinner than a hair would break up
    let upper = columns.iter().enumerate().map(|(i, c)| (x(i), y(c.1).min(y0 - 0.6)));
    let lower = columns.iter().enumerate().rev().map(|(i, c)| (x(i), y(c.0).max(y0 + 0.6)));
    pen.alpha(0.75).shape(Ink::Accent, &upper.chain(lower).collect::<Vec<_>>());
    pen.alpha(1.0);
    // what the beating should look like, in step with the loudest moment
    let Some(rate) = expected.filter(|r| *r > 0.05) else { return pen.unclip() };
    let size: Vec<f32> = columns.iter().map(|c| c.1.max(-c.0)).collect();
    let period = ((100.0 / rate) as usize).clamp(1, n);
    let top = (0..n).max_by(|a, b| size[*a].total_cmp(&size[*b])).unwrap_or(0);
    let around = |i: usize| size[i.saturating_sub(period)..(i + period).min(n)].iter().fold(0f32, |a, b| a.max(*b));
    for side in [1.0, -1.0] {
        let line: Vec<(f32, f32)> = (0..n)
            .step_by(2)
            .map(|i| {
                let beat = (std::f64::consts::PI * rate * (i as f64 - top as f64) / 100.0).cos().abs() as f32;
                (x(i), y(side * around(i) * beat))
            })
            .collect();
        pen.dashed(Ink::Text, 1.25, 3.0, &line);
    }
    pen.unclip();
}

/// How loud the microphone hears the room.
pub fn level(pen: &mut Pen, core: &Core) {
    let (w, h) = (pen.width, pen.height);
    let labels = h >= 34.0;
    let bar = if labels { (h - 18.0).min(14.0) } else { h.min(14.0) };
    let top = if labels { (h - 16.0 - bar) / 2.0 } else { (h - bar) / 2.0 };
    let share = |v: f32| ((20.0 * (v + 1e-6).log10() + 66.0) / 66.0).clamp(0.0, 1.0);
    pen.fill(Ink::SurfaceSunken, 0.0, top, w, bar, bar / 2.0);
    // the part where a strike reads well
    let good = (share(0.01) * w, share(0.9) * w);
    pen.alpha(BAND).fill(Ink::Good, good.0, top, good.1 - good.0, bar, 0.0);
    pen.alpha(1.0);
    if labels {
        let (quiet, fine, loud) = (pen.word(say::drawing_quiet()), pen.word(say::drawing_good()), pen.word(say::drawing_loud()));
        let (at, half) = ((good.0 + good.1) / 2.0, word_width(&fine) / 2.0);
        let has_room = at - half > 1.0 + word_width(&quiet) && at + half < w - 1.0 - word_width(&loud);
        put(pen, Ink::TextMuted, 1.0, h, Place::Start, Place::End, quiet);
        put(pen, Ink::TextMuted, w - 1.0, h, Place::End, Place::End, loud);
        if has_room {
            put(pen, Ink::TextMuted, at, h, Place::Middle, Place::End, fine);
        }
    }
    if !core.ear.is_open() {
        return;
    }
    let (peak, now) = ((share(core.ear.peak) * w).round(), (share(core.ear.level * 1.6) * w).round());
    let color = ink(if core.ear.peak >= 0.95 { Tone::Off } else if core.ear.peak < 0.01 { Tone::Muted } else { Tone::Good });
    if now > bar {
        pen.fill(color, 0.0, top, now, bar, bar / 2.0);
    }
    if peak > 3.0 {
        pen.fill(color, peak - 3.0, top - 2.0, 3.0, bar + 4.0, 1.5);
    }
}
