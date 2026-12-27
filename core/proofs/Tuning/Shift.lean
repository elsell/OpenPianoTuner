import Tuning.Logs

/-! # Moving a pitch by cents
`shift_cents` multiplies a frequency by 2^(cents / 1200), always a hair low and never by more than one part in 2^43 plus one unit
(2^-32 Hz). -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

theorem two_rpow_pos (x : ℝ) : (0 : ℝ) < 2 ^ x := Real.rpow_pos_of_pos (by norm_num) x

/-- One step of the power loop, in real numbers. Y is the exact value, y the kept one, k steps in. -/
theorem sqrt_step {y y' s : ℕ} {Y Y' e : ℝ} (hY' : 2 ^ 63 ≤ Y') (hsq : Y' * Y' = Y * s) (he0 : 0 ≤ e) (he1 : e ≤ 1)
    (h1 : (y : ℝ) ≤ Y) (h2 : Y * (1 - e) ≤ y) (g1 : y' * y' ≤ y * s) (g2 : y * s < (y' + 1) * (y' + 1)) :
    (y' : ℝ) ≤ Y' ∧ Y' * (1 - (e + 1 / 2 ^ 63)) ≤ y' := by
  have g1R : (y' : ℝ) * y' ≤ y * s := by exact_mod_cast g1
  have g2R : (y : ℝ) * s < (y' + 1) * (y' + 1) := by exact_mod_cast g2
  have hs : (0 : ℝ) ≤ s := Nat.cast_nonneg s
  have hy' : (0 : ℝ) ≤ y' := Nat.cast_nonneg y'
  have hYpos : 0 < Y' := lt_of_lt_of_le (by positivity) hY'
  constructor
  · have : (y' : ℝ) * y' ≤ Y' * Y' := by rw [hsq]; nlinarith
    exact abs_le_of_sq_le_sq' (by nlinarith) hYpos.le |>.2
  · have h3 : (Y' * (1 - e)) * (Y' * (1 - e)) < ((y' : ℝ) + 1) * (y' + 1) := by
      calc (Y' * (1 - e)) * (Y' * (1 - e)) = (Y' * Y') * ((1 - e) * (1 - e)) := by ring
        _ ≤ (Y' * Y') * (1 - e) := by
            apply mul_le_mul_of_nonneg_left _ (by positivity); nlinarith
        _ = Y * (1 - e) * s := by rw [hsq]; ring
        _ ≤ y * s := by gcongr
        _ < _ := g2R
    have h4 : Y' * (1 - e) < y' + 1 := by
      by_contra hcon
      push Not at hcon
      have : 0 ≤ (y' : ℝ) + 1 := by linarith
      nlinarith
    have h5 : 1 ≤ Y' * (1 / 2 ^ 63) := by
      rw [mul_one_div, le_div_iff₀ (by positivity)]; linarith
    have h6 : Y' * (1 - (e + 1 / 2 ^ 63)) = Y' * (1 - e) - Y' * (1 / 2 ^ 63) := by ring
    rw [h6]; linarith

theorem pow2_frac_loop_spec (t : ℕ) (y r : U64) (i : U32) (tau : ℝ) (hi : i.val ≤ 44) (hr : r.val < 2 ^ (44 - i.val))
    (ht : (t : ℝ) = (r.val + tau) * 2 ^ i.val) (h0 : 0 ≤ tau) (hy : 2 ^ 63 ≤ y.val)
    (h1 : (y.val : ℝ) ≤ 2 ^ 63 * (2 : ℝ) ^ tau)
    (h2 : 2 ^ 63 * (2 : ℝ) ^ tau * (1 - i.val * (1 / 2 ^ 63)) ≤ y.val) :
    logs.pow2_frac_loop y r i ⦃ (z : U64) =>
      2 ^ 63 ≤ z.val ∧ (z.val : ℝ) ≤ 2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44) ∧
      2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63)) ≤ z.val ⦄ := by
  unfold logs.pow2_frac_loop
  split
  · rename_i hlt
    have hi44 : i.val < 44 := by scalar_tac
    step as ⟨i1, hi1⟩
    apply WP.spec_bind (Pₘ := fun (s : U128) => s.val = 2 ^ (63 + r.val % 2))
    · split
      · rename_i h
        have : r.val % 2 = 1 := by scalar_tac
        simp [this]
      · rename_i h
        have : r.val % 2 = 0 := by scalar_tac
        simp [this]
    · intro s hs
      have hd : r.val % 2 ≤ 1 := by omega
      have hs2 : s.val ≤ 2 ^ 64 := by rw [hs]; exact Nat.pow_le_pow_right (by norm_num) (by omega)
      have hs3 : 2 ^ 63 ≤ s.val := by rw [hs]; exact Nat.pow_le_pow_right (by norm_num) (by omega)
      step as ⟨i2, hi2⟩
      have hmul : y.val * s.val < 2 ^ 128 := by
        have : y.val < 2 ^ 64 := by scalar_tac
        nlinarith
      step as ⟨i3, hi3⟩
      step as ⟨y1, g1, g2⟩
      step as ⟨r1, hr1⟩
      step as ⟨i4, hi4⟩
      rw [hi3, hi2] at g1 g2
      have hsR : (s.val : ℝ) = 2 ^ 63 * (2 : ℝ) ^ ((r.val % 2 : ℕ) : ℝ) := by
        rw [hs, Real.rpow_natCast, pow_add]; push_cast; ring
      set d : ℝ := ((r.val % 2 : ℕ) : ℝ) with hdd
      have hd0 : 0 ≤ d := Nat.cast_nonneg _
      have hsq : (2 ^ 63 * (2 : ℝ) ^ ((tau + d) / 2)) * (2 ^ 63 * (2 : ℝ) ^ ((tau + d) / 2)) =
          (2 ^ 63 * (2 : ℝ) ^ tau) * s.val := by
        rw [hsR]
        have : (2 : ℝ) ^ ((tau + d) / 2) * (2 : ℝ) ^ ((tau + d) / 2) = (2 : ℝ) ^ tau * (2 : ℝ) ^ d := by
          rw [← Real.rpow_add (by norm_num), ← Real.rpow_add (by norm_num)]; congr 1; ring
        linear_combination (2 ^ 63 * 2 ^ 63 : ℝ) * this
      have hY' : (2 : ℝ) ^ 63 ≤ 2 ^ 63 * (2 : ℝ) ^ ((tau + d) / 2) := by
        have : (1 : ℝ) ≤ (2 : ℝ) ^ ((tau + d) / 2) := Real.one_le_rpow (by norm_num) (by positivity)
        nlinarith
      have hiR : (i.val : ℝ) ≤ 44 := by exact_mod_cast hi
      obtain ⟨k1, k2⟩ := sqrt_step (e := i.val * (1 / 2 ^ 63)) hY' hsq (by positivity)
        (by rw [mul_one_div, div_le_one (by positivity)]; norm_num; linarith) h1 h2 g1 g2
      have hy1 : 2 ^ 63 ≤ y1.val := by
        by_contra hcon
        push Not at hcon
        have h63 : y1.val + 1 ≤ 2 ^ 63 := hcon
        have : (y1.val + 1) * (y1.val + 1) ≤ 2 ^ 63 * 2 ^ 63 := Nat.mul_le_mul h63 h63
        have h64 : 2 ^ 63 * 2 ^ 63 ≤ y.val * s.val := Nat.mul_le_mul hy hs3
        exact absurd (lt_of_lt_of_le g2 this) (not_lt.mpr h64)
      have hi5 : i4.val = i.val + 1 := hi4
      have hi4' : (i4.val : ℝ) = i.val + 1 := by
        rw [hi5]; exact Nat.cast_succ _
      have hrdiv : r.val = 2 * r1.val + r.val % 2 := by rw [hr1]; exact (Nat.div_add_mod r.val 2).symm
      apply pow2_frac_loop_spec t y1 r1 i4 ((tau + d) / 2) (by omega)
      · have e : 44 - i.val = (44 - i4.val) + 1 := by omega
        rw [e, pow_succ] at hr
        omega
      · have hrR : (r.val : ℝ) = 2 * r1.val + d := by rw [hdd]; exact_mod_cast hrdiv
        rw [ht, hrR, hi4, pow_succ]; ring
      · positivity
      · exact hy1
      · exact k1
      · rw [hi4']; convert k2 using 3; ring
  · rename_i hge
    have hi44 : i.val = 44 := by scalar_tac
    have hr0 : r.val = 0 := by rw [hi44] at hr; simpa using hr
    have e : (t : ℝ) / 2 ^ 44 = tau := by rw [ht, hr0, hi44]; field_simp; simp
    rw [hi44] at h2
    simp only [WP.spec_ok]
    rw [e]
    exact ⟨hy, h1, by exact_mod_cast h2⟩
termination_by 44 - i.val
decreasing_by omega

@[step]
theorem pow2_frac_spec (t : U64) (ht : t.val < 2 ^ 44) :
    logs.pow2_frac t ⦃ (z : U64) =>
      2 ^ 63 ≤ z.val ∧ (z.val : ℝ) ≤ 2 ^ 63 * (2 : ℝ) ^ ((t.val : ℝ) / 2 ^ 44) ∧
      2 ^ 63 * (2 : ℝ) ^ ((t.val : ℝ) / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63)) ≤ z.val ⦄ := by
  unfold logs.pow2_frac
  have hT : logs.TOP.val = 2 ^ 63 := by simp [global_simps]
  apply pow2_frac_loop_spec t.val _ t _ 0
  · simp
  · simpa using ht
  · simp
  · exact le_refl _
  · rw [hT]
  · rw [hT]; norm_num
  · rw [hT]; norm_num

theorem pow2_whole_loop_spec (n : U32) (d : U128) (i : U32) (hn : n.val ≤ 127) (hi : i.val ≤ n.val) (hd : d.val = 2 ^ i.val) :
    logs.pow2_whole_loop n d i ⦃ (r : U128) => r.val = 2 ^ n.val ⦄ := by
  unfold logs.pow2_whole_loop
  split
  · rename_i hlt
    have h1 : 2 ^ (i.val + 1) ≤ 2 ^ 127 := Nat.pow_le_pow_right (by norm_num) (by scalar_tac)
    have h2 : d.val * 2 = 2 ^ (i.val + 1) := by rw [hd, pow_succ]
    step as ⟨d1, hd1⟩
    step as ⟨i1, hi1⟩
    apply pow2_whole_loop_spec n d1 i1 hn (by scalar_tac)
    rw [hd1, hi1]; exact h2
  · rename_i hge
    have : i.val = n.val := by scalar_tac
    simp [hd, this]
termination_by n.val - i.val
decreasing_by scalar_tac

@[step]
theorem pow2_whole_spec (n : U32) (hn : n.val ≤ 127) : logs.pow2_whole n ⦃ (r : U128) => r.val = 2 ^ n.val ⦄ := by
  unfold logs.pow2_whole
  apply pow2_whole_loop_spec n _ _ hn <;> simp

theorem two_rpow_neg_ge {x : ℝ} (hx : 0 ≤ x) : 1 - x ≤ (2 : ℝ) ^ (-x) := by
  have h1 := Real.add_one_le_exp (Real.log 2 * -x)
  rw [Real.rpow_def_of_pos (by norm_num)]
  have h2 : Real.log 2 ≤ 1 := by have := Real.log_two_lt_d9; linarith
  nlinarith

/-- A frequency f moved by c cents. -/
def shiftR (f c : ℝ) : ℝ := f * 2 ^ (c / 1200)

theorem shift_core {f y w t u : ℕ} {k : ℝ} (hu : u = 2 ^ 44 * w + t) (hw : w ≤ 19)
    (h1 : (u : ℝ) ≤ (k + 10) * 2 ^ 44) (h2 : (k + 10) * 2 ^ 44 < u + 1)
    (y1 : (y : ℝ) ≤ 2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44))
    (y2 : 2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63)) ≤ y) :
    ((f * y / 2 ^ (73 - w) : ℕ) : ℝ) ≤ f * (2 : ℝ) ^ k ∧
    f * (2 : ℝ) ^ k * (1 - 1 / 2 ^ 43) - 1 < ((f * y / 2 ^ (73 - w) : ℕ) : ℝ) := by
  have hf0 : (0 : ℝ) ≤ f := Nat.cast_nonneg f
  set v : ℝ := (u : ℝ) / 2 ^ 44 with hv
  have hvw : v = w + (t : ℝ) / 2 ^ 44 := by rw [hv, hu]; push_cast; field_simp; norm_num; ring
  have hk1 : v - 10 ≤ k := by
    have : v ≤ k + 10 := by rw [hv, div_le_iff₀ (by positivity)]; exact h1
    linarith
  have hk2 : k < v - 10 + 1 / 2 ^ 44 := by
    have : k + 10 < (u + 1) / 2 ^ 44 := by rw [lt_div_iff₀ (by positivity)]; exact h2
    rw [add_div] at this; linarith
  -- the whole factor in front
  have e : (2 : ℝ) ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44) / 2 ^ (73 - w) = (2 : ℝ) ^ (v - 10) := by
    have h3 : (2 : ℝ) ^ (73 - w) = (2 : ℝ) ^ ((73 : ℝ) - w) := by
      rw [← Real.rpow_natCast]; congr 1
      rw [Nat.cast_sub (by omega)]; norm_num
    have h4 : (2 : ℝ) ^ 63 = (2 : ℝ) ^ (63 : ℝ) := by rw [← Real.rpow_natCast]; norm_num
    rw [h3, h4, ← Real.rpow_add (by norm_num), ← Real.rpow_sub (by norm_num), hvw]
    congr 1; ring
  have hD : (0 : ℝ) < 2 ^ (73 - w) := by positivity
  have hfl1 : ((f * y / 2 ^ (73 - w) : ℕ) : ℝ) ≤ (f : ℝ) * y / 2 ^ (73 - w) := by
    have := @Nat.cast_div_le ℝ _ _ _ (f * y) (2 ^ (73 - w))
    push_cast at this ⊢; exact this
  have hfl2 : (f : ℝ) * y / 2 ^ (73 - w) < ((f * y / 2 ^ (73 - w) : ℕ) : ℝ) + 1 := by
    have := Nat.lt_div_mul_add (a := f * y) (b := 2 ^ (73 - w)) (by positivity)
    rw [div_lt_iff₀ hD]
    have h3 : ((f * y : ℕ) : ℝ) < ((f * y / 2 ^ (73 - w) * 2 ^ (73 - w) + 2 ^ (73 - w) : ℕ) : ℝ) := by exact_mod_cast this
    push_cast at h3 ⊢
    linarith
  constructor
  · calc _ ≤ (f : ℝ) * y / 2 ^ (73 - w) := hfl1
      _ ≤ (f : ℝ) * (2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44)) / 2 ^ (73 - w) := by gcongr
      _ = f * (2 : ℝ) ^ (v - 10) := by rw [← e]; ring
      _ ≤ f * (2 : ℝ) ^ k := by gcongr; norm_num
  · have h5 : (2 : ℝ) ^ k * (1 - 1 / 2 ^ 44) ≤ (2 : ℝ) ^ (v - 10) := by
      calc (2 : ℝ) ^ k * (1 - 1 / 2 ^ 44) ≤ (2 : ℝ) ^ k * (2 : ℝ) ^ (-(1 / 2 ^ 44 : ℝ)) := by
            gcongr; exact two_rpow_neg_ge (by positivity)
        _ = (2 : ℝ) ^ (k + -(1 / 2 ^ 44)) := by rw [Real.rpow_add (by norm_num)]
        _ ≤ _ := by gcongr; norm_num; linarith
    have h6 : (f : ℝ) * (2 : ℝ) ^ (v - 10) * (1 - 44 * (1 / 2 ^ 63)) ≤ (f : ℝ) * y / 2 ^ (73 - w) := by
      calc _ = (f : ℝ) * (2 ^ 63 * (2 : ℝ) ^ ((t : ℝ) / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63))) / 2 ^ (73 - w) := by rw [← e]; ring
        _ ≤ _ := by gcongr
    have hP := two_rpow_pos k
    have h7 : (f : ℝ) * (2 : ℝ) ^ k * (1 - 1 / 2 ^ 43) ≤ (f : ℝ) * ((2 : ℝ) ^ k * (1 - 1 / 2 ^ 44)) * (1 - 44 * (1 / 2 ^ 63)) := by
      have : (0 : ℝ) ≤ f * (2 : ℝ) ^ k := by positivity
      have h8 : (1 - 1 / 2 ^ 43 : ℝ) ≤ (1 - 1 / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63)) := by norm_num
      calc _ ≤ (f : ℝ) * (2 : ℝ) ^ k * ((1 - 1 / 2 ^ 44) * (1 - 44 * (1 / 2 ^ 63))) := by gcongr
        _ = _ := by ring
    have h9 : (f : ℝ) * ((2 : ℝ) ^ k * (1 - 1 / 2 ^ 44)) * (1 - 44 * (1 / 2 ^ 63)) ≤ (f : ℝ) * (2 : ℝ) ^ (v - 10) * (1 - 44 * (1 / 2 ^ 63)) := by
      apply mul_le_mul_of_nonneg_right _ (by norm_num)
      gcongr
    linarith

/-- `shift_cents`: never high, and low by at most one part in 2^43 plus one unit of 2^-32 Hz. -/
@[step]
theorem shift_cents_spec (f : U64) (c : I64) (hf : f.val < 2 ^ 48) (hc : |c.val| < 12000 * 2 ^ 32) :
    logs.shift_cents f c ⦃ r => ∃ o : U64, r = some o ∧ o.val < 2 ^ 58 ∧
      (o.val : ℝ) ≤ shiftR f.val (c.val / 2 ^ 32) ∧
      shiftR f.val (c.val / 2 ^ 32) * (1 - 1 / 2 ^ 43) - 1 < o.val ⦄ := by
  rw [abs_lt] at hc
  unfold logs.shift_cents
  rw [ite_eq_right (by scalar_tac), ite_eq_right (by scalar_tac), ite_eq_right (by scalar_tac)]
  step as ⟨i, hi⟩
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  step as ⟨u, hu⟩
  step as ⟨i3, hi3⟩
  have hu19 : u.val < 20 * 2 ^ 44 := by scalar_tac
  step as ⟨w, hw⟩
  step as ⟨t, ht⟩
  have ht44 : t.val < 2 ^ 44 := by rw [ht]; exact Nat.mod_lt _ (by norm_num)
  step as ⟨y, y0, y1, y2⟩
  step as ⟨i5, hi5⟩
  step as ⟨i6, hi6⟩
  have hy64 : y.val < 2 ^ 64 := by scalar_tac
  have hfy : f.val * y.val < 2 ^ 112 := by nlinarith
  step as ⟨i7, hi7⟩
  have hw19 : w.val ≤ 19 := by scalar_tac
  step as ⟨i8, hi8, hi8'⟩
  step as ⟨P, hP⟩
  have hP0 : P.val ≠ 0 := by rw [hP]; positivity
  step as ⟨i10, hi10⟩
  have hon : i10.val = f.val * y.val / 2 ^ (73 - w.val) := by rw [hi10, hP, hi8, hi7, hi5, hi6]
  have hosmall : i10.val < 2 ^ 58 := by
    rw [hon, Nat.div_lt_iff_lt_mul (by positivity)]
    calc f.val * y.val < 2 ^ 112 := hfy
      _ = 2 ^ 58 * 2 ^ 54 := by norm_num
      _ ≤ 2 ^ 58 * 2 ^ (73 - w.val) := by gcongr <;> omega
  step as ⟨o, ho⟩
  refine ⟨o, rfl, by rw [ho]; exact hosmall, ?_⟩
  have huw : u.val = 2 ^ 44 * w.val + t.val := by rw [hw, hi3, ht]; exact (Nat.div_add_mod _ _).symm
  have hu75 : (75 * u.val : ℤ) ≤ (c.val + 51539607552000) * 256 ∧ (c.val + 51539607552000) * 256 < 75 * u.val + 75 := by
    clear * - hi hi1 hi2 hu
    have hu' : u.val = i2.val / 75 := hu
    have hi2' : i2.val = i1.val * 256 := hi2
    have hi' : i.val = c.val + 51539607552000 := hi
    constructor <;> omega
  have hu75a : (75 * u.val : ℝ) ≤ (c.val + 51539607552000) * 256 := by exact_mod_cast hu75.1
  have hu75b : ((c.val : ℝ) + 51539607552000) * 256 < 75 * u.val + 75 := by exact_mod_cast hu75.2
  have key := shift_core (f := f.val) (y := y.val) (k := (c.val : ℝ) / 2 ^ 32 / 1200) huw hw19 (by norm_num; linarith) (by norm_num; linarith) y1 y2
  unfold shiftR
  rw [ho, hon]
  exact key

end

end Tuning
