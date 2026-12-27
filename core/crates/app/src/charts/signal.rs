//! The signal graphs: what the engine hears, for a curious tuner or a bug report.

use super::live::time_axis;
use super::plot::{BAND, BOTTOM, FAINT, LOW, Plot, TOP, few_cents, nothing, put, word_width, words};
use super::{Core, Drawing, keyboard};
use crate::ear::FRAMES;
use crate::generated::Ink;
use crate::ink::{Pen, Place, };
use crate::words::{Say, exactly, number, say, signed};
use std::collections::VecDeque;
use std::f32::consts::PI;

/// These are redrawn about 25 times a second; faster can't be read.
const EVERY: f64 = 40.0;
const FFT: usize = 8192;
/// The spectrum's range: Hz, and dB below its top.
const LOWEST: f32 = 25.0;
const HIGHEST: f32 = 8000.0;
const DEEP: f32 = 80.0;
/// Spectrogram: columns, rows, and ms per column.
const COLUMNS: usize = 180;
const ROWS: usize = 200;
const COLUMN: f64 = 33.0;
/// The numbers beside the live graphs change this often, in ms; faster can't be read.
const WORDS: f64 = 250.0;

#[derive(Default)]
pub struct Signal {
    drawn_at: f64,
    due: bool,
    column_at: f64,
    /// Level of each spectrum bin in dB, from the newest sound.
    levels: Vec<f32>,
    columns: VecDeque<Vec<f32>>,
    loudest: f32,
    /// How far the two waves are scaled up.
    sound: Held,
    filtered: Held,
    said_at: f64,
    /// What the live graphs say beside their names.
    pub peak: Say,
    pub rise: Say,
}

/// A scale that rises at once and then falls slowly, so that a dying note is seen to shrink.
#[derive(Default)]
struct Held {
    value: f32,
    at: f64,
}
impl Held {
    fn at_least(&mut self, peak: f32, now: f64) -> f32 {
        let fallen = self.value * 0.5f32.powf(((now - self.at) / 8000.0).clamp(0.0, 10.0) as f32);
        self.at = now;
        self.value = peak.max(fallen).max(0.002);
        self.value
    }
}

fn is_signal(d: Drawing) -> bool {
    matches!(d, Drawing::Waveform | Drawing::Filtered | Drawing::Spectrum | Drawing::Spectrogram | Drawing::Onsets)
}
pub fn is_due(core: &Core, d: Drawing) -> bool {
    !is_signal(d) || core.charts.signal.due
}

/// Works out the spectrum when a graph that needs it is showing.
pub fn listen(core: &mut Core) {
    let (now, open) = (core.now, core.ear.is_open());
    let s = &mut core.charts.signal;
    s.due = open && now - s.drawn_at >= EVERY;
    if !s.due {
        return;
    }
    s.drawn_at = now;
    if now - s.said_at >= WORDS {
        s.said_at = now;
        let peak = core.ear.latest((core.ear.rate * 0.1) as usize).iter().fold(0f32, |p, v| p.max(v.abs()));
        core.charts.signal.peak = if peak > 1e-5 { say::graph_sound_peak(signed(20.0 * f64::from(peak.log10()), 0)) } else { say::graph_sound_silent() };
        core.charts.signal.rise = core.ear.frames.back().map_or(Say::Nothing, |f| say::graph_rises(number(f64::from(f.0), 0), number(f64::from(f.1), 0)));
    }
    if !core.charts.is_showing(Drawing::Spectrum) && !core.charts.is_showing(Drawing::Spectrogram) {
        return;
    }
    let mut re = core.ear.latest(FFT).to_vec();
    for (i, v) in re.iter_mut().enumerate() {
        *v *= 0.5 - 0.5 * (2.0 * PI * i as f32 / FFT as f32).cos();
    }
    let mut im = vec![0.0; FFT];
    transform(&mut re, &mut im);
    let s = &mut core.charts.signal;
    let is_first = s.levels.is_empty();
    s.levels = (0..FFT / 2).map(|i| 10.0 * ((re[i] * re[i] + im[i] * im[i]) * (4.0 / FFT as f32).powi(2) + 1e-12).log10()).collect();
    let top = s.levels.iter().fold(-100f32, |a, b| a.max(*b));
    // the scale falls slowly, so that a fading note is seen to fade
    s.loudest = if is_first { top } else { top.max(s.loudest - 0.5) }.clamp(-70.0, 0.0);
    if now - s.column_at >= COLUMN {
        s.column_at = now;
        let rate = core.ear.rate as f32;
        let row = |r: usize| level_between(&s.levels, rate, hertz(r as f32 / ROWS as f32), hertz((r + 1) as f32 / ROWS as f32));
        let column = (0..ROWS).map(|r| ((row(r) + 90.0) / 75.0).clamp(0.0, 1.0)).collect();
        s.columns.push_back(column);
        if s.columns.len() > COLUMNS {
            s.columns.pop_front();
        }
    }
}
/// The frequency at a share of the way along the axis: each octave takes the same room.
fn hertz(share: f32) -> f32 {
    LOWEST * (HIGHEST / LOWEST).powf(share)
}
fn share(hertz: f32) -> f32 {
    (hertz / LOWEST).ln() / (HIGHEST / LOWEST).ln()
}
fn level_between(levels: &[f32], rate: f32, low: f32, high: f32) -> f32 {
    let bin = |f: f32| f * FFT as f32 / rate;
    let (a, b) = (bin(low), bin(high));
    if b - a < 1.0 {
        // finer than the spectrum: between its two nearest bins
        let m = (a + b) / 2.0;
        let (i, t) = (m as usize, m.fract());
        return levels.get(i).copied().unwrap_or(-120.0) * (1.0 - t) + levels.get(i + 1).copied().unwrap_or(-120.0) * t;
    }
    levels[(a as usize).min(levels.len() - 1)..(b.ceil() as usize).min(levels.len())].iter().fold(-120.0, |a, b| a.max(*b))
}
/// Fourier transform in place, for a power of two.
fn transform(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let turns: Vec<(f32, f32)> = (0..half).map(|k| (-2.0 * PI * k as f32 / len as f32).sin_cos()).collect();
        for start in (0..n).step_by(len) {
            for (k, (s, c)) in turns.iter().enumerate() {
                let (a, b) = (start + k, start + k + half);
                let (r, i) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - r, im[a] - i);
                (re[a], im[a]) = (re[a] + r, im[a] + i);
            }
        }
        len *= 2;
    }
}

/// Room for the numbers on the left and along the bottom.
fn room(pen: &Pen, left: f32) -> (f32, f32, f32, f32) {
    (left, TOP, pen.width - 4.0, pen.height - if pen.height < LOW { 3.0 } else { BOTTOM })
}
/// A short stretch of sound, starting where it rises through zero, so that a steady tone stands still.
fn stretch(pen: &mut Pen, sound: &[f32], show: usize, rate: f64, scale: &mut Held, now: f64, color: Ink) {
    let length = 1000.0 * show as f64 / rate;
    let area = room(pen, 2.0);
    let p = Plot::inside(pen, area, (0.0, length), (-1.05, 1.05));
    p.across_axis(pen, &[0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0], |v| say::drawing_milliseconds(exactly(v)));
    pen.line(Ink::Line, 1.0, &[(p.left, p.y_held(0.0)), (p.right, p.y_held(0.0))]);
    let start = (1..sound.len().saturating_sub(show)).find(|i| sound[i - 1] <= 0.0 && sound[*i] > 0.0).unwrap_or(0);
    let part = &sound[start..(start + show).min(sound.len())];
    let most = scale.at_least(part.iter().fold(0f32, |p, v| p.max(v.abs())), now);
    // two points for each point of screen, of the part in view
    let (from, to) = ((pen.view.x.0 * part.len() as f64) as usize, ((pen.view.x.1 * part.len() as f64).ceil() as usize).min(part.len()));
    let step = ((to - from) as f32 / pen.width / 2.0).max(1.0);
    let points: Vec<(f32, f32)> = (0..((to - from) as f32 / step) as usize)
        .map(|i| {
            let at = from + (i as f32 * step) as usize;
            (p.x(at as f64 / part.len() as f64 * length), p.y_held(f64::from(part[at] / most)))
        })
        .collect();
    pen.clip();
    pen.line(color, 1.5, &points);
    pen.unclip();
}
pub fn waveform(pen: &mut Pen, core: &mut Core) {
    let show = (core.ear.rate * 0.05) as usize;
    let sound = core.ear.latest(3 * show).to_vec();
    stretch(pen, &sound, show, core.ear.rate, &mut core.charts.signal.sound, core.now, Ink::Text);
}
pub fn filtered(pen: &mut Pen, core: &mut Core) {
    let frequency = core.ear.wave.frequency() as f32;
    let rate = core.ear.rate as f32;
    // twenty waves, whatever the pitch
    let show = ((20.0 * rate / frequency) as usize).clamp(64, 24_000);
    let mut sound = core.ear.latest(show * 2 + (rate * 0.1) as usize).to_vec();
    let w = 2.0 * PI * frequency.min(0.45 * rate) / rate;
    let a = w.sin() / 60.0;
    let (mut z1, mut z2) = (0.0, 0.0);
    for v in &mut sound {
        let y = a / (1.0 + a) * *v + z1;
        z1 = 2.0 * w.cos() / (1.0 + a) * y + z2;
        z2 = -a / (1.0 + a) * *v - (1.0 - a) / (1.0 + a) * y;
        *v = y;
    }
    let settled = sound.len() - 2 * show;
    stretch(pen, &sound[settled..], show, core.ear.rate, &mut core.charts.signal.filtered, core.now, Ink::Accent);
}

/// Names round frequencies along the bottom, more of them the closer the look.
fn hertz_axis(pen: &mut Pen, p: &Plot) {
    let mut last = f32::NEG_INFINITY;
    let close = pen.view.x.1 - pen.view.x.0 < 0.4;
    for ten in [10.0, 100.0, 1000.0f32] {
        for i in 1..=9 {
            let f = ten * i as f32;
            let at = f64::from(share(f));
            if !(0.0..=1.0).contains(&at) || !p.shows(at) || (!close && !matches!(i, 1 | 2 | 5)) {
                continue;
            }
            let x = p.x(at);
            pen.alpha(FAINT).line(Ink::Line, 1.0, &[(x, p.top), (x, p.bottom)]);
            pen.alpha(1.0);
            let name = pen.word(if f >= 1000.0 { say::drawing_thousands(exactly(f64::from(f / 1000.0))) } else { Say::Number(number(f64::from(f), 0)) });
            let half = word_width(&name) / 2.0;
            if x - half > last + 8.0 && x + half < pen.width && pen.height >= LOW {
                put(pen, Ink::TextMuted, x, pen.height, Place::Middle, Place::End, name);
                last = x + half;
            }
        }
    }
}
/// Where the partials of the key on screen are, or belong when its last strike wasn't measured: number, Hz, and whether the
/// string's fit used it.
fn partials_of(core: &Core) -> (Option<u8>, bool, Vec<(u32, f64, bool)>) {
    let Some(n) = core.tune.shown.key else { return (None, false, Vec::new()) };
    if let Some((_, string)) = core.tune.partials.as_ref().filter(|p| p.0 == n) {
        return (Some(n), true, string.partials.iter().map(|p| (p.0, p.1, p.3)).collect());
    }
    let k = crate::curves::key(n);
    (Some(n), false, (1..=30).map(|p| (p, core.curves.partial(k, p), false)).take_while(|p| p.1 < f64::from(HIGHEST)).collect())
}
/// What the colours over the spectrum mean.
pub fn spectrum_words(core: &Core) -> Say {
    match partials_of(core) {
        (Some(n), true, _) => say::graph_spectrum(n),
        (Some(n), false, _) => say::graph_spectrum_expected(n),
        _ => Say::Nothing,
    }
}
pub fn spectrum(pen: &mut Pen, core: &Core) {
    let s = &core.charts.signal;
    let area = room(pen, 30.0);
    let p = Plot::inside(pen, area, (0.0, 1.0), (f64::from(s.loudest - DEEP), f64::from(s.loudest + 6.0)));
    hertz_axis(pen, &p);
    if s.levels.is_empty() {
        return p.nothing(pen, say::drawing_spectrum_empty());
    }
    p.value_axis(pen, &[1.0, 2.0, 5.0, 10.0, 20.0, 40.0], |v| Say::Number(signed(v, 0)));
    pen.clip();
    let (_, measured, list) = partials_of(core);
    let tall = (p.bottom - p.top) * 0.2;
    for (number, f, used) in list {
        let at = f64::from(share(f as f32));
        if !p.shows(at) {
            continue;
        }
        let (x, color) = (p.x(at), if !measured { Ink::Accent } else if used { Ink::Good } else { Ink::Near });
        pen.alpha(if measured { 0.9 } else { 0.5 }).dashed(color, 1.5, if measured { 0.0 } else { 3.0 }, &[(x, p.top), (x, p.top + tall)]);
        pen.alpha(1.0);
        if pen.height > 90.0 && (number <= 8 || number % 5 == 0) {
            words(pen, color, x + 3.0, p.top, Place::Start, Place::Start, Say::Count(number as usize));
        }
    }
    let rate = core.ear.rate as f32;
    let n = ((p.right - p.left) / 1.5) as usize;
    let at = |i: usize| pen.view.x.0 + (pen.view.x.1 - pen.view.x.0) * i as f64 / n as f64;
    let line: Vec<(f32, f32)> = (0..n).map(|i| (p.x(at(i)), p.y_held(f64::from(level_between(&s.levels, rate, hertz(at(i) as f32), hertz(at(i + 1) as f32)))))).collect();
    let mut under = line.clone();
    under.extend([(p.right, p.bottom), (p.left, p.bottom)]);
    pen.alpha(0.12).shape(Ink::Text, &under);
    pen.alpha(1.0).line(Ink::Text, 1.25, &line);
    pen.unclip();
}
/// Sound over time and pitch, with the keyboard along the side, so that a line of colour can be read as a key.
pub fn spectrogram(pen: &mut Pen, core: &Core) {
    let s = &core.charts.signal;
    let area = room(pen, 22.0);
    let seconds = COLUMNS as f64 * COLUMN / 1000.0;
    let p = Plot::inside(pen, area, (-seconds, 0.0), (0.0, 1.0));
    time_axis(pen, &p);
    let (view, wide, high) = (pen.view, p.right - p.left, p.bottom - p.top);
    // the cells in view, no finer than can be seen
    let cells = |share: (f64, f64), all: usize| ((share.0 * all as f64) as usize, ((share.1 * all as f64).ceil() as usize).min(all));
    let ((c0, c1), (r0, r1)) = (cells(view.x, COLUMNS), cells(view.y, ROWS));
    let every = (((r1 - r0) as f32 / (high / 1.5)).ceil() as usize).max(1);
    let rows = (r1 - r0) / every;
    let missing = COLUMNS - s.columns.len();
    let heat = (c0..c1).flat_map(|c| {
        let column = c.checked_sub(missing).map(|c| &s.columns[c]);
        (0..rows).map(move |r| column.map_or(0.0, |c| c[r0 + r * every..r0 + (r + 1) * every].iter().fold(0f32, |a, b| a.max(*b))))
    });
    let heat: Vec<f32> = heat.collect();
    let across = |c: usize| p.left + ((c as f64 / COLUMNS as f64 - view.x.0) / (view.x.1 - view.x.0)) as f32 * wide;
    let up = |r: usize| p.bottom - ((r as f64 / ROWS as f64 - view.y.0) / (view.y.1 - view.y.0)) as f32 * high;
    let top = up(r0 + rows * every);
    pen.fill(Ink::Heat0, p.left, p.top, wide, high, 0.0);
    pen.clip();
    pen.heat((across(c0), top, across(c1) - across(c0), up(r0) - top), c1 - c0, rows, &heat);
    let shown = core.tune.shown.key;
    let half = 2f64.powf(1.0 / 24.0);
    let height = |f: f64| p.y_held(f64::from(share(f as f32)));
    let semitone = height(440.0) - height(440.0 * half * half);
    let mut last = f32::INFINITY;
    for n in 1..=88u8 {
        let f = core.curves.partial(crate::curves::key(n), 1);
        let y = height(f);
        let is_c = n % 12 == 4;
        if !(p.top..=p.bottom).contains(&y) {
            continue;
        }
        if shown == Some(n) {
            pen.alpha(0.9).line(Ink::Heat4, 1.5, &[(p.left, y), (p.right, y)]);
        } else if is_c || semitone > 5.0 {
            pen.alpha(if is_c { 0.3 } else { 0.1 }).line(Ink::Heat4, 1.0, &[(p.left, y), (p.right, y)]);
        }
        if (is_c || shown == Some(n) || semitone > 14.0) && last - y > 13.0 {
            pen.alpha(0.9);
            words(pen, Ink::Heat4, p.left + 4.0, y - 2.0, Place::Start, Place::End, Say::Key(n));
            last = y;
        }
    }
    pen.alpha(1.0).unclip();
    pen.fill(Ink::Heat4, 0.0, p.top, p.left - 2.0, high, 0.0);
    for n in 1..=88u8 {
        let f = core.curves.partial(crate::curves::key(n), 1);
        let (a, b) = (height(f * half).max(p.top), height(f / half).min(p.bottom));
        if b <= a {
            continue;
        }
        if shown == Some(n) {
            pen.fill(Ink::Accent, 0.0, a, p.left - 2.0, b - a, 0.0);
        } else if keyboard::is_black(n) {
            pen.fill(Ink::Heat0, 0.0, a, (p.left - 2.0) * 0.62, b - a, 0.0);
        }
    }
}

/// The partials of the last strike: how loud each is, and how far above its harmonic.
pub fn partials(pen: &mut Pen, core: &Core) {
    let Some((_, string)) = &core.tune.partials else { return nothing(pen, say::drawing_partials_empty()) };
    let list = &string.partials;
    let above = |p: &(u32, f64, f64, bool)| openpianotuner_dsp::cents(p.1, f64::from(p.0) * string.fundamental);
    let Some(last) = list.last() else { return nothing(pen, say::drawing_partials_none()) };
    let most = list.iter().map(above).fold(4.0, f64::max) * 1.12;
    let loudest = list.iter().map(|p| p.2).fold(f64::NEG_INFINITY, f64::max);
    let p = Plot::new(pen, 34.0, (0.3, f64::from(last.0) + 0.7), (0.0, most));
    p.value_axis(pen, &[0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0], few_cents);
    let step = p.x(2.0) - p.x(1.0);
    let mut right = f32::NEG_INFINITY;
    for q in list.iter().filter(|q| p.shows(f64::from(q.0))) {
        let x = p.x(f64::from(q.0));
        let name = pen.word(Say::Count(q.0 as usize));
        let half = word_width(&name) / 2.0;
        if pen.height >= LOW && x - half > right + 5.0 {
            put(pen, Ink::TextMuted, x, pen.height, Place::Middle, Place::End, name);
            right = x + half;
        }
    }
    pen.clip();
    for q in list {
        // bars for loudness over a range of 60 dB
        let tall = ((q.2 - loudest + 60.0) / 60.0).clamp(0.02, 1.0) as f32 * (p.bottom - p.top);
        pen.alpha(0.2).fill(if q.3 { Ink::Good } else { Ink::TextMuted }, p.x(f64::from(q.0)) - step * 0.36, p.bottom - tall, step * 0.72, tall, 1.0);
    }
    let b = string.b;
    let law: Vec<(f32, f32)> = (0..=60)
        .map(|i| {
            let k = 1.0 + (f64::from(last.0) - 1.0) * f64::from(i) / 60.0;
            (p.x(k), p.y_held(600.0 * (1.0 + b * k * k).log2()))
        })
        .collect();
    pen.alpha(1.0).line(Ink::TextSecondary, 1.25, &law);
    for q in list {
        let (x, y) = (p.x(f64::from(q.0)), p.y_held(above(q)));
        if q.3 { pen.dot(Ink::Good, x, y, 3.0) } else { pen.ring(Ink::Near, 1.5, x, y, 2.8) }
    }
    pen.unclip();
}
pub fn partials_words(core: &Core) -> Say {
    core.tune.partials.as_ref().map_or(Say::Nothing, |(n, s)| {
        let stiff = crate::sweep::stiffness_cents(s.b);
        say::graph_partials(*n, s.partials.iter().filter(|p| p.3).count(), s.partials.len(), number(s.fundamental, 2), number(stiff, 2))
    })
}

/// How sharply the sound rises, against the level that counts as a new sound.
pub fn onsets(pen: &mut Pen, core: &Core) {
    let ear = &core.ear;
    // high rises are squeezed, or the bar would be lost at the bottom
    let squeezed = |v: f32| f64::from(v.max(0.0)).ln_1p();
    let top = squeezed(ear.frames.iter().map(|f| f.0.max(f.1)).fold(40.0, f32::max));
    let area = room(pen, 30.0);
    let p = Plot::inside(pen, area, (-(FRAMES as f64) / 100.0, 0.0), (0.0, top * 1.05));
    time_axis(pen, &p);
    let mut last = f32::INFINITY;
    for v in [0.0, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1000.0, 3000.0f32] {
        let y = p.y(squeezed(v));
        if p.holds(squeezed(v)) && last - y > 17.0 {
            p.mark(pen, squeezed(v), Say::Number(number(f64::from(v), 0)));
            last = y;
        }
    }
    let x = |i: usize| p.x((i as f64 - ear.frames.len() as f64) / 100.0);
    let line: Vec<(f32, f32)> = ear.frames.iter().enumerate().map(|(i, f)| (x(i), p.y_held(squeezed(f.0)))).collect();
    let bar: Vec<(f32, f32)> = ear.frames.iter().enumerate().map(|(i, f)| (x(i), p.y_held(squeezed(f.1)))).collect();
    pen.clip();
    for at in &ear.onsets {
        if let Some(i) = ear.frames.len().checked_sub((ear.frame - at) as usize + 1) {
            pen.alpha(BAND + 0.3).fill(Ink::Good, x(i) - 1.0, p.top, 2.0, p.bottom - p.top, 0.0);
        }
    }
    pen.alpha(1.0).line(Ink::Accent, 1.25, &line);
    pen.dashed(Ink::TextMuted, 1.25, 3.0, &bar);
    pen.unclip();
}
