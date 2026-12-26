//! Which key does a sound fit? Scores the keyboard by how well the new, lasting peaks fall on each key's partials.

use super::StrikeOptions;
use super::spectra::{BandPeak, Reach, Spectra};
use crate::key::{Key, partial_ratio, typical_inharmonicity};
use crate::math::{cents, db};

const MAX_PARTIALS: f64 = 30.0;
/// dB above the noise floor, and dB below the strongest peak, within which a partial counts.
const HIT_SNR: f64 = 10.0;
const HIT_RANGE: f64 = 40.0;
/// Weight of a missing partial, and of a missing fundamental in the mid and treble.
const MISS: f64 = 0.1;
const MISSING_FUNDAMENTAL: f64 = 0.6;
/// Mild preference for the note just played.
const STAY: f64 = 1.08;
/// A key an octave (or twelfth) up is taken when the partials only it explains hold less than this share.
const OCTAVE_RATIO: f64 = 0.03;
/// The octave below is taken when its own odd partials hold at least this share.
const DOWN_RATIO: f64 = 0.1;

/// What was found where one partial of a key belongs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slot {
    /// Partial number.
    pub k: usize,
    pub bin: usize,
    pub snr: f64,
}

/// How well a key explains the sound.
#[derive(Clone, Debug)]
pub(super) struct KeyScore {
    pub key: Key,
    pub salience: f64,
    pub slots: Vec<Slot>,
    pub target: f64,
}

/// The outcome of scoring the keyboard.
#[derive(Clone, Debug)]
pub(super) struct Ranking {
    /// The best key after the octave corrections.
    pub best: KeyScore,
    /// Salience of the best key before the corrections, and its lead over the runner-up.
    pub top_salience: f64,
    pub margin: f64,
    pub runner_up: Option<Key>,
    /// Every key scored, lowest first.
    pub scored: Vec<KeyScore>,
}

/// Scores keys against one strike's spectra.
pub(super) struct Scorer<'a> {
    spectra: &'a Spectra,
    options: &'a StrikeOptions<'a>,
    /// Power of the strongest new peak below 6 kHz.
    top: f64,
    slot_reach: Reach,
    half_reach: Reach,
    octave_reach: Reach,
}

impl<'a> Scorer<'a> {
    pub fn new(spectra: &'a Spectra, options: &'a StrikeOptions<'a>) -> Scorer<'a> {
        let top = spectra
            .lasting
            .iter()
            .enumerate()
            .skip(spectra.bin(25.0))
            .take_while(|(i, _)| *i as f64 * spectra.bin_hz < 6000.0)
            .fold(0.0f64, |m, (_, &p)| m.max(p));
        Scorer {
            spectra,
            options,
            top,
            slot_reach: Reach::cents(40.0),
            half_reach: Reach::cents(30.0),
            octave_reach: Reach::cents(35.0),
        }
    }

    /// Highest frequency looked at for a key: 5.5 kHz, but at least the 2nd partial of a top-octave note.
    fn ceiling(&self, target: f64) -> f64 {
        (2.6 * target)
            .max(5500.0)
            .min(self.spectra.sample_rate * 0.45)
    }

    /// Weight of a peak: how strong it is next to the strongest one, or 0 when it does not count.
    fn weight(&self, peak: BandPeak) -> f64 {
        if self.spectra.snr(peak) >= HIT_SNR && db(peak.power) - db(self.top) > -HIT_RANGE {
            (peak.power / self.top).sqrt()
        } else {
            0.0
        }
    }

    /// The peaks found at each partial of a key.
    fn slots(&self, key: Key, target: f64) -> impl Iterator<Item = (Slot, BandPeak)> {
        let b = typical_inharmonicity(f64::from(key.number()));
        let count = (self.ceiling(target) / target)
            .floor()
            .clamp(1.0, MAX_PARTIALS) as usize;
        (1..=count).map(move |k| {
            let peak = self.spectra.band(
                &self.spectra.lasting,
                target * partial_ratio(k as f64, b),
                self.slot_reach,
            );
            (
                Slot {
                    k,
                    bin: peak.bin,
                    snr: self.spectra.snr(peak),
                },
                peak,
            )
        })
    }

    pub fn score(&self, key: Key) -> KeyScore {
        let target = self.options.tuning.target(key);
        let b = typical_inharmonicity(f64::from(key.number()));
        let mut salience = 0.0;
        let mut slots = Vec::new();
        for (slot, peak) in self.slots(key, target) {
            let w = self.weight(peak);
            salience += if w > 0.0 { w } else { -MISS };
            if slot.k == 1 && target > 180.0 && w < 0.1 {
                salience -= MISSING_FUNDAMENTAL;
            }
            slots.push(slot);
        }
        // strong peaks halfway between the slots mean the real note is an octave lower
        for k in 1..=slots.len().min(8) {
            let f = target * partial_ratio(k as f64 - 0.5, b);
            if f > 25.0 {
                salience -=
                    self.weight(self.spectra.band(&self.spectra.lasting, f, self.half_reach));
            }
        }
        if self.options.recent == Some(key) && salience > 0.0 {
            salience *= STAY;
        }
        KeyScore {
            key,
            salience,
            slots,
            target,
        }
    }

    /// The strongest separate peaks.
    fn strongest_peaks(&self, count: usize) -> Vec<usize> {
        let g = &self.spectra.lasting;
        let mut peaks: Vec<usize> = (self.spectra.bin(25.0) + 1..g.len() - 1)
            .take_while(|&i| i as f64 * self.spectra.bin_hz < 6000.0)
            .filter(|&i| g[i] > g[i - 1] && g[i] >= g[i + 1] && g[i] > self.top * 1e-3)
            .collect();
        peaks.sort_by(|&a, &b| g[b].total_cmp(&g[a]));
        let mut kept: Vec<usize> = Vec::with_capacity(count);
        for i in peaks {
            if kept.iter().all(|&j| cents(i as f64, j as f64).abs() > 50.0) {
                kept.push(i);
                if kept.len() == count {
                    break;
                }
            }
        }
        kept
    }

    /// Scores the locked key, or every key with a partial at one of the strongest peaks.
    pub fn rank(&self) -> Option<Ranking> {
        let scored: Vec<KeyScore> = match self.options.lock {
            Some(key) => vec![self.score(key)],
            None => {
                let peaks: Vec<f64> = self
                    .strongest_peaks(6)
                    .into_iter()
                    .map(|i| i as f64 * self.spectra.bin_hz)
                    .collect();
                let explains_a_peak = |key: Key| {
                    let (target, b) = (
                        self.options.tuning.target(key),
                        typical_inharmonicity(f64::from(key.number())),
                    );
                    (1..=16).any(|k| {
                        peaks.iter().any(|&f| {
                            cents(f, target * partial_ratio(f64::from(k), b)).abs() < 50.0
                        })
                    })
                };
                Key::all()
                    .filter(|&key| explains_a_peak(key))
                    .map(|key| self.score(key))
                    .collect()
            }
        };
        let mut best = scored.first()?;
        let mut second: Option<&KeyScore> = None;
        for score in &scored[1..] {
            if score.salience > best.salience {
                second = Some(best);
                best = score;
            } else if second.is_none_or(|s| score.salience > s.salience) {
                second = Some(score);
            }
        }
        let margin = best.salience - second.map_or(-3.0, |s| s.salience);
        let runner_up = second.map(|s| s.key);
        let top_salience = best.salience;
        let best = if self.options.lock.is_some() {
            best.clone()
        } else {
            self.correct_octave(best.clone())
        };
        Some(Ranking {
            best,
            top_salience,
            margin,
            runner_up,
            scored,
        })
    }

    /// Moves the pick up when its partials skip every 2nd or 3rd slot, and down when the octave below has odd partials
    /// of its own with a weak fundamental (common in the tenor).
    fn correct_octave(&self, mut best: KeyScore) -> KeyScore {
        let energy = |key: Key, partials: &[usize]| {
            let (target, b) = (
                self.options.tuning.target(key),
                typical_inharmonicity(f64::from(key.number())),
            );
            let ceiling = self.ceiling(target);
            let at = partials
                .iter()
                .map(|&k| target * partial_ratio(k as f64, b))
                .filter(|&f| f < ceiling);
            at.fold(0.0, |sum, f| {
                sum + self
                    .spectra
                    .band(&self.spectra.lasting, f, self.octave_reach)
                    .power
            })
        };
        let moved = |from: &KeyScore, key: Key| {
            let target = self.options.tuning.target(key);
            KeyScore {
                key,
                salience: from.salience,
                slots: self.slots(key, target).map(|s| s.0).collect(),
                target,
            }
        };
        for _ in 0..3 {
            let (key, n) = (best.key, best.key.number());
            let up = if let Some(octave) = Key::new(n + 12).filter(|_| {
                energy(key, &[1, 3, 5, 7, 9]) < OCTAVE_RATIO * energy(key, &[2, 4, 6, 8, 10])
            }) {
                octave
            } else if let Some(twelfth) = Key::new(n + 19).filter(|_| {
                energy(key, &[1, 2, 4, 5, 7, 8]) < OCTAVE_RATIO * energy(key, &[3, 6, 9, 12])
            }) {
                twelfth
            } else {
                break;
            };
            best = moved(&best, up);
        }
        if let Some(below) = Key::new(best.key.number() - 12)
            && energy(below, &[3, 5, 7, 9]) >= DOWN_RATIO * energy(below, &[2, 4, 6, 8, 10])
        {
            best = moved(&best, below);
        }
        best
    }
}
