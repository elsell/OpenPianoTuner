//! Measures how much a sound behaves like a hammer striking one particular key.

use super::salience::{KeyScore, Ranking, Slot};
use super::spectra::{Reach, SHORT, Spectra};
use super::{Evidence, Reason};
use crate::key::{Key, typical_inharmonicity};
use crate::math::{cents, db, samples};
use crate::onset::SegmentInfo;
use crate::spectrum::Workspace;
use crate::tone::power_at;
use crate::trees::FEATURE_COUNT;

/// Measurements that do not depend on which other keys were judged; the rest compare the candidates.
const OWN_FEATURES: usize = 33;

// The rules a strike had to pass before the learned check; still reported for the debug view.
const MIN_SALIENCE: f64 = 0.56;
const MIN_RISE: f64 = 8.4;
const MIN_EARLY: usize = 2;
const MIN_LATE: usize = 1;
/// dB above the noise floor for a partial to count as present.
const PRESENT_SNR: f64 = 11.2;
const MAX_DRIFT: f64 = 12.0;
const MIN_DECAY: f64 = 0.5;
const MIN_LATE_RISE: f64 = -2.0;
const MAX_GROWTH: f64 = 6.0;

/// One key judged as the source of the sound.
#[derive(Clone, Debug)]
pub(super) struct Judged {
    pub score: KeyScore,
    pub gates: Vec<Reason>,
    pub evidence: Evidence,
    pub features: [f64; FEATURE_COUNT],
}

/// Largest drop, share of rising steps and plateau of a partial's level in the first 0.8 s.
type Envelope = (f64, f64, f64);

/// Judges candidate keys of one strike.
pub(super) struct Judge<'a> {
    pub work: &'a mut Workspace,
    pub audio: &'a [f32],
    pub spectra: &'a Spectra,
    pub info: &'a SegmentInfo,
    pub ranking: &'a Ranking,
    near: Reach,
    /// New energy below 5.5 kHz.
    total: f64,
    /// Another sound started within 0.35 s. (Alone, a low bass note's partials can swell too.)
    next_soon: bool,
    envelopes: Vec<(usize, Envelope)>,
}

/// Bins of the short windows around a bin of the long ones.
fn short_bins(spectra: &Spectra, slot: &Slot) -> std::ops::Range<usize> {
    let centre =
        crate::math::round(slot.bin as f64 * spectra.bin_hz / spectra.short_bin_hz) as usize;
    centre.saturating_sub(1).max(1)..(centre + 2).min(SHORT / 2)
}

fn sum(spectrum: &[f64], bins: std::ops::Range<usize>) -> f64 {
    spectrum.get(bins).map_or(0.0, |s| s.iter().sum())
}

/// The strongest slot (the first of equals).
pub(super) fn strongest<'s>(slots: impl IntoIterator<Item = &'s Slot>) -> Option<&'s Slot> {
    slots
        .into_iter()
        .reduce(|best, s| if s.snr > best.snr { s } else { best })
}

impl<'a> Judge<'a> {
    pub fn new(
        work: &'a mut Workspace,
        audio: &'a [f32],
        spectra: &'a Spectra,
        info: &'a SegmentInfo,
        ranking: &'a Ranking,
    ) -> Judge<'a> {
        let total = spectra
            .lasting
            .iter()
            .enumerate()
            .skip(spectra.bin(25.0))
            .take_while(|(i, _)| *i as f64 * spectra.bin_hz < 5500.0)
            .fold(0.0, |s, (_, p)| s + p);
        let next_soon = info
            .next_onset
            .is_some_and(|next| (next as i64 - spectra.onset) < samples(0.35, spectra.sample_rate));
        Judge {
            work,
            audio,
            spectra,
            info,
            ranking,
            near: Reach::cents(15.0),
            total,
            next_soon,
            envelopes: Vec::new(),
        }
    }

    /// Judges several candidates and adds how each compares with the others.
    pub fn judge_all(&mut self, scores: Vec<KeyScore>) -> Vec<Judged> {
        let mut judged: Vec<Judged> = scores.into_iter().map(|s| self.judge(s)).collect();
        let most = |f: &dyn Fn(&[f64; FEATURE_COUNT]) -> f64| {
            judged
                .iter()
                .map(|j| f(&j.features))
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let (salience, late, early, straight) = (
            most(&|f| f[0]),
            most(&|f| f[7]),
            most(&|f| f[6]),
            most(&|f| -f[24]),
        );
        let count = judged.len() as f64;
        for Judged { features: f, .. } in &mut judged {
            let compared = [
                f[0] - salience,
                f[7] - late,
                f[6] - early,
                -f[24] - straight,
                count,
            ];
            f[OWN_FEATURES..].copy_from_slice(&compared);
        }
        judged
    }

    fn judge(&mut self, score: KeyScore) -> Judged {
        let s = self.spectra;
        let (slots, key) = (&score.slots, score.key);
        let count = slots.len();

        // energy of the key's partials before the onset and at three moments after it, and how many stand out
        let (mut e_before, mut e_early, mut e_late, mut e_end) = (0.0, 0.0, 0.0, 0.0);
        let (mut early, mut late) = (0, 0);
        let present = |new: &[f64], floor: &[f64], bin: usize| {
            let peak = s.band(new, bin as f64 * s.bin_hz, self.near);
            floor
                .get(bin)
                .is_some_and(|&f| db(peak.power) - db(f) >= PRESENT_SNR)
        };
        for slot in slots {
            let bins = || slot.bin.saturating_sub(2).max(1)..(slot.bin + 3).min(s.early.len());
            e_early += sum(&s.early, bins());
            e_before += s.before.as_ref().map_or(0.0, |p| sum(p, bins()));
            e_late += s.late.as_ref().map_or(0.0, |p| sum(p, bins()));
            e_end += s.end.as_ref().map_or(0.0, |p| sum(p, bins()));
            early += usize::from(present(&s.new_early, &s.floor_early, slot.bin));
            if let (Some(new), Some(floor)) = (&s.new_late, &s.floor_late) {
                late += usize::from(present(new, floor, slot.bin));
            }
        }

        // the partials must jump right at the onset, and must not start a moment later
        let short_energy = |spectrum: &[f64]| {
            slots.iter().fold(0.0, |e, slot| {
                short_bins(s, slot)
                    .filter_map(|i| spectrum.get(i))
                    .fold(e, |e, p| e + p)
            })
        };
        let after = short_energy(&s.just_after);
        let rise = if s.onset >= SHORT as i64 {
            db(after) - db(short_energy(&s.just_before))
        } else {
            40.0
        };
        let growth = s
            .soon_after
            .iter()
            .map(|p| db(short_energy(p)) - db(after))
            .fold(-99.0, f64::max);
        let late_rise = if s.before.is_some() && s.late.is_some() {
            db(e_late) - db(e_before)
        } else {
            40.0
        };
        let decay = s.end.is_some().then(|| db(e_early) - db(e_end));
        let strongest = strongest(slots).copied();
        let drift = match (&s.late, strongest) {
            (Some(late), Some(top)) => cents(
                s.peak_frequency(late, top.bin),
                s.peak_frequency(&s.early, top.bin),
            )
            .abs(),
            _ => 0.0,
        };

        let mut gates = Vec::new();
        let mut gate = |fails: bool, reason: Reason| {
            if fails {
                gates.push(reason);
            }
        };
        gate(growth > MAX_GROWTH && self.next_soon, Reason::StartedLater);
        gate(late_rise < MIN_LATE_RISE, Reason::AlreadyRinging);
        gate(score.salience < MIN_SALIENCE, Reason::NoPartialSeries);
        gate(rise < MIN_RISE, Reason::NoAttack);
        gate(early < MIN_EARLY.min(count), Reason::TooFewPartials);
        gate(s.late.is_none(), Reason::TooShort);
        gate(
            s.late.is_some() && late < MIN_LATE.min(count),
            Reason::DiesTooFast,
        );
        gate(decay.is_some_and(|d| d < MIN_DECAY), Reason::HeldTone);
        gate(drift > MAX_DRIFT, Reason::PitchSlides);

        // share of the new energy on the key's partials; odd against even ones (square-wave beeps have almost no even ones)
        let (mut harmonic, mut odd, mut even) = (0.0, 0.0, 0.0);
        for slot in slots {
            let p = s
                .band(&s.lasting, slot.bin as f64 * s.bin_hz, self.near)
                .power;
            harmonic += p;
            if (2..=10).contains(&slot.k) {
                if slot.k % 2 == 1 { odd += p } else { even += p }
            }
        }
        let odd_even = (db(odd) - db(even)).clamp(-30.0, 30.0);
        let (inharmonicity, misfit, fitted) = self.inharmonicity_fit(slots);
        let (drop, rising, plateau) =
            strongest.map_or((0.0, 0.0, 0.0), |top| self.envelope(top.bin));
        let early_to_late = if s.late.is_some() {
            db(e_early) - db(e_late)
        } else {
            0.0
        };
        let late_to_end = if s.late.is_some() && s.end.is_some() {
            db(e_late) - db(e_end)
        } else {
            0.0
        };
        let best = self.ranking.best.key;
        let k = count as f64;

        let own: [f64; OWN_FEATURES] = [
            score.salience,
            self.ranking.margin,
            rise.min(40.0),
            growth.clamp(-20.0, 30.0),
            f64::from(u8::from(self.next_soon)),
            late_rise.clamp(-20.0, 40.0),
            early as f64,
            late as f64,
            k,
            early as f64 / k,
            late as f64 / k,
            decay.map_or(0.0, |d| d.clamp(-10.0, 40.0)),
            f64::from(u8::from(decay.is_some())),
            drift.min(50.0),
            (score.target / 440.0).log2(),
            strongest.map_or(0.0, |top| top.snr.min(60.0)),
            (harmonic / (self.total + 1e-30)).min(1.0),
            (db(e_early) - db(if e_before == 0.0 { 1e-30 } else { e_before })).clamp(-20.0, 60.0),
            self.info.busy as f64,
            self.info.flux.min(400.0) / 100.0,
            early_to_late.clamp(-20.0, 40.0),
            late_to_end.clamp(-20.0, 40.0),
            odd_even,
            inharmonicity * 1e4,
            misfit,
            fitted as f64,
            drop,
            rising,
            plateau,
            (typical_inharmonicity(f64::from(key.number())) * 1e4).log2(),
            f64::from(u8::from(key == best)),
            f64::from(key.number() - best.number()) / 12.0,
            (score.salience - self.ranking.top_salience).clamp(-10.0, 10.0),
        ];
        let mut features = [0.0; FEATURE_COUNT];
        features[..OWN_FEATURES].copy_from_slice(&own);
        Judged {
            evidence: Evidence {
                rise,
                late_rise,
                early,
                late,
                decay,
                drift,
            },
            gates,
            features,
            score,
        }
    }

    /// Fits the partials' stretch: a string's run progressively sharp, a beep's do not. Gives B, the misfit in cents
    /// and how many partials were clear enough to use.
    fn inharmonicity_fit(&self, slots: &[Slot]) -> (f64, f64, usize) {
        let s = self.spectra;
        // (k^2, (f / k)^2, k, f)
        let points: Vec<[f64; 4]> = slots
            .iter()
            .filter(|p| p.k <= 14 && p.snr >= 12.0 && (p.bin as f64) * s.bin_hz < 5000.0)
            .map(|p| {
                let (k, f) = (p.k as f64, s.peak_frequency(&s.early, p.bin));
                [k * k, (f / k) * (f / k), k, f]
            })
            .collect();
        let n = points.len();
        if n < 3 {
            return (0.0, 0.0, n);
        }
        let mean = |i: usize| points.iter().fold(0.0, |sum, p| sum + p[i]) / n as f64;
        let (mx, my) = (mean(0), mean(1));
        let sxy = points
            .iter()
            .fold(0.0, |sum, p| sum + (p[0] - mx) * (p[1] - my));
        let sxx = points
            .iter()
            .fold(0.0, |sum, p| sum + (p[0] - mx) * (p[0] - mx));
        let slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
        let level = my - slope * mx;
        if !(level > 0.0) {
            return (0.0, 0.0, n);
        }
        let b = (slope / level).clamp(-0.002, 0.004);
        let squares = points.iter().fold(0.0, |sum, p| {
            let fit = p[2] * (level * (1.0 + b * p[0]).max(1e-9)).sqrt();
            sum + cents(p[3], fit).powi(2)
        });
        (b, (squares / n as f64).sqrt().min(50.0), n)
    }

    /// Envelope of the partial at `bin` in 20 ms steps over 0.8 s.
    fn envelope(&mut self, bin: usize) -> Envelope {
        if let Some((_, known)) = self.envelopes.iter().find(|(b, _)| *b == bin) {
            return *known;
        }
        let (s, step) = (self.spectra, samples(0.02, self.spectra.sample_rate));
        let frequency = bin as f64 * s.bin_hz;
        let mut segment = Vec::new();
        let levels: Vec<f64> = (0..40)
            .map(|j| s.onset + j * step)
            .take_while(|from| from + 2 * step <= self.audio.len() as i64)
            .map(|from| {
                self.work
                    .windowed_into(self.audio, from, 2 * step as usize, &mut segment);
                db(power_at(&segment, s.sample_rate, frequency))
            })
            .collect();
        let steps = levels.len().saturating_sub(1);
        let drop = levels.windows(2).map(|l| l[0] - l[1]).fold(0.0, f64::max);
        let ups = levels.windows(2).filter(|l| l[1] > l[0] + 1.0).count();
        let envelope = (
            drop.min(40.0),
            if steps > 0 {
                ups as f64 / steps as f64
            } else {
                0.0
            },
            if levels.len() > 15 {
                (levels[15] - levels[2]).clamp(-30.0, 30.0)
            } else {
                0.0
            },
        );
        self.envelopes.push((bin, envelope));
        envelope
    }
}

/// The keys worth judging: the rule-based pick, its octaves, twelfths and neighbours, the runner-up, and the four with
/// the most salience, so a note hidden under a louder noise still gets judged.
pub(super) fn candidates(ranking: &Ranking) -> Vec<Key> {
    let n = ranking.best.key.number();
    let mut by_salience: Vec<&KeyScore> = ranking.scored.iter().collect();
    by_salience.sort_by(|a, b| b.salience.total_cmp(&a.salience));
    let related = [0, -12, 12, -19, 19, -24, 24, -1, 1]
        .into_iter()
        .filter_map(|d| Key::new(n + d));
    let mut keys: Vec<Key> = Vec::with_capacity(14);
    for key in related
        .chain(ranking.runner_up)
        .chain(by_salience.into_iter().take(4).map(|s| s.key))
    {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}
