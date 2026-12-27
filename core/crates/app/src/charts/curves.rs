//! Charts over the keyboard: the tuning curve with readings on it, the strings' stiffness, and the methods compared.

use super::plot::{CENT_STEPS, FAINT, Plot, cents_range, few_cents, within, words};
use super::{Core, ink};
use crate::curves::{self, CLOSE, key};
use crate::generated::{Ink, Tone};
use crate::ink::{Pen, Place};
use crate::methods::example_pull;
use crate::store::Strike;
use crate::sweep::{Quality, stiffness_cents};
use crate::words::{Say, exactly, say};
use openpianotuner_dsp::KEY_COUNT;
use openpianotuner_tuning::{RaiseRule, Temperament};
use std::collections::BTreeMap;

/// Where a dot is, and the strike and key it stands for.
pub type Hit = (f32, f32, String, u8);

fn dot_size(pen: &Pen) -> f32 {
    (pen.width / 130.0).clamp(2.6, 4.5)
}
#[allow(clippy::too_many_arguments)]
/// A reading on a chart of cents: its uncertainty, a line to where it should be, and a dot.
fn reading(pen: &mut Pen, p: &Plot, n: u8, target: f64, off: f64, sigma: f64, color: Ink, size: f32) {
    let (x, v) = (p.x(f64::from(n)), target + off);
    if off.abs() > CLOSE {
        pen.alpha(0.35).line(color, 1.0, &[(x, p.y_held(target)), (x, p.y_held(v))]);
        pen.alpha(1.0);
    }
    if !p.holds(v) {
        return p.beyond(pen, color, x, off > 0.0);
    }
    if sigma > 0.0 {
        pen.alpha(0.6).line(color, 1.0, &[(x, p.y_held(v + sigma)), (x, p.y_held(v - sigma))]);
        pen.alpha(1.0);
    }
    pen.dot(color, x, p.y(v), size);
}

/// Each key's latest reading against the curve in force. Gives back where the dots are, for tapping.
pub fn tune(pen: &mut Pen, core: &Core) -> Vec<Hit> {
    let curve = core.curves.drawn();
    let mut latest: BTreeMap<u8, &Strike> = BTreeMap::new();
    for s in core.store.in_visit(&core.store.visit().id) {
        latest.insert(s.key, s);
    }
    let shown = &core.tune.shown;
    let live = core.tune.following.and(shown.key.zip(shown.cents));
    let off = |n: &u8, s: &Strike| live.filter(|l| l.0 == *n).map_or_else(|| core.curves.off(s), |l| l.1);
    let read = latest.iter().map(|(n, s)| curve[usize::from(*n) - 1] + off(n, s));
    let (low, high) = cents_range(curve.iter().flat_map(|c| [c - 6.0, c + 6.0]).chain(read), 10.0, 90.0);
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    pen.clip();
    let x = p.x(f64::from(core.tune.key));
    pen.alpha(0.1).fill(Ink::Text, x - p.step().max(5.0) / 2.0, p.top, p.step().max(5.0), p.bottom - p.top, 2.0);
    pen.alpha(1.0);
    p.band(pen, &curve);
    p.curve(pen, Ink::TextSecondary, 1.25, 0.0, &curve);
    if let Some(plan) = &core.curves.raise {
        let aims = std::array::from_fn(|i| curve[i] + plan.over[i]);
        p.curve(pen, Ink::Accent, 1.25, 4.0, &aims);
    }
    let size = dot_size(pen);
    let mut hits = Vec::new();
    for (n, s) in latest.iter().filter(|(n, _)| live.is_none_or(|l| l.0 != **n)) {
        let c = core.curves.off(s);
        reading(pen, &p, *n, curve[usize::from(*n) - 1], c, s.sigma.unwrap_or(0.0), ink(curves::tone(c)), size);
        hits.push((p.x(f64::from(*n)), p.y_held(curve[usize::from(*n) - 1] + c), s.id.clone(), *n));
    }
    if let Some((n, c)) = live {
        let (at, y) = (p.x(f64::from(n)), p.y_held(curve[usize::from(n) - 1] + c));
        hits.push((at, y, String::new(), n));
        pen.dot(Ink::Surface, at, y, size + 4.0);
        pen.ring(Ink::Text, 1.5, at, y, size + 3.0);
        pen.dot(ink(curves::tone(c)), at, y, size + 0.5);
    }
    pen.unclip();
    hits
}

/// Every key of a visit before and after, for the client. Gives back where the dots are, for tapping.
pub fn client(pen: &mut Pen, core: &Core) -> Vec<Hit> {
    let curve = core.curves.drawn();
    let strikes = core.store.by_key(&core.client_visit());
    let view = core.store.settings.client_view.as_str();
    let shown: Vec<(u8, Option<&Strike>, Option<&Strike>)> = strikes.iter().map(|(n, k)| (*n, k.before.filter(|_| view != "after"), k.after.filter(|_| view != "before"))).collect();
    let off = |s: &Strike| core.curves.off(s);
    // a stray reading or two may lie outside; the bulk decides the scale
    let mut far: Vec<f64> = shown.iter().flat_map(|k| [k.1, k.2]).flatten().map(|s| off(s).abs()).collect();
    far.sort_by(f64::total_cmp);
    let room = far.get(far.len() * 97 / 100).map_or(8.0, |m| (m + 3.0).clamp(8.0, 50.0));
    let read = shown.iter().flat_map(|k| [k.1, k.2].into_iter().flatten().map(|s| curve[usize::from(k.0) - 1] + off(s).clamp(-room, room)));
    let around = curve.iter().flat_map(|c| [c - 5.0, c + 5.0]).chain(read);
    let (low, high) = cents_range(around, 5.0, 90.0);
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    p.band(pen, &curve);
    p.curve(pen, Ink::TextSecondary, 1.25, 0.0, &curve);
    let size = dot_size(pen) + 0.3;
    let mut hits = Vec::new();
    let at = |n: u8, s: &Strike| (p.x(f64::from(n)), p.y_held(curve[usize::from(n) - 1] + off(s)));
    for (n, before, after) in &shown {
        if let (Some(b), Some(a)) = (before, after) {
            pen.alpha(0.3).line(Ink::TextSecondary, 1.0, &[at(*n, b), at(*n, a)]);
        }
    }
    pen.alpha(1.0);
    let playing = core.client.playing_strike();
    // hollow for before, solid for after, and after on top
    for (solid, pick) in [(false, 1), (true, 2)] {
        for k in &shown {
            let Some(s) = (if pick == 1 { k.1 } else { k.2 }) else { continue };
            let color = ink(curves::tone(off(s)));
            let (x, y) = at(k.0, s);
            if playing == Some(s.id.as_str()) {
                pen.alpha(0.25).dot(Ink::Accent, x, y, size + 6.0);
                pen.alpha(1.0).ring(Ink::Accent, 1.5, x, y, size + 6.0);
            }
            if solid {
                pen.dot(color, x, y, size);
            } else {
                pen.dot(Ink::Surface, x, y, size);
                pen.ring(color, 1.4, x, y, size - 0.3);
            }
            hits.push((x, y, s.id.clone(), k.0));
        }
    }
    if shown.is_empty() {
        p.nothing(pen, say::drawing_client_empty());
    }
    hits
}

/// The tuning curve the sweep gives so far, with earlier fits behind it and each key's reading on it.
pub fn sweep(pen: &mut Pen, core: &Core) {
    let Some(live) = core.curves.latest_live() else { return };
    let locked = core.store.piano().lock.is_some();
    let curve = if locked { core.curves.drawn() } else { live.curve.first_partial };
    let before = core.sweep.pass;
    let mut strikes: BTreeMap<u8, &Strike> = BTreeMap::new();
    for s in core.store.in_visit(&core.store.visit().id).filter(|s| s.pass == before) {
        strikes.insert(s.key, s);
    }
    // where the string's first partial was, against the curve drawn
    let c = if locked { core.curves.curve() } else { &live.curve };
    let off = |s: &Strike| if s.partial > 0 { c.off_target(curves::key(s.key), u32::from(s.partial), s.frequency) } else { s.cents };
    let mut far: Vec<f64> = strikes.values().map(|s| off(s).abs()).collect();
    far.sort_by(f64::total_cmp);
    let room = far.get(far.len() * 95 / 100).map_or(0.0, |m| (m + 2.0).min(50.0));
    let around = curve.iter().flat_map(|v| [v - 2.0, v + 2.0]).chain(strikes.iter().map(|(n, s)| curve[usize::from(*n) - 1] + off(s).clamp(-room, room)));
    let (low, high) = cents_range(around, 10.0, 90.0);
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    p.band(pen, &curve);
    if !locked {
        let fits = &core.sweep.fits;
        for (i, f) in fits.iter().rev().skip(1).take(5).enumerate() {
            pen.alpha(0.35 - 0.06 * i as f32);
            p.curve(pen, Ink::TextMuted, 1.0, 0.0, &f.0);
        }
        pen.alpha(1.0);
    }
    let ink_of_curve = if locked { Ink::Good } else { Ink::Text };
    let measured = live.strings.len();
    // a typical piano's curve is only a guess
    p.curve(pen, ink_of_curve, 1.75, if measured == 0 && !locked { 4.0 } else { 0.0 }, &curve);
    let size = dot_size(pen);
    for (n, s) in &strikes {
        let d = off(s);
        reading(pen, &p, *n, curve[usize::from(*n) - 1], d, s.sigma.unwrap_or(0.0), ink(curves::tone(d)), size);
    }
}

/// Stiffness of each string on a scale that multiplies, with the line through them. Wound strings fall, plain ones rise.
pub fn stiffness(pen: &mut Pen, core: &Core) {
    stiffness_with(pen, core, false);
}
/// The same with the tuning curve it leads to, in dashes on a scale of its own.
pub fn stiffness_and_curve(pen: &mut Pen, core: &Core) {
    stiffness_with(pen, core, true);
}
fn stiffness_with(pen: &mut Pen, core: &Core, with_curve: bool) {
    let Some(live) = core.curves.latest_live() else { return };
    let ten = |b: f64| stiffness_cents(b.max(1e-7)).log10();
    let fit: [f64; 88] = live.model.all().map(ten);
    let read: Vec<(u8, f64, f64)> = live.strings.iter().map(|s| (s.key.number() as u8, ten(s.inharmonicity), s.ln_sigma.min(1.0) / std::f64::consts::LN_10)).collect();
    let (low, high) = fit.iter().copied().chain(read.iter().map(|r| r.1)).fold((-1.0, 0.7), |(a, b): (f64, f64), v| (a.min(v - 0.08), b.max(v + 0.08)));
    let (low, high) = (low.max(-2.3), high.min(1.7));
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    let mut last = f32::INFINITY;
    for v in [0.01, 0.02, 0.03, 0.05, 0.1, 0.2, 0.3, 0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0f64] {
        let y = p.y(v.log10());
        if p.holds(v.log10()) && last - y > 26.0 {
            pen.alpha(FAINT).line(Ink::Line, 1.0, &[(p.left, y), (p.right, y)]);
            pen.alpha(1.0);
            words(pen, Ink::TextMuted, p.left - 5.0, within(y, pen.height, 6.0), Place::End, Place::Middle, Say::Number(exactly(v)));
            last = y;
        }
    }
    if let Some(k) = live.model.lowest_plain {
        // where copper-wound strings give way to plain ones
        let x = p.x(f64::from(k.number()) - 0.5);
        if p.shows(f64::from(k.number()) - 0.5) {
            pen.dashed(Ink::TextMuted, 1.0, 3.0, &[(x, p.top), (x, p.bottom)]);
        }
        if pen.height > 90.0 && p.shows(f64::from(k.number()) - 0.5) {
            words(pen, Ink::TextMuted, x - 5.0, p.top, Place::End, Place::Start, say::drawing_wound());
            words(pen, Ink::TextMuted, x + 5.0, p.top, Place::Start, Place::Start, say::drawing_plain());
        }
    }
    pen.clip();
    if with_curve {
        let curve = core.curves.drawn();
        let reach = curve.iter().fold(20.0, |a: f64, c| a.max(c.abs())) * 1.1;
        let level = |c: f64| low + (high - low) * (0.5 + 0.5 * c / reach);
        p.curve(pen, Ink::Near, 1.5, 4.0, &curve.map(level));
    }
    p.curve(pen, Ink::TextSecondary, 1.5, if read.is_empty() { 4.0 } else { 0.0 }, &fit);
    let size = dot_size(pen);
    for (n, v, sigma) in read {
        let weak = core.sweep.keys.get(&n).is_some_and(|k| k.quality == Quality::Weak);
        let color = if weak { Ink::Near } else { Ink::Good };
        let x = p.x(f64::from(n));
        pen.alpha(0.6).line(color, 1.25, &[(x, p.y_held(v + sigma)), (x, p.y_held(v - sigma))]);
        pen.alpha(1.0).dot(color, x, p.y_held(v), size);
    }
    pen.unclip();
}

/// Every method's curve on this piano's strings and the fixed tables, the chosen one heavy, and over them where the sweep
/// found the strings if that is asked for: the nearer to the chosen curve, the better its colour.
pub fn methods(pen: &mut Pen, core: &Core) {
    let all = &core.compared.curves;
    let used = core.curve_in_use();
    let Some((_, chosen)) = all.iter().find(|c| c.0 == used) else { return };
    let swept = if core.store.settings.sweep_on_curves { core.swept() } else { BTreeMap::new() };
    let (low, high) = cents_range(all.iter().flat_map(|c| c.1).map(|v| v * 1.05).chain(swept.values().copied()), 10.0, 70.0);
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    pen.alpha(0.55);
    for (_, curve) in all.iter().filter(|c| c.0 != used) {
        p.curve(pen, Ink::TextMuted, 1.0, 0.0, curve);
    }
    pen.alpha(1.0);
    p.curve(pen, Ink::Accent, 2.5, 0.0, chosen);
    let size = dot_size(pen);
    for (n, v) in swept {
        let off = v - chosen[usize::from(n) - 1];
        let (color, x) = (ink(curves::tone(off)), p.x(f64::from(n)));
        if p.holds(v) { pen.dot(color, x, p.y(v), size) } else { p.beyond(pen, color, x, v > high) }
    }
}

/// This piano's curve in the temperament in use, over the same curve in Equal. All of them at once would be a thicket.
pub fn temperaments(pen: &mut Pen, core: &Core) {
    let used = core.curves.curve().temperament;
    let drawn = core.curves.drawn();
    let equal: [f64; KEY_COUNT] = std::array::from_fn(|i| drawn[i] - used.offset(key(i as u8 + 1)));
    choices(pen, &[], (used != Temperament::Equal).then_some(&equal), &drawn);
}

/// Where every pitch raise would aim on this piano, the one in use heavy, over the targets.
pub fn raises(pen: &mut Pen, core: &Core) {
    let used = RaiseRule::from_id(&core.store.aims().raise).unwrap_or_default();
    let target = core.curves.drawn();
    let rules: Vec<RaiseRule> = RaiseRule::ALL.iter().copied().filter(|r| *r != RaiseRule::Off).collect();
    let found = core.curves.raise_by(&core.store, &rules);
    let over = |rule: RaiseRule| -> [f64; KEY_COUNT] {
        match found.iter().find(|p| p.rule == rule) {
            Some(plan) => std::array::from_fn(|i| target[i] + plan.over[i]),
            None => std::array::from_fn(|i| target[i] + example_pull(rule, i as u8 + 1)),
        }
    };
    let others: Vec<_> = rules.iter().filter(|r| **r != used).map(|r| over(*r)).collect();
    if used == RaiseRule::Off { choices(pen, &others, None, &target) } else { choices(pen, &others, Some(&target), &over(used)) }
}

/// Curves to choose from, faint, with the chosen one heavy and, where given, the one it starts from thin.
fn choices(pen: &mut Pen, others: &[[f64; KEY_COUNT]], from: Option<&[f64; KEY_COUNT]>, chosen: &[f64; KEY_COUNT]) {
    let all = others.iter().chain(from).chain([chosen]).flatten();
    let (low, high) = cents_range(all.map(|v| v * 1.05), 10.0, 70.0);
    let p = Plot::over_keys(pen, low, high);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    pen.clip();
    pen.alpha(0.55);
    for curve in others {
        p.curve(pen, Ink::TextMuted, 1.0, 0.0, curve);
    }
    pen.alpha(1.0);
    if let Some(curve) = from {
        p.curve(pen, Ink::TextSecondary, 1.25, 0.0, curve);
    }
    p.curve(pen, Ink::Accent, 2.5, 0.0, chosen);
    pen.unclip();
}

/// The keys as they were found, less the stretch and the level the piano drifted to: what is left is temperament and drift.
pub fn last_tuning(pen: &mut Pen, core: &Core) {
    let l = &core.last;
    let mut far: Vec<f64> = l.dots.iter().map(|d| d.1.abs()).collect();
    far.sort_by(f64::total_cmp);
    let reach = far.get(far.len() * 98 / 100).map_or(10.0, |m| (m * 1.1).clamp(8.0, 40.0));
    let p = Plot::over_keys(pen, -reach, reach);
    p.key_axis(pen);
    p.value_axis(pen, &CENT_STEPS, few_cents);
    p.flat_band(pen);
    if l.dots.is_empty() {
        return p.nothing(pen, say::drawing_last_empty());
    }
    let moved = |n: u8| matches!(&l.found, Some(Ok(f)) if f.moved.iter().any(|m| m.key.number() as u8 == n));
    let size = dot_size(pen);
    for (n, v) in &l.dots {
        let color = ink(if moved(*n) { Tone::Off } else { Tone::Plain });
        let x = p.x(f64::from(*n));
        if p.holds(*v) { pen.dot(color, x, p.y(*v), size) } else { p.beyond(pen, color, x, *v > 0.0) }
    }
}
