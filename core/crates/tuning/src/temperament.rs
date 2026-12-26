//! Temperaments: how far each note name sits from equal.

use opentuner_dsp::Key;
use opentuner_math as proven;

use crate::choice::choices;
use crate::math::steps;

choices! {
    /// A temperament. The A's never move, so octaves keep their width.
    Temperament {
        /// Twelve equal fifths.
        Equal: "equal", "Equal", "The modern standard",
            "Every key sounds the same. Use this unless someone asks for something else.";
        /// Nearly equal.
        Koval13: "koval13", "Koval 1.3", "Ron Koval, 2000s",
            "Very close to equal. The plain keys are slightly calmer; most players won't notice.";
        /// Victorian.
        Moore: "moore", "Moore", "Victorian",
            "Close to equal, with a little more warmth in the plain keys and a little more edge in the far ones.";
        /// Equal beating Victorian temperament.
        Ebvt3: "ebvt", "EBVT III", "Bill Bremmer",
            "A mild Victorian colour: thirds are calmer around C and busier around F♯, and every key can be played.";
        /// Victorian style.
        Coleman11: "coleman11", "Coleman 11", "Jim Coleman, 1999",
            "A mild modern temperament. Plain keys sound sweeter, and every key can still be played.";
        /// From Ellis's measurements.
        Broadwood: "broadwood", "Broadwood's Best", "Victorian, measured by Ellis",
            "How a leading London tuner set pianos in the 1880s: clearly warmer in the plain keys.";
        /// Well temperament.
        Young1: "young1", "Young no. 1", "Thomas Young, 1799",
            "Plain keys are calm and keys with many sharps or flats are bright. Suits music from around 1800.";
        /// Well temperament.
        Young2: "young2", "Young no. 2", "Thomas Young, 1799",
            "Six narrower fifths and six pure ones. A clear change of colour from key to key, with every key playable.";
        /// Well temperament.
        Vallotti: "vallotti", "Vallotti", "18th century",
            "The usual choice for Baroque music that has to work in every key: calm around F and C, bright in the far keys.";
        /// Well temperament.
        Kirnberger3: "kirnberger3", "Kirnberger III", "1779",
            "C to E is a pure third, and the far keys are strong. For Bach's time and music in few sharps or flats.";
        /// Well temperament.
        Werckmeister3: "werck3", "Werckmeister III", "1691",
            "An early well temperament with strong contrast between keys. Plain keys are calm and the far ones are harsh.";
        /// E♭ to G♯.
        QuarterCommaMeantone: "mean4", "Quarter-comma meantone", "E♭ to G♯",
            "Eight pure thirds, and keys with many sharps or flats that can't be used. For Renaissance and early Baroque music.";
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
