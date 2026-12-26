//! The signal graphs: what the engine hears, for a curious tuner or a bug report.

use super::plot::{BAND, FAINT, Plot, nothing, word_width, words, words_inside};
use super::{Core, Drawing};
use crate::ear::FRAMES;
use crate::generated::Ink;
use crate::ink::{Pen, Place};
use crate::wording;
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
const COLUMNS: usize = 90;
const ROWS: usize = 48;
const COLUMN: f64 = 66.0;

#[derive(Default)]
pub struct Signal {
    drawn_at: f64,
    due: bool,
    column_at: f64,
    /// Level of each spectrum bin in dB, from the newest sound.
    levels: Vec<f32>,
    columns: VecDeque<Vec<f32>>,
    loudest: f32,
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

fn title(pen: &mut Pen, text: &str) {
    words(pen, Ink::TextMuted, 2.0, 0.0, Place::Start, Place::Start, text);
}
/// A short stretch of sound, starting where it rises through zero, so that a steady tone stands still.
fn stretch(pen: &mut Pen, sound: &[f32], show: usize, name: &str, color: Ink) {
    title(pen, name);
    let (w, h) = (pen.width, pen.height);
    let middle = h / 2.0 + 4.0;
    pen.line(Ink::Line, 1.0, &[(0.0, middle), (w, middle)]);
    let start = (1..sound.len().saturating_sub(show)).find(|i| sound[i - 1] <= 0.0 && sound[*i] > 0.0).unwrap_or(0);
    let part = &sound[start..(start + show).min(sound.len())];
    let peak = part.iter().fold(0f32, |p, v| p.max(v.abs())).max(0.002);
    let high = (middle - 14.0).min(h - middle - 2.0);
    let step = (part.len() as f32 / w / 1.5).max(1.0);
    let points: Vec<(f32, f32)> = (0..(part.len() as f32 / step) as usize)
        .map(|i| {
            let at = i as f32 * step;
            (at / part.len() as f32 * w, middle - part[at as usize] / peak * high)
        })
        .collect();
    pen.line(color, 1.5, &points);
}
pub fn waveform(pen: &mut Pen, core: &mut Core) {
    let show = (core.ear.rate * 0.03) as usize;
    let sound = core.ear.latest(3 * show).to_vec();
    stretch(pen, &sound, show, "30 ms", Ink::Text);
}
pub fn filtered(pen: &mut Pen, core: &mut Core) {
    let frequency = core.ear.wave.frequency() as f32;
    let rate = core.ear.rate as f32;
    // twelve waves, whatever the pitch
    let show = ((12.0 * rate / frequency) as usize).clamp(64, 24_000);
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
    stretch(pen, &sound[settled..], show, &format!("around {frequency:.0} Hz"), Ink::Accent);
}

/// Names round frequencies along the bottom.
fn hertz_axis(pen: &mut Pen, bottom: f32) {
    let mut last = f32::NEG_INFINITY;
    for (f, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k")] {
        let x = share(f) * pen.width;
        pen.alpha(FAINT).line(Ink::Line, 1.0, &[(x, 0.0), (x, bottom)]);
        pen.alpha(1.0);
        let half = word_width(name) / 2.0;
        if x - half > last + 8.0 && pen.height > 50.0 {
            words_inside(pen, Ink::TextMuted, x, pen.height, Place::End, name);
            last = x + half;
        }
    }
}
pub fn spectrum(pen: &mut Pen, core: &Core) {
    let bottom = if pen.height > 50.0 { pen.height - 15.0 } else { pen.height };
    hertz_axis(pen, bottom);
    let s = &core.charts.signal;
    if s.levels.is_empty() {
        return nothing(pen, "No sound yet");
    }
    // where the partials of the key on screen belong
    if let Some(n) = core.tune.shown.key {
        let k = crate::curves::key(n);
        for p in 1..=8 {
            let x = share(core.curves.partial(k, p) as f32) * pen.width;
            if x < pen.width {
                pen.alpha(0.5).line(Ink::Accent, 1.0, &[(x, 0.0), (x, bottom)]);
            }
        }
        pen.alpha(1.0);
    }
    let rate = core.ear.rate as f32;
    let n = (pen.width / 1.5) as usize;
    let y = |v: f32| (1.0 - (v - s.loudest + DEEP) / DEEP).clamp(0.0, 1.0) * (bottom - 4.0) + 4.0;
    let line: Vec<(f32, f32)> = (0..n).map(|i| (i as f32 / (n - 1) as f32 * pen.width, y(level_between(&s.levels, rate, hertz(i as f32 / n as f32), hertz((i + 1) as f32 / n as f32))))).collect();
    let mut under = line.clone();
    under.extend([(pen.width, bottom), (0.0, bottom)]);
    pen.alpha(0.12).shape(Ink::Text, &under);
    pen.alpha(1.0).line(Ink::Text, 1.25, &line);
}
pub fn spectrogram(pen: &mut Pen, core: &Core) {
    let s = &core.charts.signal;
    let missing = COLUMNS - s.columns.len();
    pen.heat(COLUMNS, ROWS, std::iter::repeat_n(0.0, missing * ROWS).chain(s.columns.iter().flatten().copied()));
}

/// The partials of the last strike: how loud each is, and how far above its harmonic.
pub fn partials(pen: &mut Pen, core: &Core) {
    let Some((n, string)) = &core.tune.partials else { return nothing(pen, "The partials of a strike show here") };
    let list = &string.partials;
    let above = |p: &(u32, f64, f64, bool)| opentuner_dsp::cents(p.1, f64::from(p.0) * string.fundamental);
    let (Some(last), false) = (list.last(), list.is_empty()) else { return nothing(pen, "No partials were read") };
    let most = list.iter().map(above).fold(4.0, f64::max) * 1.12;
    let loudest = list.iter().map(|p| p.2).fold(f64::NEG_INFINITY, f64::max);
    let mut p = Plot::new(pen, 28.0, (0.3, f64::from(last.0) + 0.7), (0.0, most));
    p.top += 11.0;
    p.value_axis(pen, &[1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0], |v| format!("{v:.0}"));
    let step = p.x(2.0) - p.x(1.0);
    let mut right = f32::NEG_INFINITY;
    for q in list {
        let x = p.x(f64::from(q.0));
        // bars for loudness over a range of 60 dB
        let tall = ((q.2 - loudest + 60.0) / 60.0).clamp(0.02, 1.0) as f32 * (p.bottom - p.top);
        pen.alpha(0.14).fill(Ink::Text, x - step * 0.36, p.bottom - tall, step * 0.72, tall, 1.0);
        let name = q.0.to_string();
        let half = word_width(&name) / 2.0;
        if pen.height > 64.0 && x - half > right + 5.0 {
            pen.alpha(1.0);
            words(pen, Ink::TextMuted, x, pen.height, Place::Middle, Place::End, name);
            right = x + half;
        }
    }
    let b = string.b;
    let law: Vec<(f32, f32)> = (0..=40)
        .map(|i| {
            let k = 1.0 + (f64::from(last.0) - 1.0) * f64::from(i) / 40.0;
            (p.x(k), p.y_held(600.0 * (1.0 + b * k * k).log2()))
        })
        .collect();
    pen.alpha(1.0).line(Ink::TextSecondary, 1.25, &law);
    for q in list {
        let (x, y) = (p.x(f64::from(q.0)), p.y_held(above(q)));
        if q.3 { pen.dot(Ink::Accent, x, y, 3.0) } else { pen.ring(Ink::TextMuted, 1.25, x, y, 2.8) }
    }
    let name = format!("{}: cents above the harmonic", wording::name(*n));
    if word_width(&name) < p.right - p.left {
        words(pen, Ink::TextSecondary, p.left + 4.0, 0.0, Place::Start, Place::Start, name);
    }
}

/// How sharply the sound rises, against the level that counts as a new sound.
pub fn onsets(pen: &mut Pen, core: &Core) {
    let ear = &core.ear;
    let top = ear.frames.iter().map(|f| f.0.max(f.1)).fold(30.0, f32::max);
    // high rises are squeezed, or the bar would be lost at the bottom
    let y = |v: f32| pen.height - 2.0 - (v.max(0.0) / top).sqrt() * (pen.height - 16.0);
    let x = |i: usize| (i + FRAMES - ear.frames.len()) as f32 / (FRAMES - 1) as f32 * pen.width;
    let line: Vec<(f32, f32)> = ear.frames.iter().enumerate().map(|(i, f)| (x(i), y(f.0))).collect();
    let bar: Vec<(f32, f32)> = ear.frames.iter().enumerate().map(|(i, f)| (x(i), y(f.1))).collect();
    let marks: Vec<f32> = ear.onsets.iter().filter_map(|at| Some(x((ear.frames.len()).checked_sub((ear.frame - at) as usize + 1)?))).collect();
    let tall = pen.height - 14.0;
    for m in marks {
        pen.alpha(BAND + 0.1).fill(Ink::Accent, m - 1.5, 14.0, 3.0, tall, 0.0);
    }
    pen.alpha(1.0).line(Ink::Text, 1.25, &line);
    pen.dashed(Ink::Near, 1.25, 3.0, &bar);
    title(pen, "sharp rises, last 4 seconds");
}
