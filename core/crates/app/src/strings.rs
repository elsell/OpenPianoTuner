//! Which strings of a key are sounding. A tuner mutes some and opens others in any order, and nobody taps a phone for that:
//! each string is remembered by its pitch, and what a strike lets through says which of them are open.
//!
//! One microphone can't tell the left string from the right one, only one pitch from another. Strings in tune with each other
//! are one pitch, so they count as sounding together. Where a sound could mean two things, the one that fits how pianos are
//! tuned is taken, and the next strike that disagrees puts it right.

use crate::Core;
use crate::store::{Pass, Strike};
use crate::words::{Say, number, say};
use openpianotuner_dsp::{MOST_STRINGS, StrikeReading};

/// Cents a string may read differently from strike to strike.
const SAME: f64 = 1.8;
/// Strings closer than this can be heard as one pitch between them.
const BLENDS: f64 = 2.5;
/// A string this close to its target was finished: a new pitch belongs to another one.
const DONE: f64 = 1.5;
/// The least share of the sound for a pitch to be a string of its own.
const FAINTEST: f64 = 0.05;
/// Seconds a strike has to ring for its strings to count.
const SHORTEST: f64 = 0.5;
/// Keys up to this one have a single string on nearly every piano.
const SINGLE: u8 = 8;
/// Cents a key can drift while its neighbours are tuned.
const DRIFT: f64 = 6.0;
/// A string is forgotten after so many strikes of its key without it, one heard only once sooner. It is met again when it sounds.
const FORGET: u32 = 12;
const FORGET_ONCE: u32 = 8;

/// One string, by the partial it was read on and that partial's frequency, which stay true when the targets move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OneString {
    pub partial: u8,
    pub frequency: f64,
    pub sounding: bool,
    heard: u32,
    missed: u32,
}

/// The strings of one key as far as they have been heard apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyStrings {
    pub list: Vec<OneString>,
}

impl KeyStrings {
    /// Takes in the pitches of a strike. `off` says how many cents a partial is from its target, and `aim` where it should be.
    pub fn hear(&mut self, partial: u8, pitches: &[f64], off: impl Fn(u8, f64) -> f64, aim: f64) {
        if pitches.is_empty() {
            return;
        }
        let heard: Vec<f64> = pitches.iter().map(|f| off(partial, *f)).collect();
        let was: Vec<f64> = self.list.iter().map(|s| off(s.partial, s.frequency)).collect();
        // each string to the pitch it is at, and two strings around a pitch to that pitch
        let mut at: Vec<Option<usize>> = was
            .iter()
            .map(|w| {
                let near = |h: &(usize, &f64)| (h.1 - w).abs();
                heard.iter().enumerate().min_by(|a, b| near(a).total_cmp(&near(b))).filter(|h| near(h) <= SAME).map(|h| h.0)
            })
            .collect();
        for (h, pitch) in heard.iter().enumerate().filter(|(h, _)| !at.contains(&Some(*h))).collect::<Vec<_>>() {
            let free = |i: &usize| at[*i].is_none();
            let below = (0..was.len()).filter(free).find(|i| (0.0..BLENDS).contains(&(pitch - was[*i])));
            let above = (0..was.len()).filter(free).find(|i| (0.0..BLENDS).contains(&(was[*i] - pitch)));
            if let (Some(a), Some(b)) = (below, above)
                && a != b
                && was[b] - was[a] < BLENDS
            {
                (at[a], at[b]) = (Some(h), Some(h));
            }
        }
        let moved = (0..was.len()).any(|i| at[i].is_some() && !self.list[i].sounding);
        // strings that weren't told apart this time read as one pitch somewhere between them
        if let [h] = heard[..]
            && at.iter().all(Option::is_none)
        {
            let sounding: Vec<usize> = (0..was.len()).filter(|i| self.list[*i].sounding).collect();
            if sounding.iter().any(|i| was[*i] < h) && sounding.iter().any(|i| was[*i] > h) {
                sounding.iter().for_each(|i| at[*i] = Some(0));
            }
        }
        // the whole key went flat or sharp with its neighbours
        if let ([w], [h], [None]) = (&was[..], &heard[..], &at[..])
            && (w - h).abs() < DRIFT
            && (w - aim).abs() > DONE
        {
            at[0] = Some(0);
        }
        // a pitch no string was at: one was turned, or another one is open now
        for (h, pitch) in heard.iter().enumerate() {
            if at.contains(&Some(h)) {
                continue;
            }
            let full = self.list.len() == MOST_STRINGS;
            // two strings heard as one until now lie on both sides of where that was
            let blend = |i: usize| heard.iter().any(|h| *h < was[i]) && heard.iter().any(|h| *h > was[i]);
            // a pin takes a string nearer to its target, and past it only while the mutes stay where they are
            let nearer = |i: usize| {
                let (from, to) = (was[i] - aim, pitch - aim);
                from.abs() > DONE && to.abs() < from.abs() + DONE && (from * to >= 0.0 || !moved)
            };
            let turned = (0..was.len())
                .filter(|i| at[*i].is_none())
                .filter(|i| full || (self.list[*i].sounding && blend(*i)) || (self.list[*i].sounding && nearer(*i)))
                .min_by(|a, b| {
                    let far = |i: usize| (!self.list[i].sounding, (was[i] - pitch).abs());
                    far(*a).0.cmp(&far(*b).0).then(far(*a).1.total_cmp(&far(*b).1))
                });
            // with every string placed, one of those thought to be in tune with each other left them
            let left = || (0..was.len()).rfind(|i| full && at.iter().filter(|a| **a == at[*i]).count() > 1);
            match turned.or_else(left) {
                Some(i) => {
                    at[i] = Some(h);
                    self.list[i].frequency = 0.0;
                }
                None if !full => {
                    self.list.push(OneString { partial, frequency: 0.0, sounding: true, heard: 0, missed: 0 });
                    at.push(Some(h));
                }
                None => {}
            }
        }
        // the string that was being tuned to a finished one is gone: it is in tune with it now, not muted
        let gone: Vec<usize> = (0..was.len()).filter(|i| at[*i].is_none() && self.list[*i].sounding).collect();
        if let ([i], [pitch]) = (&gone[..], &heard[..])
            && (pitch - aim).abs() <= BLENDS
            && self.list.iter().enumerate().any(|(j, s)| j != *i && s.sounding && at[j].is_some())
        {
            at[*i] = Some(0);
            self.list[*i].frequency = 0.0;
        }
        for (i, s) in self.list.iter_mut().enumerate() {
            s.sounding = at[i].is_some();
            if let Some(h) = at[i] {
                // strings that share a pitch keep their own, which was read alone
                if s.frequency == 0.0 || at.iter().filter(|a| **a == Some(h)).count() == 1 {
                    (s.partial, s.frequency) = (partial, pitches[h]);
                }
                (s.heard, s.missed) = (s.heard + 1, 0);
            } else {
                s.missed += 1;
            }
        }
        self.list.retain(|s| s.missed < if s.heard > 1 { FORGET } else { FORGET_ONCE });
    }
    /// The string that sounds, where it is one.
    pub fn only(&mut self) -> Option<&mut OneString> {
        let mut sounding = self.list.iter_mut().filter(|s| s.sounding);
        sounding.next().filter(|_| sounding.next().is_none())
    }
    pub fn muted(&self) -> usize {
        self.list.iter().filter(|s| !s.sounding).count()
    }
    /// How many of its strings are sounding, once some aren't.
    pub fn words(&self) -> Option<Say> {
        let muted = self.muted();
        (muted > 0).then(|| say::unison_open(number((self.list.len() - muted) as f64, 0), number(self.list.len() as f64, 0)))
    }
}

/// The frequencies of the strings a strike let through, on the partial it was read on. None from a ring too short to tell.
pub fn heard(r: &StrikeReading) -> Vec<f64> {
    let s = &r.strings;
    if r.unison.seconds < SHORTEST {
        return Vec::new();
    }
    let mut pitches: Vec<f64> = s.pitches[..s.count].iter().filter(|p| p.share >= FAINTEST).map(|p| p.cents).collect();
    if pitches.len() < 2 || r.key.number() as u8 <= SINGLE {
        // one pitch is what was read, which is closer than the search for more
        pitches = vec![0.0];
    }
    pitches.iter().map(|c| r.partial_frequency * (c / 1200.0).exp2()).collect()
}

impl Core {
    /// Cents a partial's frequency is from where it belongs.
    fn string_off(&self, key: u8, partial: u8, frequency: f64) -> f64 {
        self.curves.off(&Strike { key, partial, frequency, ..Strike::default() })
    }
    /// The strings of a key: remembered, or put together from what was saved on this visit.
    pub(crate) fn strings_of(&self, key: u8) -> KeyStrings {
        let visit = &self.store.visit().id;
        if let Some(known) = self.tune.strings.get(&key).filter(|s| s.0 == *visit) {
            return known.1.clone();
        }
        let mut known = KeyStrings::default();
        for s in self.store.in_visit(visit).filter(|s| s.key == key && s.pass == Pass::None) {
            known.hear(s.partial, &s.strings, |p, f| self.string_off(key, p, f), self.curves.aim(key));
        }
        known
    }
    /// Takes in the strings of a strike on top of what was known before it. Gives how far the worst muted string is from its target.
    pub(crate) fn hear_strings(&mut self, key: u8, mut known: KeyStrings, r: &StrikeReading) -> f64 {
        let aim = self.curves.aim(key);
        known.hear(r.partial as u8, &heard(r), |p, f| self.string_off(key, p, f), aim);
        let waiting = known.list.iter().filter(|s| !s.sounding && s.heard > 1).map(|s| (self.string_off(key, s.partial, s.frequency) - aim).abs()).fold(0.0, f64::max);
        self.tune.strings.insert(key, (self.store.visit().id.clone(), known));
        if waiting > BLENDS { waiting } else { 0.0 }
    }
    /// The pin is being turned: the string that sounds is at this many cents now.
    pub(crate) fn string_turned(&mut self, key: u8, cents: f64) {
        let mut known = self.strings_of(key);
        if let Some(s) = known.only() {
            s.frequency *= ((cents - self.string_off(key, s.partial, s.frequency)) / 1200.0).exp2();
            self.tune.strings.insert(key, (self.store.visit().id.clone(), known));
        }
    }
    /// The strings of the key on the screen, once more than one is known: cents from where they should be, and whether they sound.
    pub(crate) fn strings_shown(&self) -> Vec<(f64, bool)> {
        let Some(key) = self.tune.shown.key else { return Vec::new() };
        let known = self.strings_of(key).list;
        if known.len() < 2 {
            return Vec::new();
        }
        let aim = self.aim(key);
        let mut all: Vec<(f64, bool)> = known.iter().map(|s| (self.string_off(key, s.partial, s.frequency) - aim, s.sounding)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strikes one after another, in cents from the target; what is known then, in the order the strings were met.
    fn after(strikes: &[&[f64]]) -> Vec<(f64, bool)> {
        let hertz = |c: &f64| 440.0 * (c / 1200.0).exp2();
        let off = |_, f: f64| 1200.0 * (f / 440.0).log2();
        let mut known = KeyStrings::default();
        for s in strikes {
            known.hear(1, &s.iter().map(hertz).collect::<Vec<_>>(), off, 0.0);
        }
        known.list.iter().map(|s| ((off(1, s.frequency) * 10.0).round() / 10.0, s.sounding)).collect()
    }

    #[test]
    fn mutes_go_in_and_out() {
        // all open, then one at a time in any order
        assert_eq!(after(&[&[-12.0, -3.0, 5.0], &[-3.1]]), [(-12.0, false), (-3.1, true), (5.0, false)]);
        assert_eq!(after(&[&[-12.0, -3.0, 5.0], &[5.2], &[-12.3, -3.0]]), [(-12.3, true), (-3.0, true), (5.2, false)]);
        // never open all at once: the first is tuned, then the others show up
        assert_eq!(after(&[&[-12.0], &[-5.0], &[0.3], &[0.2, -8.0]]), [(0.2, true), (-8.0, true)]);
        assert_eq!(after(&[&[0.0], &[-8.0], &[0.1, 6.0]]), [(0.1, true), (-8.0, false), (6.0, true)]);
    }

    #[test]
    fn a_string_tuned_to_a_finished_one_is_in_tune_and_not_muted() {
        let known = after(&[&[0.0, -8.0], &[0.0, -3.0], &[0.1]]);
        assert_eq!(known, [(0.0, true), (0.1, true)]);
        // a third one then, by itself and with the others
        let known = after(&[&[0.0, -8.0], &[0.0, -3.0], &[0.1], &[7.0], &[0.0, 4.0], &[0.0]]);
        assert_eq!(known.len(), 3);
        assert!(known.iter().all(|s| s.1 && s.0.abs() < 0.2), "{known:?}");
    }

    #[test]
    fn a_pin_that_slips_leaves_the_others() {
        assert_eq!(after(&[&[0.0, -8.0, 6.0], &[0.0, 6.0], &[0.0], &[0.0, 0.1, -4.0]]).iter().filter(|s| s.0 == -4.0).count(), 1);
    }

    #[test]
    fn a_strike_that_blurs_them_changes_nothing() {
        assert_eq!(after(&[&[0.0, 8.0], &[3.0], &[0.0, 5.0]]), [(0.0, true), (5.0, true)]);
    }

    #[test]
    fn strings_heard_as_one_come_apart() {
        assert_eq!(after(&[&[-1.4], &[0.0, -4.0]]), [(0.0, true), (-4.0, true)]);
    }

    #[test]
    fn a_pitch_heard_only_once_is_forgotten() {
        assert_eq!(after(&[&[5.0, 14.0], &[5.0], &[5.0], &[5.0], &[5.0], &[5.0], &[5.0], &[5.0], &[5.0], &[5.0]]).len(), 1);
    }
}
