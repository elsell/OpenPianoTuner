import Tuning.Raise
import Tuning.Use

/-! # Widths of intervals, and the size of the numbers every curve is made of -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-- Width of an interval in cents from beatless, positive when wide: partial i of key n against partial j of key m, on strings of
inharmonicity b tuned to x. By `width_eq` this is the real thing for ideal stiff strings. -/
def widthR (b : Array U64 88#usize) (x : ℕ → ℝ) (n m i j : ℕ) : ℝ :=
  x m - x n + 100 * ((m : ℝ) - n) + pOff (bA b m) ((j : ℝ) ^ 2) - pOff (bA b n) ((i : ℝ) ^ 2) - centsR i j

/-- Key n's place on a curve in cents, as a real number. -/
def cen (x : Array I64 88#usize) (n : ℕ) : ℝ := (ent x n : ℝ) / 2 ^ 32

theorem InRange.wide {x : Array I64 88#usize} (h : InRange x) : ∀ n < 88, |ent x n| ≤ 2 ^ 54 := fun n hn => (h n hn).trans (by norm_num)

theorem set_ent' {x a : Array I64 88#usize} {i : Usize} {v : I64} (h : a = x.set i v) (hi : i.val < 88) (n : ℕ) :
    ent a n = if n = i.val then v.val else ent x n := by rw [h]; exact set_ent x i v hi n

theorem pOff_le (b : U64) (hb : b.val ≤ 2 ^ 48) {k : ℝ} (hk0 : 0 ≤ k) (hk : k ≤ 4096) : pOff (bR b) k ≤ 7800 := by
  have hB0 : 0 ≤ bR b := by unfold bR; positivity
  have hB1 : bR b ≤ 1 := by unfold bR; rw [div_le_one (by positivity)]; exact_mod_cast hb
  unfold pOff
  have h1 : Real.logb 2 (1 + k * bR b) ≤ Real.logb 2 ((2 : ℝ) ^ 13) := by
    apply Real.logb_le_logb_of_le (by norm_num) (by positivity)
    nlinarith [mul_nonneg hk0 hB0]
  rw [Real.logb_pow] at h1; norm_num at h1; linarith

/-- `interval_width` on a curve within an octave of equal temperament: right to 3.7 units, and small enough to add up. -/
theorem interval_width_range (x : Array I64 88#usize) (b : Array U64 88#usize) (n m : Usize) (i j : U64) (hb : Fine b)
    (hx : InRange x) (hn : n.val < 88) (hm : m.val < 88) (hi : 1 ≤ i.val ∧ i.val ≤ 64) (hj : 1 ≤ j.val ∧ j.val ≤ 64) :
    curve.interval_width x b n m i j ⦃ (r : I64) => |r.val| < 2 ^ 47 ∧ |(r.val : ℝ) - widthR b (cen x) n.val m.val i.val j.val * 2 ^ 32| < 3.7 ⦄ := by
  apply WP.spec_mono (interval_width_spec x b n m i j hb hx.wide hn hm hi hj)
  intro r hr
  have e : ((ent x m.val : ℝ) - ent x n.val + (100 * ((m.val : ℝ) - n.val) + pOff (bA b m.val) (j.val ^ 2)
        - pOff (bA b n.val) (i.val ^ 2) - centsR i.val j.val) * 2 ^ 32) = widthR b (cen x) n.val m.val i.val j.val * 2 ^ 32 := by
    unfold widthR cen; field_simp; ring
  rw [e] at hr
  refine ⟨?_, hr⟩
  have hsq : ∀ k : U64, 1 ≤ k.val ∧ k.val ≤ 64 → (0 : ℝ) ≤ (k.val : ℝ) ^ 2 ∧ (k.val : ℝ) ^ 2 ≤ 4096 := by
    intro k hk
    have : (k.val : ℝ) ≤ 64 := by exact_mod_cast hk.2
    refine ⟨by positivity, by nlinarith [(Nat.cast_nonneg k.val : (0 : ℝ) ≤ k.val)]⟩
  have p1 := pOff_le (b.val[m.val]!) (hb _ hm) (hsq j hj).1 (hsq j hj).2
  have p2 := pOff_le (b.val[n.val]!) (hb _ hn) (hsq i hi).1 (hsq i hi).2
  have p3 : 0 ≤ pOff (bA b m.val) (j.val ^ 2) := pOff_nonneg (bA_nonneg _ _) (hsq j hj).1
  have p4 : 0 ≤ pOff (bA b n.val) (i.val ^ 2) := pOff_nonneg (bA_nonneg _ _) (hsq i hi).1
  have c1 : |centsR i.val j.val| ≤ 7200 := by
    have hi0 : (1 : ℝ) ≤ i.val := by exact_mod_cast hi.1
    have hj0 : (1 : ℝ) ≤ j.val := by exact_mod_cast hj.1
    have l : ∀ k : U64, 1 ≤ k.val ∧ k.val ≤ 64 → 0 ≤ Real.logb 2 k.val ∧ Real.logb 2 k.val ≤ 6 := by
      intro k hk
      have h1 : (1 : ℝ) ≤ k.val := by exact_mod_cast hk.1
      have h2 : (k.val : ℝ) ≤ 2 ^ 6 := by norm_num; exact_mod_cast hk.2
      refine ⟨Real.logb_nonneg (by norm_num) h1, ?_⟩
      calc _ ≤ Real.logb 2 ((2 : ℝ) ^ 6) := Real.logb_le_logb_of_le (by norm_num) (by linarith) h2
        _ = 6 := by rw [Real.logb_pow]; norm_num
    unfold centsR
    rw [Real.logb_div (by linarith) (by linarith), abs_le]
    constructor <;> linarith [(l i hi).1, (l i hi).2, (l j hj).1, (l j hj).2]
  have x1 := hx _ hn
  have x2 := hx _ hm
  have x1' : |cen x n.val| ≤ 1200 := by
    unfold cen; rw [abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_le_iff₀ (by positivity)]; exact_mod_cast x1
  have x2' : |cen x m.val| ≤ 1200 := by
    unfold cen; rw [abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_le_iff₀ (by positivity)]; exact_mod_cast x2
  have hnR : (n.val : ℝ) ≤ 87 := by exact_mod_cast Nat.le_of_lt_succ hn
  have hmR : (m.val : ℝ) ≤ 87 := by exact_mod_cast Nat.le_of_lt_succ hm
  have hn0 : (0 : ℝ) ≤ n.val := Nat.cast_nonneg _
  have hm0 : (0 : ℝ) ≤ m.val := Nat.cast_nonneg _
  have hw : |widthR b (cen x) n.val m.val i.val j.val| ≤ 26200 := by
    unfold widthR bA at *
    rw [abs_le] at *
    constructor <;> linarith [x1'.1, x1'.2, x2'.1, x2'.2, c1.1, c1.2]
  have : |(r.val : ℝ)| < 2 ^ 47 := by
    rw [abs_lt] at hr ⊢; rw [abs_le] at hw
    constructor <;> nlinarith [hr.1, hr.2, hw.1, hw.2]
  exact_mod_cast this

end

end Tuning
