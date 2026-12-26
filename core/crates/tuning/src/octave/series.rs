//! The two stiff-string series of an octave.

use super::spectrum::{Hole, Peak, Spectrum};
use crate::math::{cents, partial, ratio, two_partials, upper_median};
use crate::string::{Line, Point};

/// Zero-padded bins between two peaks for them to count as separate.
const SEPARATE: i64 = 4;
/// An upper note's peak: dB above the noise, and below the lower note's partial beside it.
const UPPER_CLEAR: f64 = 15.0;
const UPPER_BELOW: f64 = 30.0;

/// A fitted string with the covariance of its line `y = a + b x`.
#[derive(Clone, Debug)]
pub(super) struct Fit {
    pub f0: f64,
    pub b: f64,
    slope: f64,
    var_a: f64,
    var_b: f64,
    cov: f64,
    /// Scatter in cents.
    pub scale: f64,
    /// Which partials kept some weight.
    kept: Vec<bool>,
}

impl Fit {
    /// Outlier-resistant fit through partials given as (number, frequency, dB above the noise).
    fn through(partials: impl Iterator<Item = (f64, f64, f64)>) -> Option<Fit> {
        let points: Vec<Point> = partials
            .map(|(k, f, snr)| Point::new(k, f, ((snr - 8.0) / 25.0).clamp(0.05, 1.0)))
            .collect();
        let line = Line::fit(&points, 6);
        if !(line.a > 0.0) {
            return None;
        }
        let y2 = line.y_scale().powi(2);
        let (var_a, var_b, cov) = match line.sums {
            Some(s) if s.det > 0.0 => (y2 * s.sxx / s.det, y2 * s.s / s.det, -y2 * s.sx / s.det),
            _ => (f64::INFINITY, f64::INFINITY, 0.0),
        };
        Some(Fit {
            f0: line.a.sqrt(),
            b: if line.b > 0.0 { line.b / line.a } else { 1e-7 },
            slope: line.b,
            var_a,
            var_b,
            cov,
            scale: line.scale,
            kept: line.weights.iter().map(|w| *w > 0.0).collect(),
        })
    }

    /// A string known only from two partials: `spread` is the error to assume for the fundamental, in Hz, and `doubt` that of
    /// B, as a share of it.
    fn assumed(f0: f64, b: f64, spread: f64, doubt: f64, partials: usize) -> Fit {
        let slope = f0 * f0 * b;
        Fit {
            f0,
            b,
            slope,
            var_a: (2.0 * f0 * spread).powi(2),
            var_b: (slope * doubt).powi(2),
            cov: 0.0,
            scale: 1.0,
            kept: vec![true; partials],
        }
    }

    pub fn partial(&self, k: f64) -> f64 {
        partial(self.f0, self.b, k)
    }

    /// Frequency of a partial and its standard error.
    pub fn partial_with_error(&self, k: f64) -> (f64, f64) {
        let x = k * k;
        let y = (self.f0 * self.f0 + self.slope.max(0.0) * x).sqrt();
        let variance = self.var_a + x * x * self.var_b + 2.0 * x * self.cov;
        (k * y, k / (2.0 * y) * variance.max(0.0).sqrt())
    }
}

fn fundamental(k: f64, f: f64, b: f64) -> f64 {
    f / (k * (1.0 + b * k * k).sqrt())
}

/// The lower note, read from its odd partials: the upper note puts no energy there.
pub(super) struct Lower {
    pub fit: Fit,
    /// Odd partials found.
    pub odd: Vec<(f64, Peak)>,
    /// Spread of the note's own strings in cents.
    pub string_spread: f64,
    /// Middle level of the odd partials against the even ones next to them, in dB.
    pub odd_level: f64,
}

impl Lower {
    /// Finds the odd partials of a note, one by one from a prediction.
    pub fn find(s: &Spectrum, guess: f64, usual_b: f64, highest: f64) -> Option<Lower> {
        let (mut f0, mut b) = (guess, usual_b);
        let mut odd: Vec<(f64, Peak)> = Vec::new();
        let mut missed = 0;
        let fit_all =
            |odd: &[(f64, Peak)]| Fit::through(odd.iter().map(|(k, p)| (*k, p.frequency, p.snr)));
        let pair = |odd: &[(f64, Peak)]| {
            two_partials(
                (odd[0].0, odd[0].1.frequency),
                (odd[1].0, odd[1].1.frequency),
            )
        };
        for k in (1..=41).step_by(2).map(f64::from) {
            let expected = partial(f0, b, k);
            if expected > highest {
                break;
            }
            let peak = if odd.len() == 1 {
                // B is only known to a factor of about 3 yet: search that whole range
                let (x, y) = (partial(f0, b * 0.25, k), partial(f0, b * 3.0, k));
                s.strongest(x.min(y) * 0.994, x.max(y) * 1.006, &[])
            } else {
                let share = if odd.is_empty() {
                    0.03
                } else {
                    0.004 + 0.0004 * k
                };
                let reach = (expected * share).max(3.0 * s.bin);
                s.nearest(expected - reach, expected + reach, expected)
            };
            let Some(peak) = peak else {
                missed += 1;
                if missed >= 4 && k > 7.0 {
                    break;
                }
                continue;
            };
            missed = 0;
            odd.push((k, peak));
            match odd.len() {
                1 => f0 = fundamental(k, peak.frequency, b),
                2 => {
                    let two = pair(&odd);
                    if two > 0.0 && two < 0.05 {
                        b = two;
                    }
                    f0 = fundamental(odd[0].0, odd[0].1.frequency, b);
                }
                _ => {
                    if let Some(fit) = fit_all(&odd) {
                        (f0, b) = (fit.f0, fit.b);
                    }
                }
            }
        }
        if odd.len() < 2 {
            return None;
        }
        let fit = if odd.len() >= 3 { fit_all(&odd) } else { None };
        let fit = fit.unwrap_or_else(|| {
            let two = pair(&odd);
            let is_plausible = two > usual_b * 0.1 && two < usual_b * 10.0;
            let b = if is_plausible { two } else { usual_b };
            let (k, first) = odd[0];
            let doubt = if is_plausible { 0.15 } else { 0.6 };
            Fit::assumed(
                fundamental(k, first.frequency, b),
                b,
                0.25 * s.bin / k,
                doubt,
                odd.len(),
            )
        });

        // the furthest peak within 15 dB of each odd partial, inside 6 cents either side
        let last = s.power.len() as i64;
        let mut spread: Vec<f64> = odd
            .iter()
            .map(|(_, p)| {
                let first = ((p.frequency * ratio(-6.0) / s.bin).floor() as i64).max(2);
                let last = ((p.frequency * ratio(6.0) / s.bin).ceil() as i64).min(last - 2);
                (first..=last)
                    .filter(|i| s.is_peak(*i) && s.at(*i) > s.at(p.bin) * 0.0316)
                    .map(|i| cents(i as f64 * s.bin, p.frequency).abs())
                    .fold(0.0, f64::max)
            })
            .collect();
        spread.sort_by(f64::total_cmp);
        let string_spread = spread[(spread.len() as f64 * 0.75) as usize].min(4.0);
        let against_even = odd.iter().map(|(k, p)| {
            let even = [k - 1.0, k + 1.0]
                .into_iter()
                .filter(|k| *k >= 2.0)
                .map(|k| {
                    let f = fit.partial(k);
                    s.level(f, (f * 0.0012).max(2.0 * s.bin)).level
                });
            p.level - even.fold(f64::NEG_INFINITY, f64::max)
        });
        let odd_level = upper_median(against_even.collect()).unwrap_or(-60.0);
        Some(Lower {
            fit,
            odd,
            string_spread,
            odd_level,
        })
    }

    /// Bins around a partial that belong to the note's own strings.
    fn own_reach(&self, s: &Spectrum, f: f64) -> i64 {
        let reach = f * (ratio(self.string_spread + 1.2) - 1.0) / s.bin;
        SEPARATE.max(reach.ceil() as i64)
    }

    /// The note's own partial at a frequency.
    fn own(&self, s: &Spectrum, f: f64) -> Peak {
        s.level(f, (f * 0.0006).max(2.0 * s.bin))
    }

    /// Even partials clear enough to look beside: k, where partial 2k is, and what is there.
    fn places<'a>(
        &'a self,
        s: &'a Spectrum,
        highest: f64,
    ) -> impl Iterator<Item = (f64, f64, Peak)> + 'a {
        (1..=30)
            .map(f64::from)
            .map(|k| (k, self.fit.partial(2.0 * k)))
            .take_while(move |(_, f)| *f <= highest)
            .map(|(k, f)| (k, f, self.own(s, f)))
            .filter(|(_, _, own)| own.snr >= 15.0)
    }

    pub fn count_places(&self, s: &Spectrum, highest: f64) -> usize {
        self.places(s, highest).count()
    }

    /// Separate peaks beside the even partials, outside the note's own partials and string spread.
    pub fn peaks_beside(&self, s: &Spectrum, highest: f64) -> Vec<Beside> {
        let mut out = Vec::new();
        for (k, f, own) in self.places(s, highest) {
            let hole = |j: f64| {
                let fj = self.fit.partial(j);
                Hole {
                    bin: self.own(s, fj).bin,
                    reach: self.own_reach(s, fj),
                }
            };
            let holes = [
                hole(2.0 * k - 1.0),
                Hole {
                    bin: own.bin,
                    reach: self.own_reach(s, f),
                },
                hole(2.0 * k + 1.0),
            ];
            // a peak is the lower note's own string when every measurable odd neighbour shows a side peak at that offset too
            let mut odd_sides = Vec::new();
            for (j, hole) in [(2.0 * k - 1.0, holes[0]), (2.0 * k + 1.0, holes[2])] {
                let fj = self.fit.partial(j);
                let beside = self.own(s, fj);
                if fj <= highest && beside.snr >= 15.0 {
                    odd_sides.push(side_offsets(s, fj, &beside, hole.reach));
                }
            }
            for peak in s.peaks(f - 0.4 * self.fit.f0, f + 0.4 * self.fit.f0, &holes) {
                if peak.snr < UPPER_CLEAR || peak.level < own.level - UPPER_BELOW {
                    continue;
                }
                let offset = cents(peak.frequency, f);
                let is_like = |o: &f64| (o - offset).abs() < 1.2 + 0.05 * offset.abs();
                if !odd_sides.is_empty() && odd_sides.iter().all(|side| side.iter().any(is_like)) {
                    continue;
                }
                out.push(Beside {
                    k,
                    frequency: peak.frequency,
                    snr: peak.snr,
                    level: peak.level - own.level,
                    lower: f,
                });
            }
        }
        out
    }

    /// Odd partials with a side peak at the offset the upper note's partials have beside the even ones, out of those looked
    /// at. A second string of the lower note puts them there; an upper note doesn't.
    pub fn odd_sides(&self, s: &Spectrum, upper: &[Beside], highest: f64) -> (usize, usize) {
        let (mut found, mut looked) = (0, 0);
        if upper.len() < 2 {
            return (0, 0);
        }
        let offset = |p: &Beside| cents(p.frequency, p.lower);
        for (i, a) in upper.iter().enumerate() {
            for j in [2.0 * a.k - 1.0, 2.0 * a.k + 1.0] {
                let other = if j < 2.0 * a.k {
                    i.checked_sub(1)
                } else {
                    Some(i + 1)
                };
                let d = match other.and_then(|i| upper.get(i)) {
                    Some(b) => {
                        offset(a)
                            + (offset(b) - offset(a)) * (j - 2.0 * a.k) / (2.0 * b.k - 2.0 * a.k)
                    }
                    None => offset(a),
                };
                let f = self.fit.partial(j);
                if f > highest {
                    continue;
                }
                let own = self.own(s, f);
                if own.snr < 15.0 {
                    continue;
                }
                looked += 1;
                let at = f * ratio(d);
                let reach = (at * 0.0009).max(1.5 * s.bin);
                let hole = Hole {
                    bin: own.bin,
                    reach: self.own_reach(s, f),
                };
                let side = s.strongest(at - reach, at + reach, &[hole]);
                if side.is_some_and(|q| q.snr >= UPPER_CLEAR && q.level >= own.level - UPPER_BELOW)
                {
                    found += 1;
                }
            }
        }
        (found, looked)
    }
}

/// Offsets in cents of the peaks beside one of a note's partials: its own other strings.
fn side_offsets(s: &Spectrum, f: f64, own: &Peak, reach: i64) -> Vec<f64> {
    let span = f * (ratio(35.0) - 1.0);
    s.band(f - span, f + span)
        .filter(|i| s.is_peak(*i) && (i - own.bin).abs() >= reach)
        .map(|i| s.peak(i))
        .filter(|p| !(p.snr < 12.0 || p.level < own.level - 30.0))
        .map(|p| cents(p.bin as f64 * s.bin, f))
        .collect()
}

/// A separate peak beside partial 2k of the lower note: perhaps partial k of an upper one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside {
    pub k: f64,
    pub frequency: f64,
    pub snr: f64,
    /// Against the lower note's partial, in dB.
    pub level: f64,
    /// Where partial 2k of the lower note is.
    pub lower: f64,
}

/// The upper note: the best stiff-string series through the peaks beside the lower one's.
#[derive(Default)]
pub(super) struct Upper {
    pub fit: Option<Fit>,
    pub partials: Vec<Beside>,
    pub used: usize,
}

impl Upper {
    /// Tries every pair of peaks, keeps the pair whose string passes nearest to most of the others, and fits it to those. The
    /// upper note's B lies between 0.2 and 3.8 times the lower's; 4 times would be the lower note's own even partials.
    pub fn find(s: &Spectrum, lower: &Fit, peaks: &[Beside]) -> Upper {
        let near = |f0: f64, b: f64| {
            let mut got: Vec<Beside> = Vec::new();
            // peaks come in order of k
            for group in peaks.chunk_by(|p, q| p.k == q.k) {
                let expected = partial(f0, b, group[0].k);
                let mut nearest = None;
                let mut reach = (expected * 0.00087).max(1.5 * s.bin); // 1.5 cents
                for p in group {
                    let d = (p.frequency - expected).abs();
                    if d <= reach {
                        (nearest, reach) = (Some(*p), d);
                    }
                }
                got.extend(nearest);
            }
            got
        };
        let twice = 2.0 * lower.partial(1.0);
        let is_possible = |f0: f64, b: f64| {
            b >= 0.2 * lower.b
                && b <= 3.8 * lower.b
                && cents(partial(f0, b, 1.0), twice).abs() <= 15.0
        };
        let mut best: Option<(f64, Vec<Beside>, f64, f64)> = None;
        for (i, p) in peaks.iter().enumerate() {
            for q in peaks[i + 1..].iter().filter(|q| q.k != p.k) {
                let b = two_partials((p.k, p.frequency), (q.k, q.frequency));
                if !(b >= 0.2 * lower.b && b <= 3.8 * lower.b) {
                    continue;
                }
                let f0 = fundamental(p.k, p.frequency, b);
                if !is_possible(f0, b) {
                    continue;
                }
                let got = near(f0, b);
                let score = got
                    .iter()
                    .fold(0.0, |sum, p| sum + ((p.snr - 10.0) / 20.0).min(1.0));
                if best.as_ref().is_none_or(|(top, ..)| score > *top) {
                    best = Some((score, got, f0, b));
                }
            }
        }
        let Some((_, mut partials, f0, b)) = best else {
            return Upper::default();
        };
        let fit_all = |partials: &[Beside]| {
            Fit::through(partials.iter().map(|p| (p.k, p.frequency, p.snr)))
                .filter(|fit| is_possible(fit.f0, fit.b))
        };
        let mut fit = if partials.len() >= 3 {
            fit_all(&partials)
        } else {
            None
        };
        if let Some(first) = &fit {
            let again = near(first.f0, first.b);
            if again.len() > partials.len()
                && let Some(better) = fit_all(&again)
            {
                (partials, fit) = (again, Some(better));
            }
        }
        if fit.is_none() && partials.len() >= 2 {
            let spread = 0.25 * s.bin / partials[0].k;
            fit = Some(Fit::assumed(f0, b, spread, 0.15, partials.len()));
        }
        let used = fit
            .as_ref()
            .map_or(0, |fit| fit.kept.iter().filter(|kept| **kept).count());
        Upper {
            fit,
            partials,
            used,
        }
    }
}
