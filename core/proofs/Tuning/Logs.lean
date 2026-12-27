import Tuning.Basic

/-! # Logarithms and powers
The digit-by-digit log2, square root and power of the Rust core give the true value to within a stated error, and never overflow. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-- log2 of a number written with 63 fractional bits. -/
def lam (m : ℕ) : ℝ := Real.logb 2 ((m : ℝ) / 2 ^ 63)

@[step]
theorem normalise_loop_spec (m : U64) (e : U32) (he : e.val ≤ 63) (h : 2 ^ (63 - e.val) ≤ m.val) :
    logs.normalise_loop m e ⦃ (m' : U64) (e' : U32) =>
      m'.val * 2 ^ e'.val = m.val * 2 ^ e.val ∧ 2 ^ 63 ≤ m'.val ∧ e'.val ≤ 63 ⦄ := by
  unfold logs.normalise_loop
  split
  · rename_i hlt
    simp only [global_simps] at hlt
    have he0 : e.val ≠ 0 := by
      intro h0; rw [h0] at h; simp at h; scalar_tac
    obtain ⟨j, hj⟩ : ∃ j, e.val = j + 1 := ⟨e.val - 1, by omega⟩
    have h2 : 2 ^ (63 - j) = 2 * 2 ^ (63 - e.val) := by
      rw [hj, ← pow_succ']; congr 1; omega
    step as ⟨m1, hm1⟩
    step as ⟨e1, he1⟩
    have he1' : e1.val = j := by scalar_tac
    step as ⟨m', e', h1, h3, h4⟩
    refine ⟨?_, h3, h4⟩
    rw [h1, hm1, he1', hj, pow_succ]; ring
  · rename_i hge
    simp only [global_simps] at hge
    simp
    constructor <;> scalar_tac
termination_by e.val
decreasing_by scalar_tac

theorem lam_bounds {m : ℕ} (h : 2 ^ 63 ≤ m) (h2 : m < 2 ^ 64) : 0 ≤ lam m ∧ lam m < 1 := by
  have hm : (2 : ℝ) ^ 63 ≤ m := by exact_mod_cast h
  have hm2 : (m : ℝ) < 2 ^ 64 := by exact_mod_cast h2
  have h1 : (1 : ℝ) ≤ (m : ℝ) / 2 ^ 63 := by rw [le_div_iff₀ (by positivity)]; simpa using hm
  refine ⟨Real.logb_nonneg (by norm_num) h1, ?_⟩
  unfold lam
  rw [Real.logb_lt_iff_lt_rpow (by norm_num) (by linarith)]
  rw [div_lt_iff₀ (by positivity)]
  norm_num at hm2 ⊢
  exact hm2

/-- Rounding a number of at least 2^k down to a whole one costs at most 2^(1-k) in log2. -/
theorem logb_floor {x : ℝ} {n : ℕ} {k : ℕ} (hn : 2 ^ k ≤ n) (h1 : (n : ℝ) ≤ x) (h2 : x < n + 1) :
    Real.logb 2 n ≤ Real.logb 2 x ∧ Real.logb 2 x ≤ Real.logb 2 n + 2 / 2 ^ k := by
  have hk : (0 : ℝ) < 2 ^ k := by positivity
  have hnk : (2 : ℝ) ^ k ≤ n := by exact_mod_cast hn
  have hn0 : (0 : ℝ) < n := lt_of_lt_of_le hk hnk
  refine ⟨Real.logb_le_logb_of_le (by norm_num) hn0 h1, ?_⟩
  have hx : x = n * (x / n) := by field_simp
  have hxn : 0 < x / n := div_pos (lt_of_lt_of_le hn0 h1) hn0
  have hle : x / n ≤ 1 + 1 / 2 ^ k := by
    rw [div_le_iff₀ hn0]
    have : (1 : ℝ) ≤ n / 2 ^ k := by rw [le_div_iff₀ hk]; simpa using hnk
    have e : (1 + 1 / 2 ^ k) * (n : ℝ) = n + n / 2 ^ k := by ring
    rw [e]; linarith
  rw [hx, Real.logb_mul hn0.ne' hxn.ne']
  have h3 : Real.log (x / n) ≤ 1 / 2 ^ k := by
    have := Real.log_le_sub_one_of_pos hxn
    linarith
  have hl2 : (1 / 2 : ℝ) ≤ Real.log 2 := by have := Real.log_two_gt_d9; linarith
  have h4 : Real.logb 2 (x / n) ≤ 2 / 2 ^ k := by
    unfold Real.logb
    rw [div_le_iff₀ (by linarith)]
    calc Real.log (x / n) ≤ 1 / 2 ^ k := h3
      _ = 2 / 2 ^ k * (1 / 2) := by ring
      _ ≤ 2 / 2 ^ k * Real.log 2 := by gcongr
  linarith

/-- One step of the digit loop: 2 log m is the next digit, plus log m', plus a tiny loss. -/
theorem digit_step {m m' : ℕ} (hm : 2 ^ 63 ≤ m) (b : ℕ) (hm' : m' = m * m / 2 ^ (63 + b)) (hlo : 2 ^ 63 ≤ m') :
    b + lam m' ≤ 2 * lam m ∧ 2 * lam m ≤ b + lam m' + 2 / 2 ^ 63 := by
  set x : ℝ := (m : ℝ) * m / 2 ^ (63 + b) with hx
  have hmR : (0 : ℝ) < m := by
    have : 0 < m := lt_of_lt_of_le (by positivity) hm
    exact_mod_cast this
  have h1 : (m' : ℝ) ≤ x := by
    rw [hm', hx]
    have := @Nat.cast_div_le ℝ _ _ _ (m * m) (2 ^ (63 + b))
    push_cast at this ⊢
    exact this
  have h2 : x < m' + 1 := by
    have := Nat.lt_div_mul_add (a := m * m) (b := 2 ^ (63 + b)) (by positivity)
    rw [← hm'] at this
    rw [hx, div_lt_iff₀ (by positivity)]
    have h3 : ((m * m : ℕ) : ℝ) < ((m' * 2 ^ (63 + b) + 2 ^ (63 + b) : ℕ) : ℝ) := by exact_mod_cast this
    push_cast at h3
    linarith
  obtain ⟨h3, h4⟩ := logb_floor hlo h1 h2
  have e1 : lam m' = Real.logb 2 m' - 63 := by
    have : (0 : ℝ) < m' := by
      have : 0 < m' := lt_of_lt_of_le (by positivity) hlo
      exact_mod_cast this
    unfold lam
    rw [Real.logb_div this.ne' (by positivity), Real.logb_pow]; norm_num
  have e2 : 2 * lam m = Real.logb 2 x - 63 + b := by
    unfold lam
    rw [hx, Real.logb_div hmR.ne' (by positivity), Real.logb_div (by positivity) (by positivity),
      Real.logb_mul hmR.ne' hmR.ne', Real.logb_pow, Real.logb_pow]
    push_cast; norm_num; ring
  rw [e1, e2]
  constructor <;> linarith

@[step]
theorem log_digits_loop_spec (m r : U64) (i : U32) (hi : i.val ≤ 44) (hm : 2 ^ 63 ≤ m.val) (hr : r.val < 2 ^ i.val) :
    logs.log_digits_loop m r i ⦃ (R : U64) =>
      R.val < 2 ^ 44 ∧
      (R.val : ℝ) ≤ (r.val + lam m.val) * 2 ^ (44 - i.val) ∧
      (r.val + lam m.val) * 2 ^ (44 - i.val) < R.val + 1 + (2 ^ (44 - i.val) - 1) * (2 / 2 ^ 63) ⦄ := by
  have hm64 : m.val < 2 ^ 64 := by scalar_tac
  unfold logs.log_digits_loop
  split
  · rename_i hlt
    have hi44 : i.val < 44 := by scalar_tac
    have hpow : 2 ^ (i.val + 1) = 2 * 2 ^ i.val := by rw [pow_succ]; ring
    have hpow2 : (2:ℕ) ^ (i.val + 1) ≤ 2 ^ 44 := Nat.pow_le_pow_right (by norm_num) (by omega)
    have hsq : m.val * m.val < 2 ^ 128 := by nlinarith
    have hsq2 : 2 ^ 126 ≤ m.val * m.val := by nlinarith
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    step as ⟨p, hp⟩
    rw [h1, h2] at hp
    apply WP.spec_bind (Pₘ := fun (mr : U64 × U64) => ∃ b : ℕ, b ≤ 1 ∧ mr.1.val = m.val * m.val / 2 ^ (63 + b) ∧
      2 ^ 63 ≤ mr.1.val ∧ mr.2.val = 2 * r.val + b)
    · split
      · rename_i hge
        have hge' : 2 ^ 127 ≤ m.val * m.val := by rw [← hp]; scalar_tac
        step as ⟨i3, h3⟩
        step as ⟨m2, h4⟩
        step as ⟨i4, h5⟩
        step as ⟨r2, h6⟩
        have h4' : m2.val = m.val * m.val / 2 ^ (63 + 1) := by rw [h4, h3, hp]; norm_num
        refine ⟨1, le_refl _, h4', ?_, ?_⟩
        · show 2 ^ 63 ≤ m2.val
          rw [h4', Nat.le_div_iff_mul_le (by positivity)]
          calc 2 ^ 63 * 2 ^ (63 + 1) = 2 ^ 127 := by norm_num
            _ ≤ _ := hge'
        · show r2.val = 2 * r.val + 1
          rw [h6, h5]
      · rename_i hlt2
        have hlt' : m.val * m.val < 2 ^ 127 := by rw [← hp]; scalar_tac
        step as ⟨i3, h3⟩
        step as ⟨m2, h4⟩
        step as ⟨r2, h6⟩
        have h4' : m2.val = m.val * m.val / 2 ^ (63 + 0) := by rw [h4, h3, hp]; norm_num
        refine ⟨0, by norm_num, h4', ?_, ?_⟩
        · show 2 ^ 63 ≤ m2.val
          rw [h4', Nat.le_div_iff_mul_le (by positivity)]
          calc 2 ^ 63 * 2 ^ (63 + 0) = 2 ^ 126 := by norm_num
            _ ≤ _ := hsq2
        · show r2.val = 2 * r.val + 0
          rw [h6]; ring
    · rintro ⟨m1, r1⟩ ⟨b, hb, hm1, hm1', hr1⟩
      simp only at hm1 hm1' hr1
      step as ⟨i3, h3⟩
      have hR := log_digits_loop_spec m1 r1 i3 (by scalar_tac) hm1' (by rw [h3, hpow, hr1]; omega)
      apply WP.spec_mono hR
      intro R ⟨g1, g2, g3⟩
      obtain ⟨d1, d2⟩ := digit_step hm b hm1 hm1'
      have hk : 44 - i.val = (44 - i3.val) + 1 := by scalar_tac
      have hr1' : (r1.val : ℝ) = 2 * r.val + b := by rw [hr1]; push_cast; ring
      rw [hk, pow_succ]
      rw [hr1'] at g2 g3
      set P : ℝ := 2 ^ (44 - i3.val) with hP
      have hP1 : (0 : ℝ) < P := by positivity
      have hP2 : (2 : ℝ) ^ (44 - i3.val + 1) = P * 2 := by rw [pow_succ]
      refine ⟨g1, ?_, ?_⟩
      · calc (R.val : ℝ) ≤ _ := g2
          _ = (2 * r.val + (b + lam m1.val)) * P := by ring
          _ ≤ (2 * r.val + 2 * lam m.val) * P := by gcongr
          _ = _ := by ring
      · calc (r.val + lam m.val) * (P * 2) = (2 * r.val + 2 * lam m.val) * P := by ring
          _ ≤ (2 * r.val + (b + lam m1.val + 2 / 2 ^ 63)) * P := by gcongr
          _ = (2 * r.val + b + lam m1.val) * P + P * (2 / 2 ^ 63) := by ring
          _ < _ := by rw [hP2]; linarith
  · rename_i hge
    have : i.val = 44 := by scalar_tac
    obtain ⟨h0, h1⟩ := lam_bounds hm hm64
    simp [this] at hr ⊢
    refine ⟨hr, h0, h1⟩
termination_by 44 - i.val
decreasing_by scalar_tac

/-- `log2_q44` is log2 rounded down to 44 binary places (at most one unit, plus 2^-17 of a unit, too low). -/
@[step]
theorem log2_q44_spec (x : U64) (hx : 0 < x.val) :
    logs.log2_q44 x ⦃ (L : I64) =>
      0 ≤ L.val ∧ L.val < 64 * 2 ^ 44 ∧
      (L.val : ℝ) ≤ Real.logb 2 x.val * 2 ^ 44 ∧
      Real.logb 2 x.val * 2 ^ 44 < L.val + 1 + 1 / 2 ^ 17 ⦄ := by
  unfold logs.log2_q44 logs.normalise logs.log_digits
  split
  · rename_i h; simp [h] at hx
  · step as ⟨m, e, h1, h2, h3⟩
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨R, r1, r2, r3⟩
    step as ⟨i3, hi3⟩
    step as ⟨L, hL⟩
    have hLv : (L.val : ℝ) = e.val * 2 ^ 44 + R.val := by
      have : L.val = e.val * 2 ^ 44 + R.val := by rw [hL, hi1, hi3, hi]; norm_num
      rw [this]; push_cast; ring
    have key : Real.logb 2 x.val = e.val + lam m.val := by
      have hmR : (0 : ℝ) < m.val := by
        have : 0 < m.val := lt_of_lt_of_le (by positivity) h2
        exact_mod_cast this
      have hxR : (0 : ℝ) < x.val := by exact_mod_cast hx
      have e1 : (m.val : ℝ) * 2 ^ e.val = x.val * 2 ^ 63 := by
        have h' : m.val * 2 ^ e.val = x.val * 2 ^ 63 := h1
        exact_mod_cast h'
      have e2 : (x.val : ℝ) = 2 ^ e.val * ((m.val : ℝ) / 2 ^ 63) := by field_simp; linarith
      unfold lam
      rw [e2, Real.logb_mul (by positivity) (by positivity), Real.logb_pow]; norm_num
    norm_num at r2 r3
    rw [key, hLv]
    refine ⟨by scalar_tac, by scalar_tac, by norm_num; linarith, ?_⟩
    norm_num
    linarith

/-- Cents from b up to a. -/
def centsR (a b : ℝ) : ℝ := 1200 * Real.logb 2 (a / b)

/-- `cents_between` is right to 1.3 units of 2^-32 cent: a third of a billionth of a cent. -/
@[step]
theorem cents_between_spec (a b : U64) (ha : 0 < a.val) (hb : 0 < b.val) :
    logs.cents_between a b ⦃ (c : I64) =>
      |c.val| < 76801 * 2 ^ 32 ∧ |(c.val : ℝ) - centsR a.val b.val * 2 ^ 32| < 1.3 ⦄ := by
  unfold logs.cents_between
  step as ⟨La, a1, a2, a3, a4⟩
  step as ⟨Lb, b1, b2, b3, b4⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨c, hc⟩
  have hc' : c.val = (i3.val).tdiv 256 := by simpa using hc
  have hi3 : i3.val = (La.val - Lb.val) * 75 := by rw [h3, h2]
  constructor
  · rw [hc', hi3]
    apply tdiv_abs_lt (by norm_num)
    rw [abs_le]; constructor <;> omega
  · have aR : (0 : ℝ) < a.val := by exact_mod_cast ha
    have bR : (0 : ℝ) < b.val := by exact_mod_cast hb
    have h := tdiv_real i3.val (d := 256) (by norm_num)
    rw [← hc', hi3] at h
    have e : centsR a.val b.val = 1200 * (Real.logb 2 a.val - Real.logb 2 b.val) := by
      unfold centsR; rw [Real.logb_div aR.ne' bR.ne']
    rw [e]
    push_cast at h
    rw [abs_lt] at h ⊢
    norm_num at a4 b4 a3 b3 ⊢
    obtain ⟨h4, h5⟩ := h
    constructor <;> linarith

/-! ## Square root -/

theorem isqrt_loop_spec (n : U128) : ∀ (j : ℕ) (lo bit : U64), bit.val = 2 ^ j → lo.val + 2 * bit.val ≤ 2 ^ 64 →
    lo.val * lo.val ≤ n.val → n.val < (lo.val + 2 * bit.val) * (lo.val + 2 * bit.val) →
    logs.isqrt_loop n lo bit ⦃ (r : U64) => r.val * r.val ≤ n.val ∧ n.val < (r.val + 1) * (r.val + 1) ⦄ := by
  intro j
  induction j with
  | zero =>
    intro lo bit hb hlo h1 h2
    unfold logs.isqrt_loop
    have hb1 : bit.val = 1 := by simpa using hb
    rw [ite_eq_left (by scalar_tac)]
    step as ⟨t, ht⟩
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    have : t.val * t.val < 2 ^ 128 := by
      have : t.val < 2 ^ 64 := by scalar_tac
      nlinarith
    step as ⟨i2, hi2⟩
    apply WP.spec_bind (Pₘ := fun (l : U64) => l.val * l.val ≤ n.val ∧ n.val < (l.val + 1) * (l.val + 1))
    · split
      · rename_i h
        have h' : t.val * t.val ≤ n.val := by have : i2.val ≤ n.val := by scalar_tac
                                              rw [hi2, hi, hi1] at this; exact this
        have : t.val + 1 = lo.val + 2 * bit.val := by omega
        simp only [WP.spec_ok]
        rw [this]; exact ⟨h', h2⟩
      · rename_i h
        have h' : n.val < t.val * t.val := by have : n.val < i2.val := by scalar_tac
                                              rw [hi2, hi, hi1] at this; exact this
        have : lo.val + 1 = t.val := by omega
        simp only [WP.spec_ok]
        rw [this]; exact ⟨h1, h'⟩
    · intro l ⟨g1, g2⟩
      step as ⟨b1, hb1'⟩
      unfold logs.isqrt_loop
      rw [ite_eq_right (by scalar_tac)]
      simp [g1, g2]
  | succ j ih =>
    intro lo bit hb hlo h1 h2
    unfold logs.isqrt_loop
    have hbpos : 0 < bit.val := by rw [hb]; positivity
    rw [ite_eq_left (by scalar_tac)]
    step as ⟨t, ht⟩
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    have : t.val * t.val < 2 ^ 128 := by
      have : t.val < 2 ^ 64 := by scalar_tac
      nlinarith
    step as ⟨i2, hi2⟩
    apply WP.spec_bind (Pₘ := fun (l : U64) => l.val * l.val ≤ n.val ∧ n.val < (l.val + bit.val) * (l.val + bit.val) ∧
      l.val + bit.val ≤ 2 ^ 64)
    · split
      · rename_i h
        have h' : t.val * t.val ≤ n.val := by have : i2.val ≤ n.val := by scalar_tac
                                              rw [hi2, hi, hi1] at this; exact this
        have e : t.val + bit.val = lo.val + 2 * bit.val := by omega
        simp only [WP.spec_ok]
        rw [e]; exact ⟨h', h2, hlo⟩
      · rename_i h
        have h' : n.val < t.val * t.val := by have : n.val < i2.val := by scalar_tac
                                              rw [hi2, hi, hi1] at this; exact this
        have e : lo.val + bit.val = t.val := by omega
        simp only [WP.spec_ok]
        rw [e]; exact ⟨h1, h', by scalar_tac⟩
    · intro l ⟨g1, g2, g3⟩
      step as ⟨b1, hb1'⟩
      have hb1 : b1.val = 2 ^ j := by rw [hb1', hb, pow_succ]; simp
      have e : 2 * b1.val = bit.val := by rw [hb1, hb, pow_succ]; ring
      exact ih l b1 hb1 (by rw [e]; exact g3) g1 (by rw [e]; exact g2)

/-- `isqrt` is the whole part of the square root. -/
@[step]
theorem isqrt_spec (n : U128) :
    logs.isqrt n ⦃ (r : U64) => r.val * r.val ≤ n.val ∧ n.val < (r.val + 1) * (r.val + 1) ⦄ := by
  unfold logs.isqrt
  have hT : logs.TOP.val = 2 ^ 63 := by simp [global_simps]
  apply isqrt_loop_spec n 63 _ _ hT
  · rw [hT]; simp
  · simp
  · rw [hT]
    have : n.val < 2 ^ 128 := by scalar_tac
    simpa using this

end

end Tuning
