//! One pitch from all the partials of a string together.
//!
//! The strings of a unison are never quite alike, so every partial's frequency swings while they beat, by as many cents as
//! the strings differ and more. Read alone, a partial can't be told from a pin being turned. But each partial beats at its
//! own rate and moment, while a pin moves them all at once by the same number of cents. So the pitch here is what the
//! partials have in common, tracked by a Kalman filter that also learns how stiff the string is and how far each partial
//! stands from where the stiffness puts it. It is slow to move while the partials disagree, and quick when they agree.

use std::collections::VecDeque;
use std::f64::consts::{LN_2, PI};

use crate::detector::BLOCK;
use crate::math::{cents, db, ratio, round};
use crate::others::Watch;
use crate::spectrum::hann;
use crate::strings::{Strings, listen};
use crate::tone::{Peak, frame_seconds, phasors_at, powers_at, strongest_on_grid};

/// Most partials read, the highest frequency for all but the first two, and the highest for those (share of the sample rate).
const MOST: usize = 14;
const HIGHEST: f64 = 6000.0;
const HIGHEST_SHARE: f64 = 0.42;
/// How well the stiffness is known beforehand (relative), how far partials stand from it (cents), and how much of that
/// may have changed by the next strike.
const STIFFNESS_SPREAD: f64 = 0.35;
const PARTIAL_SPREAD: f64 = 0.7;
const PARTIAL_DRIFT: f64 = 0.15;
/// Swing of one partial by beating (cents), and how long a swing lasts at 440 Hz (seconds); higher partials swing faster.
const SWING: f64 = 0.6;
const SWING_LASTS: f64 = 0.2;
/// How fast the pitch wanders by itself, and while it is being moved (cents^2/s).
const CALM: f64 = 0.15;
const MOVING: f64 = 60.0;
/// The pitch is being moved when the partials together are this many deviations, and cents, off over one of these spans.
const MOVED: f64 = 2.5;
const MOVED_LEAST: f64 = 0.5;
/// Partials that disagree by more than this (cents) in one look say less the more they do.
pub(crate) const AT_ODDS: f64 = 1.5;
/// How close to their common move (cents) most of the partials have to be, and how many that is.
const ALONG: f64 = 1.0;
const MOST_OF: f64 = 0.6;
const SPANS: [f64; 2] = [0.15, 0.4];
/// Cents that a single partial may be off for no reason; with more of them it counts for less.
const ALONE: f64 = 1.5;
/// Seconds the pitch stays free to move after that.
const MOVING_FOR: f64 = 0.25;
/// How well a peak in the spectrum tells the pitch, in cents: it may be one string of a wide unison.
const SEEN: f64 = 5.0;
/// A partial this far (dB) above the sound between the partials is read.
const CLEAR: f64 = 12.0;

/// New sound came in when partials holding this share of the power are this much louder (dB) than they were at any time from
/// this long ago until lately (seconds). A string only fades, and where its strings beat, each partial comes back by itself.
const LOUDER: f64 = 3.0;
const LOUDER_SHARE: f64 = 0.6;
const LONG_AGO: f64 = 0.7;
const LATELY: f64 = 0.12;
/// Seconds the pitch goes back when another sound is heard.
const GOES_BACK: f64 = 0.2;
/// Seconds of sound looked at together for another sound: long enough to tell it from a partial close by.
const WATCHED: f64 = 0.12;
/// Seconds of a strike gone through beforehand.
const FIRST_TIME: f64 = 0.6;

const TO_CENTS: f64 = 1200.0 / LN_2;

#[derive(Clone, Copy, Debug)]
struct Partial {
    k: usize,
    /// Cents above the nominal fundamental at the assumed stiffness, and what doubling e-fold the stiffness adds.
    above: f64,
    stiffer: f64,
    /// Power of the sound between the partials.
    floor: f64,
    /// Loudest lately: falling slowly, and falling as fast as such a string does.
    loudest: f64,
    lately: f64,
}

/// Where one frame puts one partial: cents of the fundamental it speaks for, and how much it counts.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    cents: f64,
    counts: f64,
    power: f64,
}

/// The pitch now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Common {
    /// Frequency of the partial asked for, as all of them together place it.
    pub frequency: f64,
    /// Standard deviation in cents.
    pub sigma: f64,
    /// How far the partials disagree now, in cents.
    pub apart: f64,
    /// Power of the partials together.
    pub power: f64,
    /// The clearest one against the sound between them, in dB.
    pub snr: f64,
}

/// Reads one string's partials together, frame by frame.
#[derive(Clone, Debug)]
pub(crate) struct Together {
    sample_rate: f64,
    /// Cents are counted from this nominal fundamental, in Hz.
    base: f64,
    fundamental: f64,
    /// The partial the result is given for.
    reported: usize,
    partials: Vec<Partial>,
    /// Pitch, log stiffness against the assumed one, and each partial's own offset; and their covariance.
    state: Vec<f64>,
    spread: Vec<Vec<f64>>,
    looks: VecDeque<Vec<Look>>,
    /// Power of each partial, step by step.
    powers: VecDeque<[f64; MOST]>,
    moving: f64,
    /// Listens for other sounds. While there is one, the pitch stands.
    watch: Watch,
    /// Whether it does so yet; seconds heard since the strike; samples since it last looked.
    watching: bool,
    age: f64,
    unwatched: usize,
    recent: Vec<f32>,
    /// Seconds heard before another sound came in.
    undisturbed: Option<f64>,
    /// Loudest the partials were together, in dB.
    top: f64,
    /// The state of the last moments.
    kept: VecDeque<(f64, Vec<f64>, Vec<Vec<f64>>)>,
    window: Vec<f64>,
    before: Vec<f64>,
    now: Vec<f64>,
}

fn stretch(k: f64, b: f64) -> f64 {
    k * (1.0 + b * k * k).sqrt()
}

impl Together {
    /// Finds the partials in `sound` (some tenths of a second of one ringing string), from the frequency of one of them and
    /// a guess of the inharmonicity.
    pub fn find(
        sound: &[f32],
        sample_rate: f64,
        partial: usize,
        frequency: f64,
        inharmonicity: f64,
    ) -> Together {
        let b = inharmonicity.max(1e-6);
        let base = frequency / stretch(partial as f64, b);
        let mut t = Together {
            sample_rate,
            base,
            fundamental: base,
            reported: partial,
            partials: Vec::new(),
            state: vec![0.0, 0.0],
            spread: vec![vec![900.0, 0.0], vec![0.0, STIFFNESS_SPREAD.powi(2)]],
            looks: VecDeque::new(),
            powers: VecDeque::new(),
            moving: 0.0,
            watch: Watch::new(),
            watching: false,
            age: 0.0,
            unwatched: 0,
            recent: Vec::new(),
            undisturbed: None,
            top: f64::NEG_INFINITY,
            kept: VecDeque::new(),
            window: Vec::new(),
            before: Vec::new(),
            now: Vec::new(),
        };
        let window = hann(sound.len());
        let segment: Vec<f64> = sound.iter().zip(&window).map(|(&v, w)| f64::from(v) * w).collect();
        t.add(&segment, partial, b, 25.0);
        let highest = HIGHEST_SHARE * sample_rate;
        for step in 1..=MOST * 2 {
            for k in [partial.checked_sub(step), Some(partial + step)].into_iter().flatten() {
                let f = base * stretch(k as f64, b);
                if k == 0 || t.partials.len() >= MOST || f > highest || (k > 2 && f > HIGHEST) || f < 25.0 {
                    continue;
                }
                t.add(&segment, k, b, 12.0);
            }
        }
        t.state[0] = 0.0;
        t.free_pitch(0.0);
        t
    }

    pub fn is_empty(&self) -> bool {
        self.partials.is_empty()
    }
    /// Whether it reads as many partials as it can.
    pub fn is_full(&self) -> bool {
        self.partials.len() == MOST
    }
    pub fn count(&self) -> usize {
        self.partials.len()
    }

    /// Looks for one more partial near where those found so far put it.
    fn add(&mut self, segment: &[f64], k: usize, b: f64, reach: f64) {
        let kk = k as f64;
        let p = Partial {
            k,
            above: TO_CENTS * stretch(kk, b).ln(),
            stiffer: TO_CENTS * 0.5 * b * kk * kk / (1.0 + b * kk * kk),
            floor: 0.0,
            loudest: 0.0,
            lately: 0.0,
        };
        let place = self.state[0] + p.stiffer * self.state[1];
        let doubt = self.spread[0][0]
            + p.stiffer * (2.0 * self.spread[0][1] + p.stiffer * self.spread[1][1])
            + PARTIAL_SPREAD.powi(2);
        let guess = self.base * ratio(p.above + place);
        let peak = rough_peak(segment, self.sample_rate, guess, (reach + 2.0 * doubt.sqrt()).min(60.0));
        let around = [-0.6, -0.4, 0.4, 0.6].map(|d| peak.frequency + d * self.fundamental);
        let mut between = powers_at(segment, self.sample_rate, around);
        for (power, _) in between.iter_mut().zip(around).filter(|(_, f)| *f <= 20.0) {
            *power = f64::INFINITY;
        }
        between.sort_by(f64::total_cmp);
        let floor = if between[1].is_finite() { 0.5 * (between[0] + between[1]) } else { between[0] };
        if !(peak.power > floor * 10f64.powf(CLEAR / 10.0)) {
            return;
        }
        let found = TO_CENTS * (peak.frequency / self.base).ln() - p.above;
        if (found - place).powi(2) > 9.0 * (doubt + 4.0) {
            return;
        }
        let i = self.state.len();
        self.partials.push(p);
        self.state.push(0.0);
        for row in &mut self.spread {
            row.push(0.0);
        }
        self.spread.push(vec![0.0; i + 1]);
        self.spread[i][i] = PARTIAL_SPREAD.powi(2);
        // a peak says where the partial is to about a cent, less of it the more it beats
        self.learn(self.partials.len() - 1, found, 1.0);
    }

    /// Takes one partial's word (cents, variance) into the state.
    fn learn(&mut self, i: usize, cents: f64, variance: f64) {
        let (g, e) = (self.partials[i].stiffer, i + 2);
        let n = self.state.len();
        let c: Vec<f64> = (0..n).map(|r| self.spread[r][0] + g * self.spread[r][1] + self.spread[r][e]).collect();
        let expected = c[0] + g * c[1] + c[e];
        let off = cents - self.place(i);
        // one that is far off the others counts for less
        let wild = (off.abs() / (2.5 * (expected + variance).sqrt())).max(1.0).powi(2);
        let total = expected + variance * wild;
        for r in 0..n {
            let gain = c[r] / total;
            self.state[r] += gain * off;
            for (cell, other) in self.spread[r].iter_mut().zip(&c) {
                *cell -= gain * other;
            }
        }
    }

    /// Cents of the fundamental that partial `i` should speak for now.
    fn place(&self, i: usize) -> f64 {
        self.state[0] + self.partials[i].stiffer * self.state[1] + self.state[i + 2]
    }

    /// Forgets the pitch but not the string.
    fn free_pitch(&mut self, cents: f64) {
        self.state[0] = cents;
        for i in 0..self.state.len() {
            (self.spread[0][i], self.spread[i][0]) = (0.0, 0.0);
        }
        self.spread[0][0] = SEEN.powi(2);
    }

    /// A new strike of the same string, whose reported partial was just seen near `frequency`.
    pub fn strike(&mut self, frequency: f64) {
        let own = self.partials.iter().position(|p| p.k == self.reported);
        let now = own.map_or(self.state[0], |i| self.place(i));
        let above = own.map_or(0.0, |i| self.partials[i].above);
        let cents = if own.is_some() { TO_CENTS * (frequency / self.base).ln() - above } else { now };
        self.free_pitch(self.state[0] + cents - now);
        for i in 0..self.partials.len() {
            let v = &mut self.spread[i + 2][i + 2];
            *v = (*v + PARTIAL_DRIFT.powi(2)).min(PARTIAL_SPREAD.powi(2));
            (self.partials[i].loudest, self.partials[i].lately) = (0.0, 0.0);
        }
        self.looks.clear();
        self.powers.clear();
        self.moving = 0.0;
    }

    /// Every partial read: its number, its frequency now, and the power of the sound between the partials there.
    fn found(&self) -> Vec<(usize, f64, f64)> {
        let at = |i: usize| self.base * ratio(self.partials[i].above + self.place(i));
        self.partials.iter().enumerate().map(|(i, p)| (p.k, at(i), p.floor)).collect()
    }

    /// Power of all the partials in a windowed stretch of sound.
    pub fn power_in(&self, segment: &[f64]) -> f64 {
        let mut at = [0.0; MOST];
        let mut z = [(0.0, 0.0); MOST];
        let count = self.partials.len();
        for (i, p) in self.partials.iter().enumerate() {
            at[i] = self.base * ratio(p.above + self.place(i));
        }
        phasors_at(segment, self.sample_rate, &at[..count], &mut z);
        z[..count].iter().map(|z| z.0 * z.0 + z.1 * z.1).sum()
    }

    /// Samples of one frame.
    pub fn frame(&self) -> usize {
        frame_len(self.sample_rate, self.fundamental)
    }

    /// Samples from one frame to the next, a whole part of a block. High partials turn fast: a long step could mistake a
    /// turn for one the other way.
    pub fn hop(&self) -> usize {
        match self.fundamental {
            f if f < 700.0 => BLOCK,
            f if f < 1500.0 => BLOCK / 2,
            _ => BLOCK / 4,
        }
    }

    /// Takes in the start of a strike, after [`Together::find`] or [`Together::strike`].
    ///
    /// It goes through the sound twice. The first moments of a wide unison can read tens of cents off, and nothing yet says
    /// that they are its quiet ones; the second time it is known how loud the partials get and about where they are.
    /// `before` is what was heard just before the strike.
    pub fn begin(&mut self, before: &[f32], sound: &[f32]) {
        self.watching = false;
        let (state, spread) = (self.state.clone(), self.spread.clone());
        self.go_through(&sound[..sound.len().min((FIRST_TIME * self.sample_rate) as usize)]);
        let around: Vec<(f64, f64)> = (0..self.partials.len())
            .filter_map(|i| {
                let (w, s) = self.looks.iter().map(|l| l[i]).fold((0.0, 0.0), |(w, s), l| (w + l.power, s + l.power * l.cents));
                let p = &self.partials[i];
                (w > 0.0).then(|| (s / w - p.stiffer * state[1] - state[i + 2], if p.k == self.reported { 2.0 } else { 1.0 }))
            })
            .collect();
        if around.is_empty() {
            return;
        }
        (self.state, self.spread) = (state, spread);
        self.free_pitch(robust_mean(&around).0);
        self.looks.clear();
        self.powers.clear();
        self.moving = 0.0;
        self.watch.strike(before, self.sample_rate, &self.places());
        self.watching = true;
        (self.age, self.unwatched, self.undisturbed, self.top) = (0.0, 0, None, f64::NEG_INFINITY);
        self.kept.clear();
        self.recent.clear();
        self.go_through(sound);
    }
    fn go_through(&mut self, sound: &[f32]) {
        let hop = self.hop();
        let need = self.frame() + hop;
        let Some(spare) = sound.len().checked_sub(need) else { return };
        for at in (need + spare % hop..=sound.len()).step_by(hop) {
            self.step(&sound[at - need..at]);
        }
    }

    /// Takes in one step: `sound` is one frame and the [`Together::hop`] samples before it.
    pub fn step(&mut self, sound: &[f32]) {
        let hop = self.hop();
        let frame = sound.len() - hop;
        let seconds = hop as f64 / self.sample_rate;
        if self.window.len() != frame {
            self.window = hann(frame);
        }
        for (part, out) in [(&sound[..frame], &mut self.before), (&sound[hop..], &mut self.now)] {
            out.clear();
            out.extend(part.iter().zip(&self.window).map(|(&v, w)| f64::from(v) * w));
        }
        let count = self.partials.len();
        let mut at = [0.0; MOST];
        let mut between = [0.0; MOST];
        for (i, p) in self.partials.iter().enumerate() {
            at[i] = self.base * ratio(p.above + self.place(i));
            between[i] = at[i] + 0.5 * self.fundamental;
        }
        let (mut a, mut z, mut quiet) = ([(0.0, 0.0); MOST], [(0.0, 0.0); MOST], [(0.0, 0.0); MOST]);
        phasors_at(&self.before, self.sample_rate, &at[..count], &mut a);
        phasors_at(&self.now, self.sample_rate, &at[..count], &mut z);
        phasors_at(&self.now, self.sample_rate, &between[..count], &mut quiet);

        let mut looks = vec![Look::default(); count];
        let mut noise = [f64::INFINITY; MOST];
        for i in 0..count {
            let p = &mut self.partials[i];
            let ((r0, i0), (r1, i1)) = (a[i], z[i]);
            let (re, im) = (r1 * r0 + i1 * i0, i1 * r0 - r1 * i0);
            let turn = im.atan2(re) - 2.0 * PI * at[i] * seconds;
            let turn = turn - 2.0 * PI * round(turn / (2.0 * PI));
            let power = re.hypot(im);
            let hush = quiet[i].0.powi(2) + quiet[i].1.powi(2);
            p.floor = if p.floor > 0.0 { p.floor + (hush - p.floor) * (seconds / 0.2).min(1.0) } else { hush };
            let height = (at[i] / 440.0).max(1.0);
            p.loudest = power.max(p.loudest * 10f64.powf(-2.0 * seconds));
            p.lately = power.max(p.lately * 10f64.powf(-2.0 * height.powf(0.7) * seconds));
            let clear = ((power / (p.floor + 1e-30) - 8.0) / 40.0).clamp(0.0, 1.0);
            // near a beat's null the frequency means nothing
            let share = |top: f64| (power / (0.25 * top + 1e-30)).min(1.0) * clear;
            let lasts = (SWING_LASTS * 440.0 / at[i]).clamp(0.02, 3.0);
            let once = SWING.powi(2) * (2.0 * lasts / seconds).max(1.0);
            let cents = TO_CENTS * ((at[i] + turn / (2.0 * PI * seconds)) / self.base).ln() - p.above;
            looks[i] = Look { cents, counts: share(p.lately) / (SWING.powi(2) * 2.0 * lasts) * seconds, power };
            noise[i] = once / share(p.loudest).max(1e-9);
        }
        let mut powers = [0.0; MOST];
        for (power, look) in powers.iter_mut().zip(&looks) {
            *power = look.power;
        }
        self.powers.push_back(powers);
        while self.powers.len() as f64 * seconds > LONG_AGO {
            self.powers.pop_front();
        }
        self.looks.push_back(looks);
        while self.looks.len() as f64 * seconds > SPANS[1] + seconds {
            self.looks.pop_front();
        }
        if self.watching {
            self.look_out(&sound[frame..]);
            if self.watch.there().is_some() {
                return;
            }
        }
        if self.spread[0][0] < 10.0 && self.has_moved(seconds) {
            self.moving = MOVING_FOR;
        }
        self.spread[0][0] += seconds * if self.moving > 0.0 { MOVING } else { CALM };
        self.moving -= seconds;
        // a knock or a break in the sound throws the partials about: such a moment says little
        let louder = (self.apart() / AT_ODDS).max(1.0).powi(2);
        for i in 0..count {
            if noise[i] < 1e6 {
                let cents = self.looks.back().expect("just pushed")[i].cents;
                self.learn(i, cents, noise[i] * louder);
            }
        }
    }

    /// Listens for another sound, once a block, with the sound that is new since the last step. When one is heard, the pitch
    /// goes back to what it was before that.
    fn look_out(&mut self, new: &[f32]) {
        let long = self.watched_len();
        self.recent.extend_from_slice(new);
        if self.recent.len() > 2 * long {
            self.recent.drain(..self.recent.len() - long);
        }
        self.unwatched += self.hop();
        if self.unwatched < BLOCK {
            return;
        }
        let seconds = self.unwatched as f64 / self.sample_rate;
        self.unwatched = 0;
        self.age += seconds;
        let Some((signs, power)) = self.signs() else { return };
        self.top = self.top.max(power);
        let was = self.watch.there().is_some();
        let latest = &self.recent[self.recent.len().saturating_sub(long)..];
        let now = self.watch.look(latest, self.sample_rate, &self.places());
        self.watch.step(signs, now, self.age, self.top - power, seconds);
        match (was, self.watch.there().is_some()) {
            (false, true) => {
                self.undisturbed.get_or_insert(self.age - GOES_BACK);
                let from = self.age - GOES_BACK;
                if let Some(i) = self.kept.iter().rposition(|k| k.0 <= from).or((!self.kept.is_empty()).then_some(0)) {
                    let (_, state, spread) = self.kept.swap_remove_back(i).expect("just found");
                    (self.state, self.spread) = (state, spread);
                }
                self.kept.clear();
                self.moving = 0.0;
            }
            // what was heard meanwhile says nothing about the string
            (true, false) => drop(self.looks.drain(..self.looks.len() - 1)),
            (true, true) => {}
            (false, false) => {
                self.kept.push_back((self.age, self.state.clone(), self.spread.clone()));
                while self.kept.front().is_some_and(|k| k.0 < self.age - 1.5 * GOES_BACK) {
                    self.kept.pop_front();
                }
            }
        }
    }

    /// Samples that the watch looks at together.
    pub fn watched_len(&self) -> usize {
        self.frame().max((WATCHED * self.sample_rate) as usize)
    }

    /// Seconds that another sound has been there, if it is.
    pub fn disturbed_for(&self) -> Option<f64> {
        self.watch.there()
    }

    /// What the partials show of another sound ([`crate::others`]), and their power together in dB. Nothing in the first moments.
    fn signs(&self) -> Option<([f64; 10], f64)> {
        let seconds = self.hop() as f64 / self.sample_rate;
        let count = self.partials.len();
        let lately = (LATELY / seconds) as usize;
        let earlier = self.powers.len().checked_sub(lately).filter(|n| *n >= 2)?;
        let now: Vec<f64> = (0..count).map(|i| self.powers.iter().rev().take(2).map(|p| p[i]).sum::<f64>() / 2.0).collect();
        let was: Vec<f64> = (0..count).map(|i| self.powers.iter().take(earlier).map(|p| p[i]).fold(0.0, f64::max)).collect();
        let (power, floor) = (db(now.iter().sum()), db(self.partials.iter().map(|p| p.floor).sum()));
        let mut rises: Vec<f64> = (0..count)
            .filter(|i| now[*i] > 8.0 * self.partials[*i].floor)
            .map(|i| (db(now[i]) - db(was[i])).clamp(-30.0, 30.0))
            .collect();
        rises.sort_by(f64::total_cmp);
        let rise = if rises.is_empty() { 0.0 } else { rises[(rises.len() - 1) / 2] };

        // where each partial was lately against where it should be, and whether that goes with the string's stretch, as it
        // does when a voice, whose partials are whole multiples, sounds in its place
        let some = (0.15 / seconds) as usize + 1;
        let off: Vec<(f64, f64)> = (0..count)
            .map(|i| {
                let (w, s) = self.looks.iter().rev().take(some).map(|l| l[i]).fold((0.0, 0.0), |(w, s), l| (w + l.counts, s + l.counts * l.cents));
                if w > 0.0 { (s / w - self.place(i), w) } else { (0.0, 0.0) }
            })
            .collect();
        let heard: Vec<(f64, f64)> = off.iter().copied().filter(|o| o.1 > 0.0).collect();
        let (moved, apart) = if heard.is_empty() { (0.0, 0.0) } else { robust_mean(&heard) };
        let stretched: Vec<f64> = self.partials.iter().map(|p| p.above - TO_CENTS * (p.k as f64).ln()).collect();
        let weight = off.iter().map(|o| o.1.sqrt()).sum::<f64>() + 1e-9;
        let mean = |of: &dyn Fn(usize) -> f64| (0..count).map(|i| off[i].1.sqrt() * of(i)).sum::<f64>() / weight;
        let (middle, level) = (mean(&|i| stretched[i]), mean(&|i| off[i].0));
        let with = mean(&|i| (stretched[i] - middle) * (off[i].0 - level));
        let reach = mean(&|i| (stretched[i] - middle).powi(2));

        // how the pitch they have in common wanders from look to look
        let common: Vec<f64> = self
            .looks
            .iter()
            .map(|look| {
                let v: Vec<(f64, f64)> = look.iter().enumerate().filter(|(_, l)| l.counts > 0.0).map(|(i, l)| (l.cents - self.place(i), l.counts)).collect();
                if v.is_empty() { 0.0 } else { robust_mean(&v).0 }
            })
            .collect();
        let n = common.len().max(1) as f64;
        let jumps = common.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / n.max(2.0);
        let about = common.iter().sum::<f64>() / n;
        let wanders = (common.iter().map(|c| (c - about).powi(2)).sum::<f64>() / n).sqrt();
        let signs = [
            (power - db(was.iter().sum())).clamp(-30.0, 30.0),
            rise,
            rises.len() as f64,
            (power - floor).clamp(-20.0, 60.0),
            moved.abs().min(50.0),
            apart.sqrt().min(50.0),
            (with / (reach + 1.0)).clamp(-3.0, 3.0),
            reach.sqrt().min(100.0),
            jumps.min(50.0),
            wanders.min(50.0),
        ];
        Some((signs, power))
    }

    /// Frequency of every partial now.
    fn places(&self) -> Vec<f64> {
        (0..self.partials.len()).map(|i| self.base * ratio(self.partials[i].above + self.place(i))).collect()
    }

    /// The string was struck anew: how loud it was says nothing any more.
    pub fn forget_loudness(&mut self) {
        self.powers.clear();
    }

    /// Whether another sound came in over the ringing string: louder at most of the partials at once, as no string gets.
    pub fn is_fed(&self) -> bool {
        let lately = (LATELY * self.sample_rate / self.hop() as f64) as usize;
        let Some(before) = self.powers.len().checked_sub(lately + 1).filter(|n| *n >= lately) else { return false };
        let now = self.powers.back().expect("just counted");
        let louder = 10f64.powf(LOUDER / 10.0);
        let (mut new, mut all) = (0.0, 0.0);
        for (i, p) in self.partials.iter().enumerate() {
            let was = self.powers.iter().take(before).map(|l| l[i]).fold(0.0, f64::max);
            all += now[i];
            if now[i] > louder * was && now[i] > 8.0 * p.floor {
                new += now[i];
            }
        }
        new > LOUDER_SHARE * all
    }

    /// Whether the partials moved together over the last moments.
    fn has_moved(&self, seconds: f64) -> bool {
        SPANS.iter().any(|span| {
            let n = ((span / seconds) as usize).max(1);
            if self.looks.len() < n {
                return false;
            }
            let off: Vec<(f64, f64)> = (0..self.partials.len())
                .filter_map(|i| {
                    let (w, sum) = self.looks.iter().rev().take(n).map(|l| l[i]).fold((0.0, 0.0), |(w, s), l| (w + l.counts, s + l.counts * l.cents));
                    (w > 0.0).then(|| (sum / w - self.place(i), w))
                })
                .collect();
            let weight: f64 = off.iter().map(|o| o.1).sum();
            if !(weight > 0.0) {
                return false;
            }
            let (mean, own) = robust_mean(&off);
            let many = weight.powi(2) / off.iter().map(|o| o.1 * o.1).sum::<f64>();
            let doubt = (1.0 / weight + own / (many - 1.0).max(0.5) + (ALONE / many).powi(2)).sqrt();
            // a pin takes nearly all of them along; a break in the sound throws each somewhere else
            let along = |v: f64| (v - mean).abs() < ALONG.max(0.35 * mean.abs());
            let together: f64 = off.iter().filter(|o| along(o.0)).map(|o| o.1).sum();
            mean.abs() > MOVED * doubt && mean.abs() > MOVED_LEAST && together > MOST_OF * weight
        })
    }

    /// How far the partials disagree at the last look, in cents; 0 with fewer than three of them.
    fn apart(&self) -> f64 {
        let Some(last) = self.looks.back() else { return 0.0 };
        let off: Vec<(f64, f64)> = last.iter().enumerate().filter(|(_, l)| l.counts > 0.0).map(|(i, l)| (l.cents - self.place(i), l.counts)).collect();
        if off.len() > 2 { robust_mean(&off).1.sqrt() } else { 0.0 }
    }

    /// The pitch as it stands.
    pub fn read(&self) -> Option<Common> {
        self.looks.back()?;
        let own = self.partials.iter().position(|p| p.k == self.reported)?;
        let (g, e) = (self.partials[own].stiffer, own + 2);
        let c = |r: usize| self.spread[r][0] + g * self.spread[r][1] + self.spread[r][e];
        let power: f64 = self.partials.iter().map(|p| p.lately).sum();
        let clearest = self.partials.iter().map(|p| p.lately / (p.floor + 1e-30)).fold(0.0, f64::max);
        Some(Common {
            frequency: self.base * ratio(self.partials[own].above + self.place(own)),
            sigma: (c(0) + g * c(1) + c(e)).max(0.0).sqrt(),
            apart: self.apart(),
            power,
            snr: 10.0 * (clearest + 1e-30).log10(),
        })
    }
}

/// The strongest peak within `reach` cents of `guess`, to a small part of a cent: a parabola through three points of a fine
/// grid.
fn rough_peak(segment: &[f64], sample_rate: f64, guess: f64, reach: f64) -> Peak {
    let step = sample_rate / segment.len() as f64 / 4.0;
    let top = strongest_on_grid(segment, sample_rate, guess * ratio(-reach), guess * ratio(reach), step).map_or(guess, |b| b.0);
    let [left, middle, right] = powers_at(segment, sample_rate, [top - step, top, top + step]).map(|p| (p + 1e-30).ln());
    let bend = left - 2.0 * middle + right;
    let off = if bend < 0.0 { (0.5 * (left - right) / bend).clamp(-1.0, 1.0) } else { 0.0 };
    Peak { frequency: top + off * step, power: (middle - 0.25 * (left - right) * off).exp() }
}

/// Seconds of sound the partials of a string are looked for in.
pub(crate) const FIND_IN: f64 = 0.35;

/// Reads a stretch of one ringing string whole.
///
/// `before` is what was heard just before the strike. Where another sound came in, only what was heard until then counts.
pub(crate) fn read_sound(
    before: &[f32],
    sound: &[f32],
    sample_rate: f64,
    partial: usize,
    frequency: f64,
    inharmonicity: f64,
) -> Option<(Common, Strings)> {
    let start = sound.len().min((FIND_IN * sample_rate) as usize);
    let mut together = Together::find(&sound[..start], sample_rate, partial, frequency, inharmonicity);
    if together.is_empty() {
        return None;
    }
    let last = &before[before.len().saturating_sub(together.watched_len())..];
    together.begin(last, sound);
    let partials = together.found();
    let undisturbed = together.undisturbed.filter(|s| *s > FIND_IN).map_or(sound.len(), |s| (s * sample_rate) as usize);
    let read = together.read()?;
    let mut strings = listen(&sound[..undisturbed.min(sound.len())], sample_rate, together.frame(), &partials, partial);
    if let Some(own) = partials.iter().find(|p| p.0 == partial) {
        strings.from(cents(own.1, read.frequency));
    }
    Some((read, strings))
}

/// Weighted mean of `(value, weight)` that a few wild ones can't pull away, and the variance around it.
fn robust_mean(values: &[(f64, f64)]) -> (f64, f64) {
    let mean_by = |weight: &dyn Fn(f64, f64) -> f64, of: &dyn Fn(f64) -> f64| {
        let (w, s) = values.iter().fold((0.0, 0.0), |(w, s), &(v, c)| {
            let k = weight(v, c);
            (w + k, s + k * of(v))
        });
        s / w
    };
    let mut mean = mean_by(&|_, c| c, &|v| v);
    for _ in 0..3 {
        let m = mean;
        mean = mean_by(&|v, c| c / ((v - m).abs() / 1.5).max(1.0), &|v| v);
    }
    (mean, mean_by(&|v, c| c / ((v - mean).abs() / 1.5).max(1.0), &|v| (v - mean).powi(2)))
}

/// Samples of one frame for a string of this fundamental.
fn frame_len(sample_rate: f64, fundamental: f64) -> usize {
    (round(frame_seconds(fundamental) * sample_rate) as usize).max(256)
}
