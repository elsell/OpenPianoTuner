import OpenpianotunerMath
import Mathlib

/-! # Shared small facts: casts that fit, and whole-number division. -/

open Aeneas Aeneas.Std Result

namespace Tuning

@[step] theorem cast_uu {s : UScalarTy} (t : UScalarTy) (x : UScalar s) (h : x.val ≤ UScalar.max t) :
    lift (UScalar.cast t x) ⦃ y => y.val = x.val ⦄ := UScalar.cast_inBounds_spec t x h
@[step] theorem cast_ui {s : UScalarTy} (t : IScalarTy) (x : UScalar s) (h : x.val ≤ IScalar.max t) :
    lift (UScalar.hcast t x) ⦃ y => y.val = x.val ⦄ := UScalar.hcast_inBounds_spec t x h
@[step] theorem cast_iu {s : IScalarTy} (t : UScalarTy) (x : IScalar s) (h : 0 ≤ x.val ∧ x.val ≤ UScalar.max t) :
    lift (IScalar.hcast t x) ⦃ y => y.val = x.val ⦄ := IScalar.hcast_inBounds_spec t x h

/-- Whole-number division that cuts towards zero is less than one off. -/
theorem tdiv_real (a : ℤ) {d : ℤ} (hd : 0 < d) : |((a.tdiv d : ℤ) : ℝ) - (a : ℝ) / d| < 1 := by
  have h1 : d * a.tdiv d + a.tmod d = a := Int.mul_tdiv_add_tmod a d
  have h2 : |a.tmod d| < d := by
    rcases le_total 0 a with h | h
    · rw [abs_of_nonneg (Int.tmod_nonneg d h)]; exact Int.tmod_lt_of_pos a hd
    · have h3 : (-a).tmod d < d := Int.tmod_lt_of_pos _ hd
      have h4 : 0 ≤ (-a).tmod d := Int.tmod_nonneg d (by omega)
      rw [Int.neg_tmod] at h3 h4
      rw [abs_lt]; constructor <;> omega
  have hdR : (0 : ℝ) < d := by exact_mod_cast hd
  have h1R : (d : ℝ) * (a.tdiv d : ℤ) + (a.tmod d : ℤ) = a := by exact_mod_cast h1
  have h2R : |((a.tmod d : ℤ) : ℝ)| < d := by exact_mod_cast h2
  have e : ((a.tdiv d : ℤ) : ℝ) - (a : ℝ) / d = -((a.tmod d : ℤ) : ℝ) / d := by
    field_simp; linarith
  rw [e, abs_div, abs_neg, abs_of_pos hdR, div_lt_one hdR]
  exact h2R

theorem tdiv_abs_lt {a d B : ℤ} (hd : 0 < d) (h : |a| ≤ d * (B - 1)) : |a.tdiv d| < B := by
  have h1 := tdiv_real a hd
  have hdR : (0 : ℝ) < d := by exact_mod_cast hd
  have h2 : |(a : ℝ)| ≤ d * (B - 1) := by exact_mod_cast h
  have h3 : |(a : ℝ) / d| ≤ B - 1 := by
    rw [abs_div, abs_of_pos hdR, div_le_iff₀ hdR]; linarith
  have h4 : |((a.tdiv d : ℤ) : ℝ)| < B := by
    rw [abs_lt] at h1 ⊢; rw [abs_le] at h3
    constructor <;> linarith [h1.1, h1.2, h3.1, h3.2]
  exact_mod_cast h4

end Tuning
