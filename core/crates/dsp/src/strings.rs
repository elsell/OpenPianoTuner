//! Hears whether the strings of one key are at different pitches.
//!
//! Strings a few cents apart are too close to show as separate peaks at once, and what gives them away, the beating, looks
//! at a low partial much like a string's uneven dying away. But strings `d` cents apart are `d` cents apart at every partial,
//! so many times more hertz at a high one than at the lowest. So each partial is taken down to a slow signal, its decay taken
//! off, and the two pitches that explain it best are looked for. The strings are apart when the partials that could tell say so.

use std::f64::consts::{LN_2, PI};

use crate::math::samples;
use crate::spectrum::hann;
use crate::tone::phasors_at;

/// Seconds between looks, the longest stretch and the shortest that tells anything.
const EVERY: f64 = 0.01;
const LONGEST: f64 = 1.6;
const SHORTEST: f64 = 0.35;
/// Farthest from the partial's middle that a string is looked for, in Hz and cents.
const FARTHEST: f64 = 40.0;
const FARTHEST_CENTS: f64 = 35.0;
/// Times two pitches must turn against each other to be told from one that dies away unevenly.
const TURNS: f64 = 1.6;
/// How strong the second must be against the first.
const SECOND: f64 = 0.2;
/// Smallest difference looked for, in cents.
pub(crate) const LEAST: f64 = 1.5;
/// Steps of the search either way when a pitch is looked at again.
const NEAR: i64 = 6;
/// A partial is followed until it has fallen this far (dB) or into the noise.
const FALLS: f64 = 40.0;

/// Most strings a key has.
pub const MOST_STRINGS: usize = 3;
/// Pitches closer than this (cents) aren't looked for.
const AS_ONE: f64 = 2.0;
/// Steps of the search for their pitches, in cents, and how many to each side.
const COARSE: f64 = 0.25;
const PLACES: i32 = 100;
/// Strings at least this far apart (cents) are told as two: closer than that, the strings of a good unison differ as much.
const CLEARLY: f64 = 2.5;
/// Most of what one pitch leaves unexplained that a second may still leave, and a third of what two leave.
const SECOND_LEAVES: f64 = 0.65;
const THIRD: f64 = 0.75;
/// Fewest partials that can tell a pin being turned from strings that beat, and steps to each side for the pitch at a moment.
const FEWEST_MOVING: usize = 3;
const AROUND: usize = 5;
/// A pin was turned when following it leaves less unexplained than this many times what two still strings do, and one still
/// string left more than this.
const TURNED: f64 = 1.2;
const STEADY: f64 = 0.25;
const NEARBY: i32 = 24;
/// Keeps two pitches nearly the same from cancelling each other out.
const STIFF: f64 = 0.01;

/// One of the pitches heard in a strike: a string, or several that are in tune with each other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringPitch {
    /// Cents from the pitch that was read for the key.
    pub cents: f64,
    /// Share of the sound, 0 to 1.
    pub share: f64,
}

/// What a key's partials say about its strings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Strings {
    /// The pitches heard, the lowest first.
    pub pitches: [StringPitch; MOST_STRINGS],
    /// How many of them there are, 0 when the sound was too short to tell.
    pub count: usize,
    /// It was one string whose pin was turned while it rang.
    pub turned: bool,
    /// How far apart the two strongest pitches are, in cents; 0 when one pitch explains the sound.
    pub apart: f64,
    /// Share of the partials that could tell which hear two pitches, 0 to 1.
    pub share: f64,
    /// Partials that could tell.
    pub partials: usize,
}

impl Strings {
    /// Tells the pitches from another one, this many cents below the one they were told from.
    pub(crate) fn from(&mut self, cents: f64) {
        for p in &mut self.pitches[..self.count] {
            p.cents += cents;
        }
    }
}

type Complex = (f64, f64);
fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn turn(angle: f64) -> Complex {
    let (sin, cos) = angle.sin_cos();
    (cos, sin)
}
fn size(a: Complex) -> f64 {
    a.0.hypot(a.1)
}

/// Looks at the partials (number, frequency, power of the sound between them) in `sound`, which starts after the hammer. The
/// pitches are told from the frequency of the partial `own`.
pub(crate) fn listen(
    sound: &[f32],
    sample_rate: f64,
    frame: usize,
    partials: &[(usize, f64, f64)],
    own: usize,
) -> Strings {
    let hop = samples(EVERY, sample_rate) as usize;
    let window = hann(frame);
    let frequencies: Vec<f64> = partials.iter().map(|p| p.1).collect();
    let mut slow = vec![Vec::new(); partials.len()];
    let mut segment = Vec::new();
    let mut out = vec![(0.0, 0.0); partials.len()];
    let looks = (sound.len().saturating_sub(frame) / hop + 1).min((LONGEST / EVERY) as usize);
    if sound.len() < frame || (looks as f64) * EVERY < SHORTEST {
        return Strings::default();
    }
    for (n, part) in sound.windows(frame).step_by(hop).take(looks).enumerate() {
        segment.clear();
        segment.extend(part.iter().zip(&window).map(|(&v, w)| f64::from(v) * w));
        phasors_at(&segment, sample_rate, &frequencies, &mut out);
        for ((z, f), slow) in out.iter().zip(&frequencies).zip(&mut slow) {
            // each look counts its phase from its own start: take off what the partial itself turned
            let angle = -2.0 * PI * f * (n * hop) as f64 / sample_rate;
            slow.push(times(*z, turn(angle)));
        }
    }

    let heard: Vec<Heard> = partials
        .iter()
        .zip(&slow)
        .filter_map(|((k, f, floor), z)| {
            let (len, seconds) = lasts(z, *floor);
            (seconds >= SHORTEST).then(|| Heard::new(*k, *f, &z[..len]))
        })
        .collect();
    // without the partial itself nothing says where the strings lie, only how far apart
    let lasting = |i: usize| lasts(&slow[i], partials[i].2).1 >= SHORTEST;
    let own = partials.iter().position(|p| p.0 == own).filter(|i| lasting(*i)).map(|i| (0..i).filter(|j| lasting(*j)).count());
    let (pitches, count, turned) = own.map_or_else(Default::default, |own| pitches(&heard, own));
    let few = partials.len() < 3;
    let (mut can, mut hear, mut able) = (0.0, Vec::new(), 0);
    for ((k, f, floor), z) in partials.iter().zip(&slow) {
        let (len, seconds) = lasts(z, *floor);
        if seconds < SHORTEST {
            continue;
        }
        let to_cents = 1200.0 / LN_2 / f;
        let reach = FARTHEST.min(f * ((FARTHEST_CENTS / 1200.0).exp2() - 1.0)).max(3.0 / seconds);
        let (hertz, second) = two_pitches(&z[..len], reach);
        let cents = hertz * to_cents;
        let weight = (*k as f64).sqrt().min(3.0);
        let two = cents >= LEAST && hertz * seconds >= TURNS && second >= SECOND;
        if two {
            hear.push((cents, weight));
        }
        // a partial can speak against two pitches only where it would show any that far apart
        let whole = f * ((FARTHEST_CENTS / 1200.0).exp2() - 1.0) <= FARTHEST;
        if two || (whole && LEAST / to_cents * seconds >= TURNS) {
            can += weight;
            able += 1;
        }
    }
    if hear.is_empty() || (hear.len() < 2 && !few) {
        return Strings { pitches, count, turned, partials: able, ..Strings::default() };
    }
    hear.sort_by(|a, b| a.0.total_cmp(&b.0));
    let heard: f64 = hear.iter().map(|h| h.1).sum();
    let mut sum = 0.0;
    let middle = hear.iter().find(|h| {
        sum += h.1;
        sum >= heard / 2.0
    });
    Strings {
        apart: middle.map_or(0.0, |h| h.0),
        share: heard / can,
        partials: able,
        pitches,
        count,
        turned,
    }
}

/// The two pitches that explain a slow signal best, its overall decay aside: how far apart in Hz, and how strong the second is.
fn two_pitches(z: &[Complex], reach: f64) -> (f64, f64) {
    let n = z.len();
    // the decay, from a straight line through the level
    let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for (i, v) in z.iter().enumerate() {
        let (x, y) = (i as f64, (size(*v) + 1e-30).ln());
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let count = n as f64;
    let slope = (count * sxy - sx * sy) / (count * sxx - sx * sx);
    let level = (sy - slope * sx) / count;
    let weights: Vec<f64> = (0..n).map(|i| (PI * (i as f64 + 1.0) / (count + 1.0)).sin()).collect();
    let y: Vec<Complex> = z
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let k = (-level - slope * i as f64).exp();
            (v.0 * k, v.1 * k)
        })
        .collect();
    let step = 0.2 / (count * EVERY);
    let places = (reach / step).ceil() as i64;
    // the strongest pitch in a signal, looking at every so many places
    let look = |y: &[Complex], from: i64, to: i64, every: usize| -> (f64, Complex) {
        let mut best = (0.0, (0.0, 0.0), -1.0);
        for place in (from..=to).step_by(every) {
            let f = place as f64 * step;
            let one = turn(-2.0 * PI * f * EVERY);
            let (mut at, mut sum) = ((1.0, 0.0), (0.0, 0.0));
            for (v, w) in y.iter().zip(&weights) {
                let part = times(*v, at);
                sum = (sum.0 + w * part.0, sum.1 + w * part.1);
                at = times(at, one);
            }
            let power = sum.0 * sum.0 + sum.1 * sum.1;
            if power > best.2 {
                best = (f, sum, power);
            }
        }
        let total: f64 = weights.iter().sum();
        (best.0, (best.1.0 / total, best.1.1 / total))
    };
    let near = |y: &[Complex], f: f64| {
        let middle = (f / step).round() as i64;
        look(y, middle - NEAR, middle + NEAR, 1)
    };
    let anywhere = |y: &[Complex]| near(y, look(y, -places, places, 3).0);
    let without = |y: &[Complex], (f, a): (f64, Complex)| -> Vec<Complex> {
        y.iter()
            .enumerate()
            .map(|(i, v)| {
                let p = times(a, turn(2.0 * PI * f * EVERY * i as f64));
                (v.0 - p.0, v.1 - p.1)
            })
            .collect()
    };
    // the first takes in part of the second and the other way round: a few turns by each sort them out
    let mut first = anywhere(&y);
    let mut second = anywhere(&without(&y, first));
    for _ in 0..6 {
        first = near(&without(&y, second), first.0);
        second = near(&without(&y, first), second.0);
    }
    let (a, b) = (size(first.1), size(second.1));
    ((first.0 - second.0).abs(), a.min(b) / (a.max(b) + 1e-30))
}

/// How many looks a partial can be followed for, and seconds.
fn lasts(z: &[Complex], floor: f64) -> (usize, f64) {
    let powers: Vec<f64> = z.iter().map(|z| z.0 * z.0 + z.1 * z.1).collect();
    let bar = (powers.iter().copied().fold(0.0, f64::max) * 10f64.powf(-FALLS / 10.0)).max(10.0 * floor);
    // until it stays down: a beat's null comes back
    let len = powers.iter().rposition(|p| *p > bar).map_or(0, |i| i + 1);
    (len, len as f64 * EVERY)
}

/// One partial's slow signal with its decay taken off, looked at from every pitch near it.
struct Heard {
    /// Hz that one cent is.
    cent: f64,
    /// How much it says: a high partial tells strings apart better.
    weight: f64,
    y: Vec<Complex>,
    window: Vec<f64>,
    /// The part of `y` at each place of the search, for a `y` of power 1 and pitches of power 1.
    places: Vec<Complex>,
    /// What two pitches some places apart have in common.
    common: Vec<Complex>,
}
impl Heard {
    fn new(k: usize, frequency: f64, z: &[Complex]) -> Heard {
        let n = z.len() as f64;
        let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
        for (i, v) in z.iter().enumerate() {
            let (x, y) = (i as f64, (size(*v) + 1e-30).ln());
            (sx, sy, sxx, sxy) = (sx + x, sy + y, sxx + x * x, sxy + x * y);
        }
        let slope = ((n * sxy - sx * sy) / (n * sxx - sx * sx)).min(0.0);
        let window: Vec<f64> = (0..z.len()).map(|i| (PI * (i as f64 + 1.0) / (n + 1.0)).sin()).collect();
        let whole = window.iter().map(|w| w * w).sum::<f64>().sqrt();
        let window: Vec<f64> = window.iter().map(|w| w / whole).collect();
        let mut y: Vec<Complex> = z
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let k = (-slope * i as f64).exp();
                (v.0 * k, v.1 * k)
            })
            .collect();
        let power = y.iter().zip(&window).map(|(v, w)| w * w * (v.0 * v.0 + v.1 * v.1)).sum::<f64>().sqrt() + 1e-30;
        for v in &mut y {
            *v = (v.0 / power, v.1 / power);
        }
        let mut heard = Heard { cent: frequency * LN_2 / 1200.0, weight: (k as f64).sqrt().min(3.0) * (n * EVERY).min(1.0), y, window, places: Vec::new(), common: Vec::new() };
        heard.places = (-PLACES..=PLACES).map(|i| heard.at(i as f64 * COARSE)).collect();
        heard.common = (0..=2 * PLACES).map(|i| heard.shared(i as f64 * COARSE)).collect();
        heard
    }
    /// The part of `y` at a pitch.
    fn at(&self, cents: f64) -> Complex {
        let step = turn(-2.0 * PI * cents * self.cent * EVERY);
        let (mut now, mut sum) = ((1.0, 0.0), (0.0, 0.0));
        for (v, w) in self.y.iter().zip(&self.window) {
            let part = times(*v, now);
            sum = (sum.0 + w * w * part.0, sum.1 + w * w * part.1);
            now = times(now, step);
        }
        sum
    }
    /// What a pitch has in common with one this many cents above it.
    fn shared(&self, cents: f64) -> Complex {
        let step = turn(2.0 * PI * cents * self.cent * EVERY);
        let (mut now, mut sum) = ((1.0, 0.0), (0.0, 0.0));
        for w in &self.window {
            sum = (sum.0 + w * w * now.0, sum.1 + w * w * now.1);
            now = times(now, step);
        }
        sum
    }
}

/// How much of a partial pitches explain, given its part at each and what each two have in common, and how loud each is.
fn explained(z: &[Complex], common: impl Fn(usize, usize) -> Complex) -> (f64, [f64; MOST_STRINGS]) {
    // the normal equations by elimination, a little stiffened for pitches nearly the same
    let n = z.len();
    let mut a = [[(0.0, 0.0); MOST_STRINGS + 1]; MOST_STRINGS];
    for i in 0..n {
        for j in 0..n {
            a[i][j] = if i == j { (1.0 + STIFF, 0.0) } else { common(i, j) };
        }
        a[i][n] = z[i];
    }
    for i in 0..n {
        let d = a[i][i];
        let whole = d.0 * d.0 + d.1 * d.1 + 1e-30;
        for j in 0..n {
            if j != i {
                let k = times(a[j][i], (d.0 / whole, -d.1 / whole));
                for c in i..=n {
                    let t = times(k, a[i][c]);
                    a[j][c] = (a[j][c].0 - t.0, a[j][c].1 - t.1);
                }
            }
        }
    }
    let (mut sum, mut loud) = (0.0, [0.0; MOST_STRINGS]);
    for i in 0..n {
        let d = a[i][i];
        let whole = d.0 * d.0 + d.1 * d.1 + 1e-30;
        let x = times(a[i][n], (d.0 / whole, -d.1 / whole));
        sum += x.0 * z[i].0 + x.1 * z[i].1;
        loud[i] = x.0 * x.0 + x.1 * x.1;
    }
    (sum.min(1.0), loud)
}

/// The best place for pitches this many steps above the lowest, in one partial: strings lie as far apart in each, but no partial
/// lies quite where the others say. How much they explain, how loud each is and which step the lowest is at.
fn best_place(p: &Heard, gaps: &[i32]) -> (f64, [f64; MOST_STRINGS], i32) {
    let top = gaps.last().copied().unwrap_or(0);
    let reach = ((FARTHEST / p.cent / COARSE) as i32).min(PLACES);
    let mut best = (-1.0, [0.0; MOST_STRINGS], 0);
    let mut z = [(0.0, 0.0); MOST_STRINGS];
    let mut place = [0; MOST_STRINGS];
    place[1..=gaps.len()].copy_from_slice(gaps);
    let n = gaps.len() + 1;
    let mut table = [[(0.0, 0.0); MOST_STRINGS]; MOST_STRINGS];
    for i in 0..n {
        for j in i..n {
            let c = p.common[(place[j] - place[i]) as usize];
            table[i][j] = c;
            table[j][i] = (c.0, -c.1);
        }
    }
    for low in -reach..=reach - top {
        for (z, at) in z.iter_mut().zip(&place[..n]) {
            *z = p.places[(low + at + PLACES) as usize];
        }
        let (sum, loud) = explained(&z[..n], |i, j| table[i][j]);
        if sum > best.0 {
            best = (sum, loud, low);
        }
    }
    best
}

/// What one string leaves unexplained whose pin is turned while it rings: its pitch moves, and takes every partial along. Strings
/// that beat push each partial about at a time of its own. A single partial can't tell the two apart.
fn moving(partials: &[Heard]) -> f64 {
    if partials.len() < FEWEST_MOVING {
        return 1.0;
    }
    let longest = partials.iter().map(|p| p.y.len()).max().unwrap_or(0);
    let (mut path, mut now) = (Vec::with_capacity(longest), 0.0);
    for i in 0..longest {
        path.push(now);
        // cents a step over some steps around this one
        let (mut sum, mut all) = (0.0, 1e-30);
        for p in partials {
            let steps = i.saturating_sub(AROUND)..(i + AROUND).min(p.y.len().saturating_sub(1));
            let r = steps.fold((0.0, 0.0), |r, j| {
                let turn = times(p.y[j + 1], (p.y[j].0, -p.y[j].1));
                (r.0 + turn.0, r.1 + turn.1)
            });
            let (much, cent) = (size(r) * p.weight, 2.0 * PI * p.cent * EVERY);
            sum += much * cent * r.1.atan2(r.0);
            all += much * cent * cent;
        }
        now += sum / all;
    }
    let weight: f64 = partials.iter().map(|p| p.weight).sum();
    // each partial lies a little off where the others say, all the time
    let explained = |p: &Heard| {
        let still: Vec<Complex> = p.y.iter().zip(&path).map(|(v, along)| times(*v, turn(-2.0 * PI * along * p.cent * EVERY))).collect();
        let step = |cents: f64| turn(-2.0 * PI * cents * p.cent * EVERY);
        (-NEARBY..=NEARBY)
            .map(|i| {
                let (step, mut now, mut sum) = (step(f64::from(i) * COARSE), (1.0, 0.0), (0.0, 0.0));
                for (v, w) in still.iter().zip(&p.window) {
                    let part = times(*v, now);
                    sum = (sum.0 + w * w * part.0, sum.1 + w * w * part.1);
                    now = times(now, step);
                }
                sum.0 * sum.0 + sum.1 * sum.1
            })
            .fold(0.0, f64::max)
    };
    1.0 - partials.iter().map(|p| p.weight * explained(p)).sum::<f64>() / weight
}

/// The pitches that explain all the partials together: strings some cents apart are as many cents apart at each of them.
fn pitches(partials: &[Heard], own: usize) -> ([StringPitch; MOST_STRINGS], usize, bool) {
    let mut found = [StringPitch::default(); MOST_STRINGS];
    let weight: f64 = partials.iter().map(|p| p.weight).sum();
    if partials.is_empty() {
        return (found, 0, false);
    }
    let left = |gaps: &[i32]| -> f64 { 1.0 - partials.iter().map(|p| p.weight * best_place(p, gaps).0).sum::<f64>() / weight };
    let one = left(&[]);
    let near = (AS_ONE / COARSE).round() as i32;
    let far = PLACES;
    let two = (near..=far).map(|g| (left(&[g]), vec![g])).fold((2.0, vec![]), |a, b| if b.0 < a.0 { b } else { a });
    let mut three = (2.0, vec![]);
    if let [g] = two.1[..] {
        for other in (near - far..=far).filter(|o| o.abs() >= near && (o - g).abs() >= near) {
            let mut all = [0, g, other];
            all.sort_unstable();
            if all[2] - all[0] <= far {
                let gaps = vec![all[1] - all[0], all[2] - all[0]];
                let rest = left(&gaps);
                if rest < three.0 {
                    three = (rest, gaps);
                }
            }
        }
    }
    let turned = moving(partials) < TURNED * two.0;
    let clear = |gaps: &[i32]| gaps.iter().zip(std::iter::once(&0).chain(gaps)).all(|(g, below)| f64::from(g - below) * COARSE >= CLEARLY);
    let gaps = if turned {
        vec![]
    } else if three.0 < THIRD * two.0 && three.0 < SECOND_LEAVES * one && clear(&three.1) {
        three.1
    } else if two.0 < SECOND_LEAVES * one && clear(&two.1) {
        two.1
    } else {
        vec![]
    };
    let count = gaps.len() + 1;
    let mut loud = [0.0; MOST_STRINGS];
    for p in partials {
        let best = best_place(p, &gaps);
        for (sum, a) in loud.iter_mut().zip(best.1) {
            *sum += p.weight * a;
        }
    }
    let all: f64 = loud.iter().sum::<f64>() + 1e-30;
    let low = best_place(&partials[own], &gaps).2;
    for (i, out) in found[..count].iter_mut().enumerate() {
        let above = if i == 0 { 0 } else { gaps[i - 1] };
        *out = StringPitch { cents: f64::from(low + above) * COARSE, share: loud[i] / all };
    }
    (found, count, turned && one > STEADY)
}
