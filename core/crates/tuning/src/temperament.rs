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
            "Every key sounds alike, as players expect. Use it unless someone asks for another. Experts date its start on pianos anywhere from about 1835 to after 1900.";
        /// Nearly equal.
        Koval13: "koval13", "Koval 1.3", "Ron Koval, 2014",
            "Modern, by Ron Koval. It stays within 1.3 cents of equal, so most players won't notice that plain keys such as C and G are slightly calmer.";
        /// Victorian.
        Moore: "moore", "Moore", "Moore and Moore, London, 1885",
            "How a tuner at Moore and Moore in London left a piano in 1885. Plain keys are a little warmer, and far ones have a little more edge.";
        /// Equal beating Victorian temperament.
        Ebvt3: "ebvt", "EBVT III", "Bill Bremmer",
            "Modern, by Bill Bremmer, in the Victorian style. Thirds are calmer around C and busier around F♯. For players who like to hear keys differ.";
        /// Victorian style.
        Coleman11: "coleman11", "Coleman 11", "Jim Coleman, late 1990s",
            "Modern, by Jim Coleman, close to how Broadwood tuned in 1885. Plain keys sound sweeter, and every key can be played. Recorded with Grieg.";
        /// From Ellis's measurements.
        Broadwood: "broadwood", "Broadwood's Best", "Broadwood, London, 1885",
            "How one of Broadwood's best tuners in London left a piano in 1885. They called it equal, yet plain keys came out warmer than far ones.";
        /// Well temperament.
        Young1: "young1", "Young no. 1", "Thomas Young, 1799",
            "Plain keys are calm, and keys with many sharps or flats are bright. Proposed by Thomas Young in 1799. It never caught on then, but has been recorded with Beethoven.";
        /// Well temperament.
        Young2: "young2", "Young no. 2", "Thomas Young, 1799",
            "Young's simpler version, almost the same as Vallotti. The colour changes clearly from key to key, and every key can be played.";
        /// Well temperament.
        Vallotti: "vallotti", "Vallotti", "Francesco Antonio Vallotti, by 1728",
            "Calm around F and C, bright in the far keys, and every key can be played. Common for Baroque music today, though few seem to have used it back then.";
        /// Well temperament.
        Kirnberger3: "kirnberger3", "Kirnberger III", "Johann Philipp Kirnberger, late 1700s",
            "C to E is a pure third, and the far keys are strong. For music in few sharps or flats. Kirnberger studied with Bach, which doesn't show that Bach used it.";
        /// Well temperament.
        Werckmeister3: "werck3", "Werckmeister III", "Andreas Werckmeister, 1691",
            "Plain keys are calm and far ones are harsh. Published in 1691 for organs, and used today for Bach and the generation before him.";
        /// E♭ to G♯.
        QuarterCommaMeantone: "mean4", "Quarter-comma meantone", "Pietro Aron, 1523",
            "Eight pure thirds, but keys such as F♯ and C♯ major can't be used. For Renaissance and early Baroque music. English organs kept it into the 1800s.";
    }
}

impl Temperament {
    /// The years of the music it suits, which isn't when it was made. `None` for modern ones, which have no period of their own.
    pub fn music(self) -> Option<&'static str> {
        match self {
            Temperament::Equal => Some("any, and nearly all since 1900"),
            Temperament::Koval13 | Temperament::Ebvt3 | Temperament::Coleman11 => None,
            Temperament::Moore | Temperament::Broadwood => Some("about 1850 to 1900"),
            Temperament::Young1 => Some("about 1780 to 1830"),
            Temperament::Young2 => Some("about 1700 to 1830"),
            Temperament::Vallotti => Some("about 1700 to 1800"),
            Temperament::Kirnberger3 => Some("about 1750 to 1800"),
            Temperament::Werckmeister3 => Some("about 1690 to 1750"),
            Temperament::QuarterCommaMeantone => Some("about 1500 to 1700"),
        }
    }

    /// Cents a key moves from equal temperament.
    pub fn offset(self, key: Key) -> f64 {
        // ids of the proven table run in the same order as this list
        let moved = proven::curve::temper(&[0; proven::KEYS], self as usize);
        steps::from_cents(moved[key.index()])
    }
}
