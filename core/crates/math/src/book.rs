//! What the curve "Reblitz's octaves" asks for. It follows the octave advice in the tuning chapter of Arthur A. Reblitz, Piano Servicing,
//! Tuning, and Rebuilding, third edition. What stands here is in our own words, and the author had no part in it. The book speaks to the
//! ear, so how much each interval counts, and which partials to go by below F#2, is our reading. `fit::best_fit` checks the curve.
//! Lean: `book_recipe`.
//!
//! - F3 to A4: the octaves are still as 4:2 octaves, and next to nothing may bend them.
//! - C3 to E3 and A#4 to E5, and F#2 to B2 in the same way: a key's octave, fourth and fifth sound alike.
//! - F5 to B6: a key's octave, double octave and twelfth sound alike.
//! - C7 up: the purest 2:1 octaves there are.
//! - F2 down: octave, double octave and twelfth again, by the higher partials that are heard there.
//!
//! Where three intervals should sound alike, the octave, fourth or double octave comes out a little wide and the fifth or twelfth a little
//! narrow. The narrow one counts as much as the two wide ones together, which brings all three closest to the same sound.

/// The intervals: semitones, partial of the lower key, partial of the upper. Each aims for no beats.
pub const BOOK_INTERVALS: [[u64; 3]; 9] = [
    [12, 2, 1],
    [12, 4, 2],
    [12, 6, 3],
    [19, 3, 1],
    [19, 6, 2],
    [24, 4, 1],
    [24, 8, 2],
    [7, 3, 2],
    [5, 4, 3],
];

/// How much each interval above a key counts, in three-millionths. The sections are those of the lower key, so the octave up to F5
/// stands at F4.
pub const BOOK_WEIGHTS: [[i64; 9]; 12] = [
    [0, 0, 25_000, 0, 50_000, 0, 25_000, 0, 0], // A0 to F2
    [0, 100_000, 0, 0, 0, 0, 0, 200_000, 100_000], // F#2 to B2
    [0, 200_000, 0, 0, 0, 0, 0, 400_000, 200_000], // C3 to E3
    [0, 3_000_000, 0, 0, 0, 100_000, 0, 200_000, 100_000], // F3 to A3
    [0, 200_000, 0, 200_000, 0, 100_000, 0, 200_000, 100_000], // A#3 to D4
    [0, 200_000, 0, 200_000, 0, 100_000, 0, 400_000, 100_000], // D#4 to E4
    [100_000, 0, 0, 200_000, 0, 100_000, 0, 400_000, 200_000], // F4 to A4
    [100_000, 0, 0, 200_000, 0, 100_000, 0, 0, 200_000], // A#4 to B4
    [100_000, 0, 0, 200_000, 0, 0, 0, 0, 0], // C5 to E5
    [100_000, 0, 0, 0, 0, 0, 0, 0, 0], // F5 to B5
    [3_000_000, 0, 0, 0, 0, 0, 0, 0, 0], // C6 to C7
    [0, 0, 0, 0, 0, 0, 0, 0, 0], // C#7 to C8
];

/// The section key n is in.
pub fn section(n: usize) -> usize {
    if n < 21 {
        0
    } else if n < 27 {
        1
    } else if n < 32 {
        2
    } else if n < 37 {
        3
    } else if n < 42 {
        4
    } else if n < 44 {
        5
    } else if n < 49 {
        6
    } else if n < 51 {
        7
    } else if n < 56 {
        8
    } else if n < 63 {
        9
    } else if n < 76 {
        10
    } else {
        11
    }
}
