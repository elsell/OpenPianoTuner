//! Piano keys and the per-key tuning tables the engine reads.

use crate::math::ratio;

/// Number of keys on the piano.
pub const KEY_COUNT: usize = 88;

const NAMES: [&str; 12] = [
    "A", "A♯", "B", "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯",
];

/// A piano key, 1 (A0) to 88 (C8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(u8);

impl Key {
    /// The A the reference pitch is given for (A4).
    pub const A4: Key = Key(49);

    /// The key with this number, if it is on the keyboard.
    pub fn new(number: i32) -> Option<Key> {
        (1..=KEY_COUNT as i32)
            .contains(&number)
            .then_some(Key(number as u8))
    }

    /// All 88 keys, lowest first.
    pub fn all() -> impl Iterator<Item = Key> {
        (1..=KEY_COUNT as u8).map(Key)
    }

    /// 1 to 88.
    pub fn number(self) -> i32 {
        i32::from(self.0)
    }

    /// Position in a per-key table, 0 to 87.
    pub fn index(self) -> usize {
        usize::from(self.0) - 1
    }

    /// Note name with octave, such as `C♯4`.
    pub fn name(self) -> String {
        format!("{}{}", NAMES[self.index() % 12], (self.number() + 8) / 12)
    }

    /// The key whose equal-tempered pitch is nearest to `frequency`.
    pub fn nearest(frequency: f64, a4: f64) -> Option<Key> {
        let n = crate::math::round(49.0 + 12.0 * (frequency / a4).log2());
        if n.is_finite() {
            Key::new(n as i32)
        } else {
            None
        }
    }

    /// The partial a reading is reported on: phone microphones are weak in the low bass.
    pub(crate) fn reported_partial(self) -> usize {
        match self.0 {
            28.. => 1,
            16.. => 2,
            _ => 4,
        }
    }

    /// The partial actually read for the pitch. C3 to D♯4 read the 2nd, whose unison is far steadier than the weak,
    /// deeply beating fundamental.
    pub(crate) fn read_partial(self) -> usize {
        match self.0 {
            40.. => 1,
            16.. => 2,
            _ => 4,
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

/// What a reading's cents are measured against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CentsReference {
    /// The reported partial against the same multiple of the target: the convention of fixed stretch tables.
    #[default]
    ReportedPartial,
    /// The string's nominal fundamental (partial k at `k f sqrt(1 + B k^2)`) against the target: for a curve computed
    /// from the piano's measured inharmonicity.
    NominalFundamental,
}

/// Where every key should be. Filled in by the tuning crate; the engine computes no curve of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    /// Reference pitch of A4 in Hz.
    pub a4: f64,
    /// Offset of each key from equal temperament in cents.
    pub stretch_cents: [f64; KEY_COUNT],
    /// Measured inharmonicity B of each key, where known.
    pub inharmonicity: [Option<f64>; KEY_COUNT],
    /// How cents are counted.
    pub reference: CentsReference,
}

impl Tuning {
    /// Equal temperament with no stretch and no measured inharmonicity.
    pub fn equal(a4: f64) -> Tuning {
        Tuning {
            a4,
            stretch_cents: [0.0; KEY_COUNT],
            inharmonicity: [None; KEY_COUNT],
            reference: CentsReference::default(),
        }
    }

    /// Target frequency of a key in Hz.
    pub fn target(&self, key: Key) -> f64 {
        self.a4
            * ((f64::from(key.number()) - 49.0) / 12.0).exp2()
            * ratio(self.stretch_cents[key.index()])
    }

    /// Measured inharmonicity of a key, or a typical value.
    pub(crate) fn inharmonicity_or_typical(&self, key: Key) -> f64 {
        self.inharmonicity[key.index()]
            .unwrap_or_else(|| typical_inharmonicity(f64::from(key.number())))
    }
}

/// Inharmonicity to assume for a string nobody has measured, by key number.
pub fn typical_inharmonicity(number: f64) -> f64 {
    if number < 20.0 {
        0.0002
    } else {
        0.00015 * 10f64.powf((number - 20.0) / 40.0)
    }
}

/// Frequency of partial `k` as a multiple of the nominal fundamental, for a string of inharmonicity `b`.
pub(crate) fn partial_ratio(k: f64, b: f64) -> f64 {
    k * (1.0 + b * k * k).sqrt()
}
