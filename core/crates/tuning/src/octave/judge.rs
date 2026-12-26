//! Tells an octave from a single note.

use super::stumps::STUMPS;

/// Octaves score at least this; one in a thousand of the single notes and noises it was trained on did.
pub(super) const BAR: f64 = 0.7792;

/// What the judge looks at, in the order it was trained with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Features {
    /// Partials in the upper note's series, and in the mirror image that serves as a control.
    pub used: f64,
    pub mirrored: f64,
    /// How far the lower note's even partials stand above its odd ones, in dB.
    pub boost: f64,
    /// Mean of the upper partials: dB above the noise, and against the lower partials beside them.
    pub upper_snr: f64,
    pub upper_level: f64,
    /// Width of the octave in cents, without its sign.
    pub width: f64,
    /// Log of the upper note's stiffness against what is usual there, and against the lower note's.
    pub stiffness_usual: f64,
    pub stiffness_lower: f64,
    /// Scatter of the upper partials in cents.
    pub scatter: f64,
    /// Odd partials of the lower note: how many, how clear, how loud against the even ones, how complete, and the first.
    pub odd: f64,
    pub odd_snr: f64,
    pub odd_level: f64,
    pub odd_share: f64,
    pub odd_first: f64,
    /// The key heard was taken for the upper note.
    pub is_down: bool,
    /// Spread of the lower note's own strings in cents.
    pub string_spread: f64,
    /// Places where an upper partial could show, and places where any separate peak did.
    pub places: f64,
    pub peaks: f64,
    pub key: f64,
    /// Odd partials with a side peak like the upper note's, out of those looked at.
    pub side: f64,
    pub side_of: f64,
}

impl Features {
    fn list(&self) -> [f64; 24] {
        let share = |v: f64, of: f64| if of > 0.0 { v / of } else { 0.0 };
        [
            self.used,
            self.mirrored,
            self.used - self.mirrored,
            self.boost,
            self.upper_snr,
            self.upper_level,
            self.width,
            self.stiffness_usual,
            self.scatter,
            self.odd,
            self.odd_snr,
            f64::from(self.is_down),
            self.odd_level,
            self.string_spread,
            self.places,
            share(self.used, self.places),
            share(self.mirrored, self.places),
            self.key,
            self.peaks,
            self.side,
            share(self.side, self.side_of),
            self.stiffness_lower,
            self.odd_share,
            self.odd_first,
        ]
    }

    /// Probability of an octave, 0 to 1.
    pub fn score(&self) -> f64 {
        if !(self.used >= 2.0 && self.width < 15.0) {
            return 0.0;
        }
        let list = self.list();
        let z: f64 = STUMPS
            .iter()
            .map(|(feature, bar, low, high)| if list[*feature] <= *bar { low } else { high })
            .sum();
        1.0 / (1.0 + (-z).exp())
    }
}
