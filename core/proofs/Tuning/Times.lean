import Tuning.Basic

/-! # Products without the overflow check
`times` skips the check for overflow, because it is slow in a browser. It is right as long as the product fits, and every use of it is
proven to stay within that. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

namespace Tuning

/-- `times` is the product, when that is below 2^64. -/
@[step]
theorem times_spec (a b : U64) (h : a.val * b.val < 2 ^ 64) : logs.times a b ⦃ (r : U64) => r.val = a.val * b.val ⦄ := by
  unfold logs.times
  simp only [WP.spec_ok, core.num.U64.wrapping_mul_val_eq]
  apply Nat.mod_eq_of_lt
  have e : UScalar.size .U64 = 2 ^ 64 := by simp [U64.size, U64.numBits]
  rw [e]; exact h

end Tuning
