//! Tuning orders. The three temperament orders are the tables in `tables.rs`; these two are formulas.

/// Step i (0 to 87) of "A0 up to C8": the key, 1 to 88.
pub fn up(i: usize) -> usize {
    i + 1
}

/// Step i (0 to 87) of "tenor up, then bass down" on a piano whose lowest plain string is mb (1 to 88): the key, 1 to 88.
/// Lean: `tenor_perm`.
pub fn tenor(i: usize, mb: usize) -> usize {
    if i < 89 - mb {
        mb + i
    } else {
        88 - i
    }
}
