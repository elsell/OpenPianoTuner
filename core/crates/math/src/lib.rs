//! Open Piano Tuner's tuning maths.
//!
//! Everything here is whole-number arithmetic: no floating point, no unsafe code, no allocation. That is what lets the
//! proofs in `../proofs` speak about this very code: Aeneas translates it to Lean, and the theorems are about the result.
//! It also means a phone, a tablet and a browser give exactly the same numbers.
//!
//! Units
//! - cents: `i64`, 2^32 to the cent (`CENT`)
//! - frequency: `u64`, 2^32 to the hertz
//! - inharmonicity B: `u64`, 2^48 is B = 1 (`B_ONE`)
//! - keys: index 0 (A0) to 87 (C8), so A4 is 48
//!
//! What each function promises is in its comment and proven in Lean under the name given there.
#![no_std]
#![forbid(unsafe_code)]

pub mod anchors;
pub mod book;
pub mod curve;
pub mod fit;
pub mod logs;
pub mod mix;
pub mod octaves;
pub mod order;
pub mod pile;
pub mod raise;
pub mod rough;
pub mod smooth;
pub mod tables;
pub mod targets;

pub const KEYS: usize = 88;
pub const A4: usize = 48;
/// One cent.
pub const CENT: i64 = 4_294_967_296;
/// B = 1.
pub const B_ONE: u64 = 281_474_976_710_656;
