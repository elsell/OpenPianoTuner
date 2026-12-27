//! Temperaments: how far each note name sits from equal.

use openpianotuner_dsp::Key;
use openpianotuner_math as proven;

use crate::choice::choices;
use crate::math::steps;

// words-ok below: whose idea each is, for whoever reads the code
choices! {
    /// A temperament. The A's never move, so octaves keep their width.
    Temperament {
        /// Twelve equal fifths.
        Equal: "equal", "The modern standard";
        /// Nearly equal.
        Koval13: "koval13", "Ron Koval, 2014";
        /// Victorian.
        Moore: "moore", "Moore and Moore, London, 1885";
        /// Equal beating Victorian temperament.
        Ebvt3: "ebvt", "Bill Bremmer";
        /// Victorian style.
        Coleman11: "coleman11", "Jim Coleman, late 1990s";
        /// From Ellis's measurements.
        Broadwood: "broadwood", "Broadwood, London, 1885";
        /// Well temperament.
        Young1: "young1", "Thomas Young, 1799";
        /// Well temperament.
        Young2: "young2", "Thomas Young, 1799";
        /// Well temperament.
        Vallotti: "vallotti", "Francesco Antonio Vallotti, by 1728";
        /// Well temperament.
        Kirnberger3: "kirnberger3", "Johann Philipp Kirnberger, late 1700s";
        /// Well temperament.
        Werckmeister3: "werck3", "Andreas Werckmeister, 1691";
        /// E♭ to G♯.
        QuarterCommaMeantone: "mean4", "Pietro Aron, 1523";
    }
}

impl Temperament {
    /// Cents a key moves from equal temperament.
    pub fn offset(self, key: Key) -> f64 {
        // ids of the proven table run in the same order as this list
        let moved = proven::curve::temper(&[0; proven::KEYS], self as usize);
        steps::from_cents(moved[key.index()])
    }
}
