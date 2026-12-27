import Tuning.Width
import Tuning.Times

/-! # Least roughness: the smoothest width of every octave
Two partials that lie close together sound rough. Plomp and Levelt measured how rough, and Sethares gave it a formula. The code adds that
up over all partials of two keys, for every width it tries, and takes the smoothest. Here is the proof that the sum is the formula's, to
about a millionth, and that no width tried is smoother. Whether the formula is what an ear hears is not something a proof can say. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning.Rough

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-! ## The exponential -/

/-- Whole-number division is less than one short. -/
theorem ndiv_real (a : ℕ) {d : ℕ} (hd : 0 < d) : ((a / d : ℕ) : ℝ) ≤ (a : ℝ) / d ∧ (a : ℝ) / d < ((a / d : ℕ) : ℝ) + 1 := by
  have hdR : (0 : ℝ) < d := by exact_mod_cast hd
  refine ⟨Nat.cast_div_le, ?_⟩
  rw [div_lt_iff₀ hdR]
  have h : a < (a / d + 1) * d := by
    have := Nat.lt_div_mul_add (a := a) hd
    calc a < a / d * d + d := this
      _ = _ := by ring
  exact_mod_cast h

/-- One step of working out a series from the inside: 1 - u a / k in whole numbers of 1 / M. -/
theorem horner {M k u a : ℕ} {α e : ℝ} (hM : 0 < M) (hk : 0 < k) (hu : 16 * u ≤ M) (ha : a ≤ M) (h : |(a : ℝ) / M - α| ≤ e) :
    u * a / (M * k) ≤ M ∧ M - u * a / (M * k) ≤ M ∧
      |((M - u * a / (M * k) : ℕ) : ℝ) / M - (1 - (u : ℝ) / M * α / k)| ≤ e / 16 + 1 / M := by
  have hMR : (0 : ℝ) < M := by exact_mod_cast hM
  have hkR : (1 : ℝ) ≤ k := by exact_mod_cast hk
  have h1 : u * a / (M * k) ≤ M := by
    apply Nat.div_le_of_le_mul
    calc u * a ≤ M * M := Nat.mul_le_mul (by omega) ha
      _ ≤ M * k * M := by nlinarith [Nat.mul_le_mul_left (M * M) hk]
  refine ⟨h1, Nat.sub_le _ _, ?_⟩
  obtain ⟨d1, d2⟩ := ndiv_real (u * a) (d := M * k) (Nat.mul_pos hM hk)
  rw [Nat.cast_sub h1]
  set q : ℝ := ((u * a / (M * k) : ℕ) : ℝ) with hq
  push_cast at d1 d2
  have huR : (u : ℝ) / M ≤ 1 / 16 := by
    rw [div_le_iff₀ hMR]; have : (16 * u : ℝ) ≤ M := by exact_mod_cast hu
    linarith
  have hu0 : (0 : ℝ) ≤ (u : ℝ) / M := by positivity
  have e1 : (u : ℝ) * a / (M * k) = M * ((u : ℝ) / M * (a / M) / k) := by field_simp
  rw [e1] at d1 d2
  set s : ℝ := (u : ℝ) / M * (a / M) / k with hs
  have e2 : ((M : ℝ) - q) / M - (1 - (u : ℝ) / M * α / k) = (s - q / M) - (u : ℝ) / M / k * (a / M - α) := by
    rw [hs]; field_simp; ring
  rw [e2]
  have h3 : 0 ≤ s - q / M ∧ s - q / M ≤ 1 / M := by
    constructor
    · rw [sub_nonneg, div_le_iff₀ hMR]; linarith
    · rw [sub_le_iff_le_add, ← add_div, le_div_iff₀ hMR]; linarith
  have h4 : |(u : ℝ) / M / k * (a / M - α)| ≤ e / 16 := by
    rw [abs_mul, abs_of_nonneg (by positivity)]
    have h5 : (u : ℝ) / M / k ≤ 1 / 16 := (div_le_self hu0 hkR).trans huR
    calc _ ≤ 1 / 16 * e := mul_le_mul h5 h (abs_nonneg _) (by norm_num)
      _ = _ := by ring
  rw [abs_le] at h4 ⊢
  constructor <;> linarith [h3.1, h3.2, h4.1, h4.2]

/-- Five terms of the series of e^(-u). -/
theorem series5 {u : ℝ} (h0 : 0 ≤ u) (h1 : u ≤ 1 / 16) :
    |(1 - u * (1 - u * (1 - u * (1 - u * 1 / 4) / 3) / 2) / 1) - Real.exp (-u)| ≤ u ^ 5 / 100 := by
  have h := Real.exp_bound (x := -u) (by rw [abs_neg, abs_of_nonneg h0]; linarith) (n := 5) (by norm_num)
  rw [abs_neg, abs_of_nonneg h0] at h
  simp only [Finset.sum_range_succ, Finset.sum_range_zero, Nat.factorial] at h
  rw [abs_sub_comm]
  have e : (0 + (-u) ^ 0 / ((1 : ℕ) : ℝ) + (-u) ^ 1 / (((0 + 1) * 1 : ℕ) : ℝ) + (-u) ^ 2 / (((1 + 1) * ((0 + 1) * 1) : ℕ) : ℝ) + (-u) ^ 3 / (((2 + 1) * ((1 + 1) * ((0 + 1) * 1)) : ℕ) : ℝ)
    + (-u) ^ 4 / (((3 + 1) * ((2 + 1) * ((1 + 1) * ((0 + 1) * 1))) : ℕ) : ℝ)) = 1 - u * (1 - u * (1 - u * (1 - u * 1 / 4) / 3) / 2) / 1 := by
    push_cast; ring
  rw [e] at h
  refine h.trans (le_of_eq ?_)
  push_cast; ring

/-- Six terms of it. -/
theorem series6 {u : ℝ} (h0 : 0 ≤ u) (h1 : u ≤ 1 / 16) :
    |(1 - u * (1 - u * (1 - u * (1 - u * (1 - u * 1 / 5) / 4) / 3) / 2) / 1) - Real.exp (-u)| ≤ 1 / 10 ^ 10 := by
  have h := Real.exp_bound (x := -u) (by rw [abs_neg, abs_of_nonneg h0]; linarith) (n := 6) (by norm_num)
  rw [abs_neg, abs_of_nonneg h0] at h
  simp only [Finset.sum_range_succ, Finset.sum_range_zero, Nat.factorial] at h
  rw [abs_sub_comm]
  have e : (0 + (-u) ^ 0 / ((1 : ℕ) : ℝ) + (-u) ^ 1 / (((0 + 1) * 1 : ℕ) : ℝ) + (-u) ^ 2 / (((1 + 1) * ((0 + 1) * 1) : ℕ) : ℝ) + (-u) ^ 3 / (((2 + 1) * ((1 + 1) * ((0 + 1) * 1)) : ℕ) : ℝ)
    + (-u) ^ 4 / (((3 + 1) * ((2 + 1) * ((1 + 1) * ((0 + 1) * 1))) : ℕ) : ℝ) + (-u) ^ 5 / (((4 + 1) * ((3 + 1) * ((2 + 1) * ((1 + 1) * ((0 + 1) * 1)))) : ℕ) : ℝ))
    = 1 - u * (1 - u * (1 - u * (1 - u * (1 - u * 1 / 5) / 4) / 3) / 2) / 1 := by
    push_cast; ring
  rw [e] at h
  refine h.trans ?_
  have h2 : u ^ 6 ≤ (1 / 16) ^ 6 := by gcongr
  push_cast
  calc _ ≤ (1 / 16 : ℝ) ^ 6 * _ := by gcongr
    _ ≤ _ := by norm_num

theorem R_ONE_val : rough.ONE.val = 2 ^ 62 := by simp [global_simps]
theorem STEP_val : rough.STEP.val = 2 ^ 30 := by simp [global_simps]

@[step]
theorem share_spec (a b : U64) (ha : a.val ≤ 2 ^ 62) (hb : b.val ≤ 2 ^ 62) :
    rough.share a b ⦃ (r : U64) => r.val = a.val * b.val / 2 ^ 62 ∧ r.val ≤ 2 ^ 62 ⦄ := by
  unfold rough.share
  have hab : a.val * b.val ≤ 2 ^ 62 * 2 ^ 62 := Nat.mul_le_mul ha hb
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  have h3' : i3.val = a.val * b.val / 2 ^ 62 := by rw [h3, h2, hi, h1]; norm_num
  have h4 : i3.val ≤ 2 ^ 62 := by rw [h3']; exact Nat.div_le_of_le_mul hab
  have e : (UScalar.cast .U64 i3).val = i3.val := by
    apply UScalar.cast_val_mod_pow_of_inBounds_eq
    scalar_tac
  exact ⟨e.trans h3', by rw [e]; exact h4⟩

/-- Squaring what is within reach of e^(-s) from both sides. Cutting to whole numbers only ever lowers it. -/
theorem decay_loop_spec (r : U64) (i : I32) (hi : 0 ≤ i.val ∧ i.val ≤ 10) (s t d : ℝ) (hs : 0 ≤ s)  (hd : 0 ≤ d)
    (hr : r.val ≤ 2 ^ 62) (h1 : (r.val : ℝ) / 2 ^ 62 ≤ Real.exp (-t)) (h2 : Real.exp (-s) - d ≤ (r.val : ℝ) / 2 ^ 62) :
    rough.decay_loop r i ⦃ (q : U64) => q.val ≤ 2 ^ 62 ∧ (q.val : ℝ) / 2 ^ 62 ≤ Real.exp (-(t * 2 ^ (10 - i.val.toNat))) ∧
      Real.exp (-(s * 2 ^ (10 - i.val.toNat))) - (d + 1 / 2 ^ 62) * 2 ^ (10 - i.val.toNat) ≤ (q.val : ℝ) / 2 ^ 62 ⦄ := by
  unfold rough.decay_loop
  split
  · rename_i hlt
    have hlt' : i.val < 10 := by scalar_tac
    step as ⟨r1, a1, a2⟩
    step as ⟨i1, hi1⟩
    have hi1' : i1.val = i.val + 1 := hi1
    have f := ndiv_real (r.val * r.val) (d := 2 ^ 62) (by norm_num)
    rw [← a1] at f
    rw [Nat.cast_mul, Nat.cast_pow, Nat.cast_ofNat] at f
    set R : ℝ := (r.val : ℝ) / 2 ^ 62 with hR
    have hR0 : 0 ≤ R := by positivity
    have e1 : (r.val : ℝ) * r.val / 2 ^ 62 = 2 ^ 62 * (R * R) := by rw [hR]; field_simp
    rw [e1] at f
    have g1 : (r1.val : ℝ) / 2 ^ 62 ≤ R * R := by rw [div_le_iff₀ (by positivity)]; linarith [f.1]
    have g2 : R * R - 1 / 2 ^ 62 ≤ (r1.val : ℝ) / 2 ^ 62 := by
      rw [le_div_iff₀ (by positivity), sub_mul, one_div, inv_mul_cancel₀ (by positivity)]; linarith [f.2]
    have k1 : R * R ≤ Real.exp (-(t * 2)) := by
      calc R * R ≤ Real.exp (-t) * Real.exp (-t) := mul_le_mul h1 h1 hR0 (Real.exp_pos _).le
        _ = _ := by rw [← Real.exp_add]; congr 1; ring
    have k2 : Real.exp (-(s * 2)) - 2 * d ≤ R * R := by
      have e2 : Real.exp (-(s * 2)) = Real.exp (-s) * Real.exp (-s) := by rw [← Real.exp_add]; congr 1; ring
      have e3 : Real.exp (-s) ≤ 1 := Real.exp_le_one_iff.mpr (by linarith)
      have e4 := Real.exp_pos (-s)
      rw [e2]
      by_cases hc : Real.exp (-s) ≤ d
      · nlinarith [mul_nonneg hR0 hR0]
      · have : 0 ≤ Real.exp (-s) - d := by linarith
        nlinarith [mul_le_mul h2 h2 this hR0, mul_nonneg hd e4.le]
    have ih := decay_loop_spec r1 i1 (by omega) (s * 2) (t * 2) (2 * d + 1 / 2 ^ 62) (by positivity) (by positivity) a2 (g1.trans k1) (by linarith)
    apply WP.spec_mono ih
    intro q ⟨q0, q1, q2⟩
    have hp : 10 - i.val.toNat = (10 - i1.val.toNat) + 1 := by omega
    rw [hp]
    refine ⟨q0, ?_, ?_⟩
    · have e4 : t * 2 ^ (10 - i1.val.toNat + 1) = t * 2 * 2 ^ (10 - i1.val.toNat) := by ring
      rw [e4]; exact q1
    · have e5 : s * 2 ^ (10 - i1.val.toNat + 1) = s * 2 * 2 ^ (10 - i1.val.toNat) := by ring
      have e6 : (d + 1 / 2 ^ 62) * 2 ^ (10 - i1.val.toNat + 1) = (2 * d + 1 / 2 ^ 62 + 1 / 2 ^ 62) * 2 ^ (10 - i1.val.toNat) := by ring
      rw [e5, e6]; exact q2
  · rename_i hge
    have : i.val.toNat = 10 := by scalar_tac
    simp only [WP.spec_ok, this, Nat.sub_self, pow_zero, mul_one]
    refine ⟨hr, h1, ?_⟩
    have : (0 : ℝ) ≤ 1 / 2 ^ 62 := by positivity
    linarith
termination_by (10 - i.val).toNat
decreasing_by omega

/-- y^5 falls behind e^y. -/
theorem pow5_exp {y : ℝ} (hy : 0 ≤ y) : y ^ 5 * Real.exp (-y) ≤ 21.8 := by
  have h := Real.add_one_le_exp (y / 5 - 1)
  have h1 : (y / 5) ^ 5 ≤ Real.exp (y / 5 - 1) ^ 5 := by gcongr; linarith
  have h2 : Real.exp (y / 5 - 1) ^ 5 = Real.exp y / Real.exp 1 ^ 5 := by
    rw [← Real.exp_natCast_mul, ← Real.exp_natCast_mul, ← Real.exp_sub]; congr 1; push_cast; ring
  have h3 : (2.7 : ℝ) ^ 5 ≤ Real.exp 1 ^ 5 := by gcongr; have := Real.exp_one_gt_d9; linarith
  rw [h2, le_div_iff₀ (by positivity)] at h1
  rw [Real.exp_neg, ← div_eq_mul_inv, div_le_iff₀ (Real.exp_pos y)]
  have h4 : (y / 5) ^ 5 * (2.7 : ℝ) ^ 5 ≤ Real.exp y := le_trans (by gcongr) h1
  have h5 : (y / 5) ^ 5 * (2.7 : ℝ) ^ 5 * 21.8 ≥ y ^ 5 := by
    have : 0 ≤ y ^ 5 := by positivity
    ring_nf; linarith
  linarith

/-- What `decay` squares ten times: e^(-v) for a v under 1 / 16, to within v^5 / 100. -/
theorem decay_start {u : ℕ} (hu : 16 * u ≤ 2 ^ 62) {a b c r : ℕ} (ha : a = 2 ^ 62 - u / 4) (hb : b = 2 ^ 62 - u * a / 2 ^ 62 / 3)
    (hc : c = 2 ^ 62 - u * b / 2 ^ 62 / 2) (hr : r = 2 ^ 62 - u * c / 2 ^ 62) :
    r ≤ 2 ^ 62 ∧ |(r : ℝ) / 2 ^ 62 - Real.exp (-((u : ℝ) / 2 ^ 62))| ≤ ((u : ℝ) / 2 ^ 62) ^ 5 / 100 + 2 / 2 ^ 62 := by
  have k0 := horner (M := 2 ^ 62) (k := 4) (u := u) (a := 2 ^ 62) (α := 1) (e := 0) (by norm_num) (by norm_num) hu le_rfl (by norm_num)
  rw [show u * 2 ^ 62 / (2 ^ 62 * 4) = u / 4 by rw [mul_comm u]; exact Nat.mul_div_mul_left _ _ (by norm_num), ← ha] at k0
  have k1 := horner (M := 2 ^ 62) (k := 3) (u := u) (a := a) (by norm_num) (by norm_num) hu k0.2.1 k0.2.2
  rw [← Nat.div_div_eq_div_mul, ← hb] at k1
  have k2 := horner (M := 2 ^ 62) (k := 2) (u := u) (a := b) (by norm_num) (by norm_num) hu k1.2.1 k1.2.2
  rw [← Nat.div_div_eq_div_mul, ← hc] at k2
  have k3 := horner (M := 2 ^ 62) (k := 1) (u := u) (a := c) (by norm_num) (by norm_num) hu k2.2.1 k2.2.2
  rw [mul_one, ← hr] at k3
  refine ⟨k3.2.1, ?_⟩
  have k := k3.2.2
  clear k0 k1 k2 k3 ha hb hc hr
  rw [Nat.cast_pow, Nat.cast_ofNat] at k
  set v : ℝ := (u : ℝ) / 2 ^ 62 with hv
  have hv0 : 0 ≤ v := by positivity
  have hv1 : v ≤ 1 / 16 := by
    rw [hv, div_le_iff₀ (by positivity)]; have : (16 * u : ℝ) ≤ 2 ^ 62 := by exact_mod_cast hu
    linarith
  have hS := series5 hv0 hv1
  simp only [Nat.cast_ofNat, Nat.cast_one] at k
  have e := abs_sub_le ((r : ℝ) / 2 ^ 62) (1 - v * (1 - v * (1 - v * (1 - v * 1 / 4) / 3) / 2) / 1) (Real.exp (-v))
  have : (((0 / 16 + 1 / (2 : ℝ) ^ 62) / 16 + 1 / 2 ^ 62) / 16 + 1 / 2 ^ 62) / 16 + 1 / 2 ^ 62 ≤ 2 / 2 ^ 62 := by norm_num
  linarith

/-- An error in the start moves into the exponent. -/
theorem decay_ends {v R : ℝ} (hv0 : 0 ≤ v) (hv1 : v ≤ 1 / 16) (h : |R - Real.exp (-v)| ≤ v ^ 5 / 100 + 2 / 2 ^ 62) :
    ∃ eta, 0 ≤ eta ∧ eta = (v ^ 5 / 100 + 2 / 2 ^ 62) * (16 / 15) ∧ R ≤ Real.exp (-(v - eta)) ∧ Real.exp (-(v + eta * 1.01)) ≤ R := by
  have hv5 : 0 ≤ v ^ 5 := by positivity
  have hv5b : v ^ 5 ≤ (1 / 16) ^ 5 := by gcongr
  set d : ℝ := v ^ 5 / 100 + 2 / 2 ^ 62 with hd
  have hd0 : 0 ≤ d := by positivity
  have hd1 : d ≤ 1 / 10 ^ 7 := by rw [hd]; norm_num at hv5b ⊢; linarith
  refine ⟨d * (16 / 15), by positivity, rfl, ?_, ?_⟩
  all_goals set eta : ℝ := d * (16 / 15) with heta
  all_goals have hE1 : 15 / 16 ≤ Real.exp (-v) := by have := Real.add_one_le_exp (-v); linarith
  all_goals have hE2 : Real.exp (-v) ≤ 1 := Real.exp_le_one_iff.mpr (by linarith)
  all_goals set E := Real.exp (-v) with hE
  all_goals have h7 : d ≤ E * eta := by rw [heta]; nlinarith
  all_goals rw [abs_le] at h
  · have e1 : Real.exp (-(v - eta)) = E * Real.exp eta := by rw [hE, ← Real.exp_add]; congr 1; ring
    have h6 : E * (eta + 1) ≤ E * Real.exp eta := mul_le_mul_of_nonneg_left (Real.add_one_le_exp eta) (by linarith)
    rw [e1]; linarith [h.2]
  · have e1 : Real.exp (-(v + eta * 1.01)) = E * Real.exp (-(eta * 1.01)) := by rw [hE, ← Real.exp_add]; congr 1; ring
    have he0 : 0 ≤ eta := by positivity
    have he1 : eta ≤ 1 / 10 ^ 6 := by rw [heta]; linarith
    have h6 : Real.exp (-(eta * 1.01)) ≤ 1 - eta := by
      have h8 := Real.add_one_le_exp (eta * 1.01)
      have h9 := Real.exp_pos (eta * 1.01)
      rw [Real.exp_neg, inv_eq_one_div, div_le_iff₀ h9]
      nlinarith
    have : E * Real.exp (-(eta * 1.01)) ≤ E * (1 - eta) := mul_le_mul_of_nonneg_left h6 (by linarith)
    rw [e1]; linarith [h.1]

/-- What the ten squarings make of it. -/
theorem decay_end {v eta q : ℝ} (hv0 : 0 ≤ v) (heta : eta = (v ^ 5 / 100 + 2 / 2 ^ 62) * (16 / 15)) (hv1 : v ≤ 1 / 16)
    (h1 : q ≤ Real.exp (-((v - eta) * 1024))) (h2 : Real.exp (-((v + eta * 1.01) * 1024)) - 1024 / 2 ^ 62 ≤ q) :
    |q - Real.exp (-(v * 1024))| ≤ 1 / 2 ^ 42 := by
  set D := Real.exp (-(v * 1024)) with hD
  have hDp : 0 < D := Real.exp_pos _
  have hD1 : D ≤ 1 := Real.exp_le_one_iff.mpr (by linarith)
  have hp5 := pow5_exp (y := v * 1024) (by positivity)
  rw [← hD] at hp5
  have hv5b : v ^ 5 ≤ (1 / 16) ^ 5 := by gcongr
  have he0 : 0 ≤ eta := by rw [heta]; positivity
  have he1 : eta ≤ 1 / 10 ^ 7 := by rw [heta]; norm_num at hv5b ⊢; linarith
  have hx : D * (eta * 1024) ≤ 0.234 / 2 ^ 40 := by
    have : D * (eta * 1024) = ((v * 1024) ^ 5 * D) * (16 / 1500 / 2 ^ 40) + D * (2 / 2 ^ 62 * (16 / 15) * 1024) := by rw [heta]; ring
    rw [this]
    have h8 : ((v * 1024) ^ 5 * D) * (16 / 1500 / 2 ^ 40) ≤ 21.8 * (16 / 1500 / 2 ^ 40) := by gcongr
    have h9 : D * (2 / 2 ^ 62 * (16 / 15) * 1024) ≤ 1 * (2 / 2 ^ 62 * (16 / 15) * 1024) := by gcongr
    norm_num at h8 h9 ⊢; linarith
  rw [abs_le]
  constructor
  · have e1 : Real.exp (-((v + eta * 1.01) * 1024)) = D * Real.exp (-(eta * 1.01 * 1024)) := by rw [hD, ← Real.exp_add]; congr 1; ring
    have h3 := Real.add_one_le_exp (-(eta * 1.01 * 1024))
    have h4 : D * (-(eta * 1.01 * 1024) + 1) ≤ D * Real.exp (-(eta * 1.01 * 1024)) := mul_le_mul_of_nonneg_left h3 hDp.le
    rw [e1] at h2
    norm_num at h2 hx ⊢; linarith
  · have e1 : Real.exp (-((v - eta) * 1024)) = D * Real.exp (eta * 1024) := by rw [hD, ← Real.exp_add]; congr 1; ring
    have h3 : Real.exp (eta * 1024) ≤ 1 + eta * 1024 * 1.01 := by
      have h5 := Real.abs_exp_sub_one_sub_id_le (x := eta * 1024) (by rw [abs_of_nonneg (by positivity)]; linarith)
      rw [abs_le] at h5; nlinarith [h5.2]
    have h4 : D * Real.exp (eta * 1024) ≤ D * (1 + eta * 1024 * 1.01) := mul_le_mul_of_nonneg_left h3 hDp.le
    rw [e1] at h1
    norm_num at hx ⊢; linarith

/-- `decay` is e^(-y), to within 2^-42. From 40 on it is 0. -/
@[step]
theorem decay_spec (y : U64) : rough.decay y ⦃ (r : U64) => r.val ≤ 2 ^ 62 ∧
    |(r.val : ℝ) / 2 ^ 62 - Real.exp (-((y.val : ℝ) / 2 ^ 32))| ≤ 1 / 2 ^ 42 ⦄ := by
  unfold rough.decay
  have hO := R_ONE_val
  split
  · rename_i h
    have h' : 40 * 2 ^ 32 ≤ y.val := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨by simp, ?_⟩
    have h2 : (40 : ℝ) ≤ (y.val : ℝ) / 2 ^ 32 := by rw [le_div_iff₀ (by positivity)]; exact_mod_cast h'
    have h3 : Real.exp (-((y.val : ℝ) / 2 ^ 32)) ≤ Real.exp (-(42 * Real.log 2)) := by
      apply Real.exp_le_exp.mpr; have := Real.log_two_lt_d9; linarith
    have h4 : Real.exp (-(42 * Real.log 2)) = 1 / 2 ^ 42 := by
      rw [Real.exp_neg, show (42 : ℝ) * Real.log 2 = ((42 : ℕ) : ℝ) * Real.log 2 by norm_num, Real.exp_natCast_mul, Real.exp_log (by norm_num)]; norm_num
    have h5 := Real.exp_pos (-((y.val : ℝ) / 2 ^ 32))
    rw [show (0#u64 : U64).val = 0 from rfl, Nat.cast_zero, zero_div, zero_sub, abs_neg, abs_of_pos h5, ← h4]
    exact h3
  · rename_i h
    have h' : y.val < 40 * 2 ^ 32 := by scalar_tac
    step as ⟨u, hu⟩
    have hu16 : 16 * u.val ≤ 2 ^ 62 := by rw [hu]; omega
    have hule : u.val ≤ 2 ^ 62 := by omega
    step as ⟨i, hi⟩
    step as ⟨a, ha⟩
    step as ⟨i1, h1, h1b⟩
    step as ⟨i2, h2⟩
    step as ⟨b, hb⟩
    step as ⟨i3, h3, h3b⟩
    step as ⟨i4, h4⟩
    step as ⟨c, hc⟩
    step as ⟨i5, h5, h5b⟩
    step as ⟨r, hr⟩
    obtain ⟨r0, r1⟩ := decay_start hu16 (a := a.val) (b := b.val) (c := c.val) (r := r.val) (by rw [ha, hO, hi]) (by rw [hb, hO, h2, h1])
      (by rw [hc, hO, h4, h3]) (by rw [hr, hO, h5])
    have hvY : (y.val : ℝ) / 2 ^ 32 = (u.val : ℝ) / 2 ^ 62 * 1024 := by rw [hu]; push_cast; ring
    rw [hvY]
    clear h1 h1b h2 h3 h3b h4 h5 h5b ha hb hc hr hi hvY
    have hv1 : (u.val : ℝ) / 2 ^ 62 ≤ 1 / 16 := by
      rw [div_le_iff₀ (by positivity)]; have : (16 * u.val : ℝ) ≤ 2 ^ 62 := by exact_mod_cast hu16
      linarith
    have hv0 : 0 ≤ (u.val : ℝ) / 2 ^ 62 := by positivity
    obtain ⟨eta, he0, he1, up, lo⟩ := decay_ends hv0 hv1 r1
    apply WP.spec_mono (decay_loop_spec r 0#i32 (by simp) ((u.val : ℝ) / 2 ^ 62 + eta * 1.01) ((u.val : ℝ) / 2 ^ 62 - eta) 0 (by positivity) le_rfl r0 up
      (by linarith))
    intro q ⟨q0, q1, q2⟩
    refine ⟨q0, ?_⟩
    have e0 : (2 : ℝ) ^ (10 - (0#i32 : I32).val.toNat) = 1024 := by
      have : (0#i32 : I32).val.toNat = 0 := by simp
      rw [this]; norm_num
    rw [e0] at q1 q2
    exact decay_end hv0 he1 hv1 q1 (by rw [zero_add, one_div, inv_mul_eq_div] at q2; exact q2)

/-- What a computation is proven to return, it returns. -/
theorem spec_eq {α : Type} {m : Result α} {p : α → Prop} (h : m ⦃ r => p r ⦄) : m ⦃ r => m = ok r ∧ p r ⦄ := by
  cases m with
  | ret v => exact (WP.spec_ok _).mpr ⟨rfl, (WP.spec_ok _).mp h⟩
  | vis e k => exact absurd h (by simp)
  | div => exact absurd h (by simp)

/-- Entry i of an array of whole numbers. -/
def uent {n : Usize} (x : Array U64 n) (i : ℕ) : ℕ := (x.val[i]!).val

theorem set_uent {n : Usize} (x : Array U64 n) (i : Usize) (v : U64) (hi : i.val < n.val) (m : ℕ) :
    uent (x.set i v) m = if m = i.val then v.val else uent x m := by
  have hl : i.val < x.val.length := by rw [x.property]; exact hi
  unfold uent
  by_cases h : m = i.val
  · subst h; rw [get_eq (by simpa using hl), ite_eq_left rfl]; simp
  · simp [h, List.getElem!_eq_getElem?_getD, Ne.symm h]

theorem get_uent {n : Usize} {x : Array U64 n} {i : ℕ} {h : i < x.val.length} {v : U64} (hv : v = x.val[i]) : v.val = uent x i := by
  unfold uent; rw [get_eq h, hv]

/-- The table of e^(-i / 16). -/
def FadesOk (e : Array U64 640#usize) : Prop := ∀ i < 640, uent e i ≤ 2 ^ 32 ∧ (0 < i → uent e i < 2 ^ 32) ∧
  |(uent e i : ℝ) / 2 ^ 32 - Real.exp (-((i : ℝ) / 16))| ≤ 1.001 / 2 ^ 32

theorem fades_loop_spec (o : Array U64 640#usize) (i : Usize) (hi : i.val ≤ 640)
    (h : ∀ m < i.val, uent o m ≤ 2 ^ 32 ∧ (0 < m → uent o m < 2 ^ 32) ∧ |(uent o m : ℝ) / 2 ^ 32 - Real.exp (-((m : ℝ) / 16))| ≤ 1.001 / 2 ^ 32) :
    rough.fades_loop o i ⦃ e => FadesOk e ⦄ := by
  unfold rough.fades_loop
  split
  · rename_i hlt
    have hlt' : i.val < 640 := by scalar_tac
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    step as ⟨i3, h3, h3b⟩
    step as ⟨i4, h4⟩
    step as ⟨a, ha⟩
    step as ⟨i5, h5⟩
    apply fades_loop_spec a i5 (by omega)
    intro m hm
    rw [ha, set_uent _ _ _ (by simpa using hlt')]
    split
    · rename_i hmi
      have e1 : (i2.val : ℝ) / 2 ^ 32 = (m : ℝ) / 16 := by rw [h2, h1, hmi]; push_cast; ring
      rw [e1] at h3b
      have f := ndiv_real i3.val (d := 1073741824) (by norm_num)
      rw [← h4] at f
      push_cast at f
      rw [abs_le] at h3b
      have key : |(i4.val : ℝ) / 2 ^ 32 - Real.exp (-((m : ℝ) / 16))| ≤ 1.001 / 2 ^ 32 := by
        rw [abs_le]; constructor <;> norm_num at f h3b ⊢ <;> linarith [f.1, f.2, h3b.1, h3b.2]
      refine ⟨by omega, ?_, key⟩
      intro hm0
      have hmR : (1 : ℝ) / 16 ≤ (m : ℝ) / 16 := by have : (1 : ℝ) ≤ m := by exact_mod_cast hm0
                                                   linarith
      have h6 : Real.exp (-((m : ℝ) / 16)) ≤ 16 / 17 := by
        have h7 := Real.add_one_le_exp ((m : ℝ) / 16)
        rw [Real.exp_neg, inv_eq_one_div, div_le_iff₀ (Real.exp_pos _)]; linarith
      rw [abs_le] at key
      have : (i4.val : ℝ) / 2 ^ 32 < 1 := by have := key.2; norm_num at this ⊢; linarith
      rw [div_lt_one (by positivity)] at this
      exact_mod_cast this
    · exact h m (by omega)
  · rename_i hge
    have : i.val = 640 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact h m (by omega)
termination_by 640 - i.val
decreasing_by scalar_tac

@[step]
theorem fades_spec : rough.fades ⦃ e => FadesOk e ⦄ := by
  unfold rough.fades
  exact fades_loop_spec _ _ (by simp) (by intro m hm; simp at hm)

/-- The part of `fade` between two entries of the table. -/
theorem fade_part {r a b c d f : ℕ} (hr : r < 2 ^ 28) (ha : a = 2 ^ 32 - r / 5) (hb : b = 2 ^ 32 - r * a / 2 ^ 34)
    (hc : c = 2 ^ 32 - r * b / (3 * 2 ^ 32)) (hd : d = 2 ^ 32 - r * c / 2 ^ 33) (hf : f = 2 ^ 32 - r * d / 2 ^ 32) :
    (a ≤ 2 ^ 32 ∧ b ≤ 2 ^ 32 ∧ c ≤ 2 ^ 32 ∧ d ≤ 2 ^ 32) ∧ f ≤ 2 ^ 32 ∧ (0 < r → f < 2 ^ 32) ∧
      |(f : ℝ) / 2 ^ 32 - Real.exp (-((r : ℝ) / 2 ^ 32))| ≤ 1.5 / 2 ^ 32 := by
  have hu : 16 * r ≤ 2 ^ 32 := by omega
  have k0 := horner (M := 2 ^ 32) (k := 5) (u := r) (a := 2 ^ 32) (α := 1) (e := 0) (by norm_num) (by norm_num) hu le_rfl (by norm_num)
  rw [show r * 2 ^ 32 / (2 ^ 32 * 5) = r / 5 by rw [mul_comm r]; exact Nat.mul_div_mul_left _ _ (by norm_num), ← ha] at k0
  have k1 := horner (M := 2 ^ 32) (k := 4) (u := r) (a := a) (by norm_num) (by norm_num) hu k0.2.1 k0.2.2
  rw [show 2 ^ 32 * 4 = 2 ^ 34 by norm_num, ← hb] at k1
  have k2 := horner (M := 2 ^ 32) (k := 3) (u := r) (a := b) (by norm_num) (by norm_num) hu k1.2.1 k1.2.2
  rw [show 2 ^ 32 * 3 = 3 * 2 ^ 32 by norm_num, ← hc] at k2
  have k3 := horner (M := 2 ^ 32) (k := 2) (u := r) (a := c) (by norm_num) (by norm_num) hu k2.2.1 k2.2.2
  rw [show 2 ^ 32 * 2 = 2 ^ 33 by norm_num, ← hd] at k3
  have k4 := horner (M := 2 ^ 32) (k := 1) (u := r) (a := d) (by norm_num) (by norm_num) hu k3.2.1 k3.2.2
  rw [mul_one, ← hf] at k4
  refine ⟨⟨k0.2.1, k1.2.1, k2.2.1, k3.2.1⟩, k4.2.1, ?_, ?_⟩
  · intro h0
    have h1 : r * c / 2 ^ 33 ≤ 2 ^ 27 := by
      apply Nat.div_le_of_le_mul
      calc r * c ≤ 2 ^ 28 * 2 ^ 32 := Nat.mul_le_mul (by omega) k2.2.1
        _ = _ := by norm_num
    have h2 : 1 ≤ r * d / 2 ^ 32 := by
      rw [Nat.le_div_iff_mul_le (by norm_num)]
      by_cases h3 : r = 1
      · subst h3
        have : d = 2 ^ 32 := by have := k2.2.1; omega
        rw [this]
      · calc 1 * 2 ^ 32 = 2 * 2 ^ 31 := by norm_num
          _ ≤ r * d := Nat.mul_le_mul (by omega) (by omega)
    omega
  · have k := k4.2.2
    clear k0 k1 k2 k3 k4 ha hb hc hd hf
    rw [Nat.cast_pow, Nat.cast_ofNat] at k
    set v : ℝ := (r : ℝ) / 2 ^ 32 with hv
    have hv0 : 0 ≤ v := by positivity
    have hv1 : v ≤ 1 / 16 := by
      rw [hv, div_le_iff₀ (by positivity)]; have : (16 * r : ℝ) ≤ 2 ^ 32 := by exact_mod_cast hu
      linarith
    have hS := series6 hv0 hv1
    simp only [Nat.cast_ofNat, Nat.cast_one] at k
    have e := abs_sub_le ((f : ℝ) / 2 ^ 32) (1 - v * (1 - v * (1 - v * (1 - v * (1 - v * 1 / 5) / 4) / 3) / 2) / 1) (Real.exp (-v))
    have : ((((0 / 16 + 1 / (2 : ℝ) ^ 32) / 16 + 1 / 2 ^ 32) / 16 + 1 / 2 ^ 32) / 16 + 1 / 2 ^ 32) / 16 + 1 / 2 ^ 32 + 1 / 10 ^ 10 ≤ 1.5 / 2 ^ 32 := by norm_num
    linarith

/-- Two factors from 0 to 1, each a little off, multiplied and cut to a whole unit. -/
theorem prod_err {M a b : ℕ} {m α β ea eb : ℝ} (hm : (M : ℝ) = m) (hM : 0 < M) (hb : b ≤ M) (hα0 : 0 ≤ α) (hα : α ≤ 1)
    (h1 : |(a : ℝ) / m - α| ≤ ea) (h2 : |(b : ℝ) / m - β| ≤ eb) : |((a * b / M : ℕ) : ℝ) / m - α * β| ≤ ea + eb + 1 / m := by
  subst hm
  have hMR : (0 : ℝ) < M := by exact_mod_cast hM
  have f := ndiv_real (a * b) hM
  rw [Nat.cast_mul] at f
  have e : ((a * b / M : ℕ) : ℝ) / M - α * β = ((a : ℝ) / M - α) * (b / M) + α * (b / M - β) - ((a : ℝ) * b / M - ((a * b / M : ℕ) : ℝ)) / M := by field_simp; ring
  have b1 : (b : ℝ) / M ≤ 1 := by rw [div_le_one hMR]; exact_mod_cast hb
  have b0 : (0 : ℝ) ≤ (b : ℝ) / M := by positivity
  have g1 : |((a : ℝ) / M - α) * (b / M)| ≤ ea := by
    rw [abs_mul, abs_of_nonneg b0]; nlinarith [abs_nonneg ((a : ℝ) / M - α)]
  have g2 : |α * (b / M - β)| ≤ eb := by
    rw [abs_mul, abs_of_nonneg hα0]; nlinarith [abs_nonneg ((b : ℝ) / M - β)]
  have g3 : 0 ≤ ((a : ℝ) * b / M - ((a * b / M : ℕ) : ℝ)) / M ∧ ((a : ℝ) * b / M - ((a * b / M : ℕ) : ℝ)) / M ≤ 1 / M :=
    ⟨div_nonneg (by linarith [f.1]) hMR.le, div_le_div_of_nonneg_right (by linarith [f.2]) hMR.le⟩
  rw [e]
  rw [abs_le] at g1 g2 ⊢
  constructor <;> linarith [g1.1, g1.2, g2.1, g2.2, g3.1, g3.2]

/-- `fade` never stops for any y under 40, and is e^(-y), to less than 3.6 parts in 2^32. -/
theorem fade_spec (e : Array U64 640#usize) (y : U64) (he : FadesOk e) (hy : y.val < 40 * 2 ^ 32) :
    rough.fade e y ⦃ (r : U64) => r.val ≤ 2 ^ 32 ∧ |(r.val : ℝ) / 2 ^ 32 - Real.exp (-((y.val : ℝ) / 2 ^ 32))| ≤ 3.6 / 2 ^ 32 ⦄ := by
  unfold rough.fade
  split
  · rename_i h0
    have h0' : y.val = 0 := by simpa using congrArg UScalar.val h0
    simp only [WP.spec_ok]
    refine ⟨by scalar_tac, ?_⟩
    rw [h0']; norm_num
  rename_i hne
  have hy0 : 0 < y.val := by
    rcases Nat.eq_zero_or_pos y.val with h | h
    · exact absurd (by scalar_tac) hne
    · exact h
  step as ⟨r, hr⟩
  have hr28 : r.val < 2 ^ 28 := by rw [hr]; exact Nat.mod_lt _ (by norm_num)
  have big : ∀ x : ℕ, x ≤ 2 ^ 32 → r.val * x < 2 ^ 64 := by
    intro x hx
    calc r.val * x ≤ 2 ^ 28 * 2 ^ 32 := Nat.mul_le_mul (by omega) hx
      _ < _ := by norm_num
  step as ⟨i, hi⟩
  step as ⟨a, ha⟩
  step with times_spec as ⟨i1, h1⟩
  · exact big _ (by omega)
  step as ⟨i2, h2⟩
  have q2 : i2.val ≤ 2 ^ 32 := by have := big a.val (by omega); omega
  step as ⟨b, hb⟩
  step with times_spec as ⟨i3, h3⟩
  · exact big _ (by omega)
  step as ⟨i4, h4⟩
  have q4 : i4.val ≤ 2 ^ 32 := by have := big b.val (by omega); omega
  step as ⟨c, hc⟩
  step with times_spec as ⟨i5, h5⟩
  · exact big _ (by omega)
  step as ⟨i6, h6⟩
  have q6 : i6.val ≤ 2 ^ 32 := by have := big c.val (by omega); omega
  step as ⟨d, hd⟩
  step with times_spec as ⟨i7, h7⟩
  · exact big _ (by omega)
  step as ⟨i8, h8⟩
  have q8 : i8.val ≤ 2 ^ 32 := by have := big d.val (by omega); omega
  step as ⟨f, hf⟩
  obtain ⟨-, p1, p2, p3⟩ := fade_part (r := r.val) (a := a.val) (b := b.val) (c := c.val) (d := d.val) (f := f.val) hr28 (by omega)
    (by rw [hb, h2, h1]; norm_num) (by rw [hc, h4, h3]; norm_num) (by rw [hd, h6, h5]; norm_num) (by rw [hf, h8, h7]; norm_num)
  clear ha hb hc hd hf h1 h2 h3 h4 h5 h6 h7 h8 q2 q4 q6 q8 hi
  step as ⟨i9, h9⟩
  step as ⟨i10, h10⟩
  have hidx : i10.val < 640 := by omega
  step as ⟨i11, h11⟩
  replace h11 := get_uent h11
  obtain ⟨e1, e2, e3⟩ := he _ hidx
  rw [← h11] at e1 e2 e3
  have hprod : i11.val * f.val < 2 ^ 64 := by
    rcases Nat.eq_zero_or_pos i10.val with h0 | h0
    · have hrp : 0 < r.val := by omega
      calc i11.val * f.val ≤ 2 ^ 32 * (2 ^ 32 - 1) := Nat.mul_le_mul e1 (by have := p2 hrp; omega)
        _ < _ := by norm_num
    · calc i11.val * f.val ≤ (2 ^ 32 - 1) * 2 ^ 32 := Nat.mul_le_mul (by have := e2 h0; omega) p1
        _ < _ := by norm_num
  step with times_spec as ⟨i12, h12⟩
  step as ⟨q, hq⟩
  have hq' : q.val = i11.val * f.val / 2 ^ 32 := by rw [hq, h12]; norm_num
  refine ⟨by omega, ?_⟩
  have hy' : (y.val : ℝ) / 2 ^ 32 = (i10.val : ℝ) / 16 + (r.val : ℝ) / 2 ^ 32 := by
    have : y.val = 268435456 * i10.val + r.val := by omega
    rw [this]; push_cast; ring
  rw [hy', neg_add, Real.exp_add]
  have hE1 : Real.exp (-((i10.val : ℝ) / 16)) ≤ 1 := Real.exp_le_one_iff.mpr (neg_nonpos.mpr (by positivity))
  have := prod_err (M := 2 ^ 32) (m := 2 ^ 32) (by norm_num) (by norm_num) p1 (Real.exp_pos _).le hE1 e3 p3
  rw [← hq'] at this
  refine this.trans ?_
  norm_num

theorem quotient_loop_spec (a : ℕ) (b q r : U64) (i : I32) (hi : 0 ≤ i.val ∧ i.val ≤ 3) (hb0 : 0 < b.val) (hb : b.val < 2 ^ 53)
    (h : q.val * b.val + r.val = a * 2048 ^ i.val.toNat) (hr : r.val < b.val) (hq : q.val < 6 * 2048 ^ i.val.toNat) :
    rough.quotient_loop b q r i ⦃ (z : U64) => z.val = a * 2 ^ 33 / b.val ⦄ := by
  unfold rough.quotient_loop
  split
  · rename_i hlt
    have hlt' : i.val < 3 := by scalar_tac
    have hq2 : q.val < 6 * 2048 ^ 2 := hq.trans_le (Nat.mul_le_mul_left _ (Nat.pow_le_pow_right (by norm_num) (by omega)))
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    have h3' : i3.val < 2048 := by
      rw [h3, Nat.div_lt_iff_lt_mul hb0]; omega
    step as ⟨q1, hq1⟩
    step as ⟨r1, hr1⟩
    step as ⟨i4, h4⟩
    have e : i4.val.toNat = i.val.toNat + 1 := by omega
    apply quotient_loop_spec a b q1 r1 i4 (by omega) hb0 hb
    · rw [e, pow_succ, ← mul_assoc, ← h, hq1, hr1, h1, h3]
      have := Nat.div_add_mod i2.val b.val
      calc (q.val * 2048 + i2.val / b.val) * b.val + i2.val % b.val = q.val * 2048 * b.val + (b.val * (i2.val / b.val) + i2.val % b.val) := by ring
        _ = _ := by rw [this, h2]; ring
    · rw [hr1]; exact Nat.mod_lt _ hb0
    · rw [e, pow_succ]; omega
  · rename_i hge
    have : i.val.toNat = 3 := by scalar_tac
    simp only [WP.spec_ok]
    rw [this] at h
    symm
    rw [Nat.div_eq_iff hb0]
    norm_num at h ⊢
    generalize q.val * b.val = t at *
    omega
termination_by (3 - i.val).toNat
decreasing_by omega

/-- `quotient` is a / b, cut to 33 binary places. -/
theorem quotient_spec (a b : U64) (hb0 : 0 < b.val) (hb : b.val < 2 ^ 53) (hab : a.val < 6 * b.val) :
    rough.quotient a b ⦃ (z : U64) => z.val = a.val * 2 ^ 33 / b.val ⦄ := by
  unfold rough.quotient
  step as ⟨q, hq⟩
  step as ⟨r, hr⟩
  apply quotient_loop_spec a.val b q r 0#i32 (by simp) hb0 hb
  · have : (0#i32 : I32).val.toNat = 0 := by simp
    rw [this, pow_zero, mul_one, hq, hr, mul_comm]; exact Nat.div_add_mod _ _
  · rw [hr]; exact Nat.mod_lt _ hb0
  · have : (0#i32 : I32).val.toNat = 0 := by simp
    rw [this, pow_zero, mul_one, hq, Nat.div_lt_iff_lt_mul hb0]; exact hab

/-! ## Two partials -/

/-- What the ear makes of two partials z critical bandwidths apart, up to a factor: nothing at 0, most near 0.22, nothing far out. -/
def phi (z : ℝ) : ℝ := Real.exp (-(3.5 * z)) - Real.exp (-(5.75 * z))

/-- How far apart two frequencies in hertz are, in the units of `phi`. -/
def apartR (f g : ℝ) : ℝ := 0.24 / (0.021 * min f g + 19) * |f - g|

/-- The roughness of two partials: Sethares's formula, for frequencies f and g in hertz and loudness v and w from 0 to 1. -/
def pairR (f v g w : ℝ) : ℝ := if f = 0 ∨ g = 0 then 0 else v * w * phi (apartR f g)

theorem exp_lip {a b : ℝ} (ha : 0 ≤ a) (hab : a ≤ b) : 0 ≤ Real.exp (-a) - Real.exp (-b) ∧ Real.exp (-a) - Real.exp (-b) ≤ b - a := by
  have h1 : Real.exp (-b) ≤ Real.exp (-a) := Real.exp_le_exp.mpr (by linarith)
  have h2 : Real.exp (-b) = Real.exp (-a) * Real.exp (-(b - a)) := by rw [← Real.exp_add]; congr 1; ring
  have h3 := Real.add_one_le_exp (-(b - a))
  have h4 : Real.exp (-a) ≤ 1 := Real.exp_le_one_iff.mpr (by linarith)
  have h5 := Real.exp_pos (-a)
  refine ⟨by linarith, ?_⟩
  have h6 : Real.exp (-a) * (-(b - a) + 1) ≤ Real.exp (-b) := by rw [h2]; exact mul_le_mul_of_nonneg_left h3 h5.le
  nlinarith

theorem phi_range {z : ℝ} (hz : 0 ≤ z) : 0 ≤ phi z ∧ phi z ≤ 1 := by
  unfold phi
  have h1 := (exp_lip (a := 3.5 * z) (b := 5.75 * z) (by positivity) (by linarith)).1
  have h2 : Real.exp (-(3.5 * z)) ≤ 1 := Real.exp_le_one_iff.mpr (by linarith)
  have h3 := Real.exp_pos (-(5.75 * z))
  exact ⟨h1, by linarith⟩

theorem phi_lip {z z' : ℝ} (hz : 0 ≤ z) (hz' : 0 ≤ z') : |phi z - phi z'| ≤ 5.75 * |z - z'| := by
  wlog h : z ≤ z' generalizing z z'
  · rw [abs_sub_comm, abs_sub_comm z]; exact this hz' hz (by linarith)
  have h1 := exp_lip (a := 3.5 * z) (b := 3.5 * z') (by positivity) (by linarith)
  have h2 := exp_lip (a := 5.75 * z) (b := 5.75 * z') (by positivity) (by linarith)
  rw [abs_sub_comm z, abs_of_nonneg (by linarith : 0 ≤ z' - z)]
  unfold phi
  rw [abs_le]; constructor <;> linarith [h1.1, h1.2, h2.1, h2.2]

/-- Six units out, less than a billionth is left. -/
theorem phi_far {z : ℝ} (hz : 6 ≤ z) : phi z ≤ 1 / 10 ^ 9 := by
  unfold phi
  have h1 : Real.exp (-(3.5 * z)) ≤ Real.exp (-((21 : ℕ) * 1 : ℝ)) := Real.exp_le_exp.mpr (by push_cast; linarith)
  have h2 : Real.exp ((21 : ℕ) * 1 : ℝ) = Real.exp 1 ^ 21 := Real.exp_natCast_mul 21 1
  have h3 : (2.7 : ℝ) ^ 21 ≤ Real.exp 1 ^ 21 := by gcongr; have := Real.exp_one_gt_d9; linarith
  have h4 : Real.exp (-((21 : ℕ) * 1 : ℝ)) ≤ 1 / 10 ^ 9 := by
    rw [Real.exp_neg, h2, inv_eq_one_div]
    apply one_div_le_one_div_of_le (by positivity)
    exact le_trans (by norm_num) h3
  linarith [Real.exp_pos (-(5.75 * z))]

theorem apartR_nonneg {f g : ℝ} (hf : 0 ≤ f) (hg : 0 ≤ g) : 0 ≤ apartR f g := by
  unfold apartR; have := le_min hf hg; positivity

/-- The distance in the code's whole numbers. -/
theorem apart_nat {f g low apart ov un : ℕ} (hl : low = min f g) (ha : (apart : ℝ) = |(f : ℝ) - g|) (ho : ov = 240 * apart)
    (hu : un = 21 * low + 19000 * 2 ^ 32) : (ov : ℝ) / un = apartR (f / 2 ^ 32) (g / 2 ^ 32) := by
  unfold apartR
  have e1 : min ((f : ℝ) / 2 ^ 32) ((g : ℝ) / 2 ^ 32) = (low : ℝ) / 2 ^ 32 := by
    rw [hl, Nat.cast_min, min_div_div_right (by positivity)]
  have e2 : |(f : ℝ) / 2 ^ 32 - g / 2 ^ 32| = (apart : ℝ) / 2 ^ 32 := by
    rw [ha, ← sub_div, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)]
  rw [e1, e2, ho, hu]
  push_cast
  have : (0 : ℝ) < 21 * low + 19000 * 2 ^ 32 := by positivity
  field_simp
  ring

/-- Cutting z to whole numbers and taking the difference of the two exponentials: the sum of all that is lost on the way. -/
theorem phi_code {z : ℝ} {Z y1 y2 p q r : ℕ} (hz : 0 ≤ z) (h1 : (Z : ℝ) ≤ z * 2 ^ 33) (h2 : z * 2 ^ 33 < Z + 1) (hy1 : y1 = Z * 7 / 4) (hy2 : y2 = Z * 23 / 8)
    (hp : 0 < y1 → |(p : ℝ) / 2 ^ 32 - Real.exp (-((y1 : ℝ) / 2 ^ 32))| ≤ 3.6 / 2 ^ 32)
    (hq : 0 < y2 → |(q : ℝ) / 2 ^ 32 - Real.exp (-((y2 : ℝ) / 2 ^ 32))| ≤ 3.6 / 2 ^ 32)
    (h0 : Z = 0 → p = q) (hr : r = p - q) : |(r : ℝ) / 2 ^ 32 - phi z| ≤ 11.1 / 2 ^ 32 := by
  have hph := (phi_range hz).1
  rcases Nat.eq_zero_or_pos Z with hZ | hZ
  · rw [h0 hZ, Nat.sub_self] at hr
    subst hr
    have h3 := phi_lip hz le_rfl
    have h4 : phi 0 = 0 := by simp [phi]
    rw [h4, sub_zero, sub_zero, abs_of_nonneg hz, abs_of_nonneg hph] at h3
    subst hZ
    rw [Nat.cast_zero, zero_div, zero_sub, abs_neg, abs_of_nonneg hph]
    norm_num at h2 ⊢; linarith
  · have f1 := ndiv_real (Z * 7) (d := 4) (by norm_num)
    have f2 := ndiv_real (Z * 23) (d := 8) (by norm_num)
    rw [← hy1] at f1
    rw [← hy2] at f2
    push_cast at f1 f2
    have g1 := hp (by omega)
    have g2 := hq (by omega)
    have l1 := exp_lip (a := (y1 : ℝ) / 2 ^ 32) (b := 3.5 * z) (by positivity) (by rw [div_le_iff₀ (by positivity)]; norm_num at h1 ⊢; linarith [f1.1])
    have l2 := exp_lip (a := (y2 : ℝ) / 2 ^ 32) (b := 5.75 * z) (by positivity) (by rw [div_le_iff₀ (by positivity)]; norm_num at h1 ⊢; linarith [f2.1])
    have m1 : 3.5 * z - (y1 : ℝ) / 2 ^ 32 ≤ 2.75 / 2 ^ 32 := by
      rw [sub_le_iff_le_add, ← add_div, le_div_iff₀ (by positivity)]; norm_num at h2 ⊢; linarith [f1.2]
    have m2 : 5.75 * z - (y2 : ℝ) / 2 ^ 32 ≤ 3.875 / 2 ^ 32 := by
      rw [sub_le_iff_le_add, ← add_div, le_div_iff₀ (by positivity)]; norm_num at h2 ⊢; linarith [f2.2]
    unfold phi at hph ⊢
    rw [abs_le] at g1 g2
    have key : |((p : ℝ) - q) / 2 ^ 32 - (Real.exp (-(3.5 * z)) - Real.exp (-(5.75 * z)))| ≤ 11.1 / 2 ^ 32 := by
      rw [abs_le, sub_div]
      clear hp hq
      generalize Real.exp (-((y1 : ℝ) / 2 ^ 32)) = A at *
      generalize Real.exp (-((y2 : ℝ) / 2 ^ 32)) = B at *
      generalize Real.exp (-(3.5 * z)) = C at *
      generalize Real.exp (-(5.75 * z)) = D at *
      constructor <;> norm_num at * <;> linarith [g1.1, g1.2, g2.1, g2.2, l1.1, l1.2, l2.1, l2.2]
    rcases le_total q p with hqp | hqp
    · rw [hr, Nat.cast_sub hqp]; exact key
    · have : p - q = 0 := by omega
      rw [hr, this, Nat.cast_zero, zero_div, zero_sub, abs_neg, abs_of_nonneg hph]
      rw [abs_le] at key
      have hqpR : ((p : ℝ) - q) / 2 ^ 32 ≤ 0 := by
        apply div_nonpos_of_nonpos_of_nonneg _ (by positivity); have : (p : ℝ) ≤ q := by exact_mod_cast hqp
        linarith
      linarith [key.1]

/-- `pair` against the formula at the very numbers it is given: right to less than 14 parts in 2^32, and never more than 1. -/
theorem pair_spec (e : Array U64 640#usize) (f v g w : U64) (he : FadesOk e) (hf : f.val < 2 ^ 46) (hg : g.val < 2 ^ 46)
    (hv : v.val ≤ 2 ^ 31) (hw : w.val ≤ 2 ^ 31) :
    rough.pair e f v g w ⦃ (r : U64) => r.val ≤ 2 ^ 48 ∧ (f.val = 0 ∨ g.val = 0 → r.val = 0) ∧
      |(r.val : ℝ) / 2 ^ 48 - pairR (f.val / 2 ^ 32) (v.val / 2 ^ 31) (g.val / 2 ^ 32) (w.val / 2 ^ 31)| ≤ 14 / 2 ^ 32 ⦄ := by
  unfold rough.pair
  have p0 : ∀ x : U64, x.val = 0 → ((x.val : ℝ) / 2 ^ 32 = 0) := by intro x hx; rw [hx]; simp
  split
  · rename_i h
    have h' : f.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨by simp, fun _ => by simp, ?_⟩
    rw [pairR, ite_eq_left (Or.inl (p0 _ h'))]; norm_num
  split
  · rename_i h
    have h' : g.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨by simp, fun _ => by simp, ?_⟩
    rw [pairR, ite_eq_left (Or.inr (p0 _ h'))]; norm_num
  rename_i hf0 hg0
  have hf0' : 0 < f.val := by scalar_tac
  have hg0' : 0 < g.val := by scalar_tac
  have hlow : (if f < g then ok f else ok g : Result U64) ⦃ (l : U64) => l.val = min f.val g.val ⦄ := by
    split <;> simp only [WP.spec_ok] <;> scalar_tac
  have hapart : (if f < g then g - f else f - g : Result U64) ⦃ (l : U64) => (l.val : ℝ) = |(f.val : ℝ) - g.val| ∧ l.val < 2 ^ 46 ⦄ := by
    split
    · rename_i h
      have h' : f.val < g.val := by scalar_tac
      step as ⟨l, hl⟩
      refine ⟨?_, by omega⟩
      have : (f.val : ℝ) < g.val := by exact_mod_cast h'
      rw [hl, Nat.cast_sub h'.le, abs_sub_comm, abs_of_pos (by linarith)]
    · rename_i h
      have h' : g.val ≤ f.val := by scalar_tac
      step as ⟨l, hl⟩
      refine ⟨?_, by omega⟩
      have : (g.val : ℝ) ≤ f.val := by exact_mod_cast h'
      rw [hl, Nat.cast_sub h', abs_of_nonneg (by linarith)]
  step with hlow as ⟨low, hl⟩
  step with hapart as ⟨apart, ha, ha46⟩
  have hl46 : low.val < 2 ^ 46 := by omega
  step as ⟨ov, ho⟩
  step as ⟨i, hi⟩
  step as ⟨un, hu⟩
  step as ⟨i1, h1⟩
  have hu' : un.val = 21 * low.val + 19000 * 2 ^ 32 := by omega
  have hz := apart_nat hl ha ho hu'
  have hR : pairR (f.val / 2 ^ 32) (v.val / 2 ^ 31) (g.val / 2 ^ 32) (w.val / 2 ^ 31)
      = (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) * phi ((ov.val : ℝ) / un.val) := by
    rw [hz, pairR, ite_eq_right]
    have hfR : (0 : ℝ) < f.val := by exact_mod_cast hf0'
    have hgR : (0 : ℝ) < g.val := by exact_mod_cast hg0'
    push Not
    constructor <;> positivity
  rw [hR]
  have hu0 : 0 < un.val := by omega
  have huR : (0 : ℝ) < un.val := by exact_mod_cast hu0
  set z : ℝ := (ov.val : ℝ) / un.val with hzdef
  have hz0 : 0 ≤ z := by positivity
  have hV0 : (0 : ℝ) ≤ (v.val : ℝ) / 2 ^ 31 := by positivity
  have hW0 : (0 : ℝ) ≤ (w.val : ℝ) / 2 ^ 31 := by positivity
  have hV1 : (v.val : ℝ) / 2 ^ 31 ≤ 1 := by rw [div_le_one (by positivity)]; exact_mod_cast hv
  have hW1 : (w.val : ℝ) / 2 ^ 31 ≤ 1 := by rw [div_le_one (by positivity)]; exact_mod_cast hw
  have hnz : ¬ (f.val = 0 ∨ g.val = 0) := by omega
  split
  · rename_i h
    have h' : 6 * un.val ≤ ov.val := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨by simp, fun _ => by simp, ?_⟩
    have h6 : 6 ≤ z := by rw [hzdef, le_div_iff₀ huR]; exact_mod_cast h'
    have := phi_far h6
    have h7 := (phi_range hz0).1
    have h8 : (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) ≤ 1 := by nlinarith
    have h9 : 0 ≤ (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) * phi z := by positivity
    have h10 : (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) * phi z ≤ 1 * phi z := mul_le_mul_of_nonneg_right h8 h7
    rw [show (0#u64 : U64).val = 0 from rfl, Nat.cast_zero, zero_div, zero_sub, abs_neg, abs_of_nonneg h9]
    norm_num at this h10 ⊢; linarith
  rename_i h
  have h' : ov.val < 6 * un.val := by scalar_tac
  step with quotient_spec ov un hu0 (by omega) h' as ⟨Z, hZ⟩
  have hZ48 : Z.val < 6 * 2 ^ 33 := by
    rw [hZ, Nat.div_lt_iff_lt_mul hu0]; omega
  have fz := ndiv_real (ov.val * 2 ^ 33) hu0
  rw [← hZ, Nat.cast_mul, Nat.cast_pow, Nat.cast_ofNat, show (ov.val : ℝ) * 2 ^ 33 / un.val = z * 2 ^ 33 by rw [hzdef]; ring] at fz
  clear_value z
  clear hZ hz hR ho hi hu hu' h1 ha hl
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step with spec_eq (fade_spec e i3 he (by omega)) as ⟨p, p1, p2, p3⟩
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  step with spec_eq (fade_spec e i5 he (by omega)) as ⟨q, q1, q2, q3⟩
  have hd : (if p > q then p - q else ok 0#u64 : Result U64) ⦃ (l : U64) => l.val = p.val - q.val ⦄ := by
    split
    · step as ⟨l, hl⟩
      exact hl
    · simp only [WP.spec_ok]; scalar_tac
  step with hd as ⟨r, hr⟩
  have hphi := phi_code (z := z) (Z := Z.val) (y1 := i3.val) (y2 := i5.val) (p := p.val) (q := q.val) (r := r.val) hz0 fz.1 fz.2 (by rw [h3, h2])
    (by rw [h5, h4]) (fun _ => p3) (fun _ => q3) (by
      intro h0
      have : i3 = i5 := by scalar_tac
      rw [this, q1] at p1
      have p1' : q = p := by simpa using p1
      rw [p1']) hr
  have hvw : v.val * w.val ≤ 2 ^ 31 * 2 ^ 31 := Nat.mul_le_mul hv hw
  step with times_spec as ⟨i6, h6⟩
  step as ⟨i7, h7⟩
  have h7' : i7.val = v.val * w.val / 2 ^ 31 := by rw [h7, h6]; norm_num
  have h7b : i7.val ≤ 2 ^ 31 := by omega
  have hr32 : r.val ≤ 2 ^ 32 := by omega
  have h7r : i7.val * r.val ≤ 2 ^ 31 * 2 ^ 32 := Nat.mul_le_mul h7b hr32
  step with times_spec as ⟨i8, h8⟩
  step as ⟨o, ho⟩
  have ho' : o.val = i7.val * r.val / 2 ^ 15 := by rw [ho, h8]; norm_num
  refine ⟨by omega, fun h => absurd h hnz, ?_⟩
  have a1 := prod_err (M := 2 ^ 31) (a := v.val) (b := w.val) (α := (v.val : ℝ) / 2 ^ 31) (β := (w.val : ℝ) / 2 ^ 31) (m := 2 ^ 31) (ea := 0) (eb := 0) (by norm_num) (by norm_num) hw hV0 hV1 (by simp) (by simp)
  rw [← h7'] at a1
  have fo := ndiv_real (i7.val * r.val) (d := 2 ^ 15) (by norm_num)
  rw [← ho', Nat.cast_mul, Nat.cast_pow, Nat.cast_ofNat] at fo
  have hph := phi_range hz0
  have hI1 : (i7.val : ℝ) / 2 ^ 31 ≤ 1 := by rw [div_le_one (by positivity)]; exact_mod_cast h7b
  have hI0 : (0 : ℝ) ≤ (i7.val : ℝ) / 2 ^ 31 := by positivity
  set VW : ℝ := (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) with hVW
  have s1 : |((i7.val : ℝ) / 2 ^ 31 - VW) * phi z| ≤ 2 / 2 ^ 32 := by
    rw [abs_mul, abs_of_nonneg hph.1]
    have := abs_nonneg ((i7.val : ℝ) / 2 ^ 31 - VW)
    norm_num at a1 ⊢; nlinarith [hph.1, hph.2]
  have s2 : |(i7.val : ℝ) / 2 ^ 31 * ((r.val : ℝ) / 2 ^ 32 - phi z)| ≤ 11.1 / 2 ^ 32 := by
    rw [abs_mul, abs_of_nonneg hI0]; nlinarith [abs_nonneg ((r.val : ℝ) / 2 ^ 32 - phi z)]
  have s3 : (o.val : ℝ) / 2 ^ 48 ≤ (i7.val : ℝ) / 2 ^ 31 * (r.val / 2 ^ 32) ∧ (i7.val : ℝ) / 2 ^ 31 * (r.val / 2 ^ 32) - 1 / 2 ^ 48 ≤ (o.val : ℝ) / 2 ^ 48 := by
    have e1 : (i7.val : ℝ) / 2 ^ 31 * (r.val / 2 ^ 32) = (i7.val * r.val / 2 ^ 15) / 2 ^ 48 := by ring
    rw [e1, ← sub_div]
    exact ⟨div_le_div_of_nonneg_right fo.1 (by positivity), div_le_div_of_nonneg_right (by linarith [fo.2]) (by positivity)⟩
  rw [abs_le] at s1 s2 ⊢
  constructor <;> norm_num at s1 s2 s3 ⊢ <;> linarith [s1.1, s1.2, s2.1, s2.2, s3.1, s3.2]

/-- A small error in the frequencies makes a smaller one in the roughness. -/
theorem phi_close {F G f g : ℝ} (hF : 0 ≤ F) (hG : 0 ≤ G) (hf : 0 ≤ f) (hg : 0 ≤ g) (h1 : |f - F| ≤ 1 / 10 ^ 8) (h2 : |g - G| ≤ 3 / 10 ^ 8) :
    |phi (apartR f g) - phi (apartR F G)| ≤ 4.2399 / 10 ^ 9 := by
  have z0 := apartR_nonneg hF hG
  have z0' := apartR_nonneg hf hg
  have hm : |min f g - min F G| ≤ 3 / 10 ^ 8 := by
    refine (abs_min_sub_min_le_max f g F G).trans (max_le (h1.trans (by norm_num)) h2)
  have hD : |(|f - g| - |F - G|)| ≤ 4 / 10 ^ 8 := by
    refine (abs_abs_sub_abs_le_abs_sub _ _).trans ?_
    have : f - g - (F - G) = (f - F) - (g - G) := by ring
    rw [this]
    refine (abs_sub _ _).trans ?_
    norm_num at h1 h2 ⊢; linarith
  have m0 : 0 ≤ min F G := le_min hF hG
  have m0' : 0 ≤ min f g := le_min hf hg
  have e1 : (0.021 * min F G + 19) * apartR F G = 0.24 * |F - G| := by
    unfold apartR; field_simp
  have e2 : (0.021 * min f g + 19) * apartR f g = 0.24 * |f - g| := by
    unfold apartR; field_simp
  set z := apartR F G
  set z' := apartR f g
  set U := 0.021 * min F G + 19 with hU
  have hU19 : 19 ≤ U := by rw [hU]; linarith
  have e3 : U * (z' - z) = 0.24 * (|f - g| - |F - G|) - 0.021 * (min f g - min F G) * z' := by
    rw [hU] at e1 ⊢; linear_combination e2 - e1
  have b1 : |U * (z' - z)| ≤ 0.96 / 10 ^ 8 + 0.063 / 10 ^ 8 * z' := by
    rw [e3]
    refine (abs_sub _ _).trans ?_
    rw [abs_mul, abs_mul, abs_mul, abs_of_nonneg z0']
    have := mul_le_mul_of_nonneg_right hm z0'
    norm_num at hD this ⊢; linarith
  rw [abs_mul, abs_of_pos (by linarith : 0 < U)] at b1
  have b2 : 19 * |z' - z| ≤ U * |z' - z| := mul_le_mul_of_nonneg_right hU19 (abs_nonneg _)
  rcases le_total z' 7 with h7 | h7
  · have h3 := phi_lip z0' z0
    norm_num at b1 h3 ⊢; linarith
  · have h6 : 6 ≤ z := by
      have := (abs_le.mp (show |z' - z| ≤ (0.96 / 10 ^ 8 + 0.063 / 10 ^ 8 * z') / 19 by rw [le_div_iff₀ (by norm_num)]; linarith)).2
      norm_num at this; linarith
    have p1 := phi_far h6
    have p2 := phi_far (show 6 ≤ z' by linarith)
    have q1 := (phi_range z0).1
    have q2 := (phi_range z0').1
    rw [abs_le]; constructor <;> norm_num at * <;> linarith

/-- `pair` against the formula at the exact frequencies, when what it is given are those to a few parts in 10^8 of a hertz. One it is given as 0
must be next to nothing. -/
theorem pair_close (e : Array U64 640#usize) (f v g w : U64) {F G : ℝ} (he : FadesOk e) (hf : f.val < 2 ^ 46) (hg : g.val < 2 ^ 46)
    (hv : v.val ≤ 2 ^ 31) (hw : w.val ≤ 2 ^ 31) (hF : 0 < F) (hG : 0 < G) (h1 : |(f.val : ℝ) / 2 ^ 32 - F| ≤ 1 / 10 ^ 8) (h2 : |(g.val : ℝ) / 2 ^ 32 - G| ≤ 3 / 10 ^ 8)
    (h0 : f.val = 0 ∨ g.val = 0 → F ≤ 1 / 10 ^ 7 ∧ G ≤ 1 / 10 ^ 7) :
    rough.pair e f v g w ⦃ (r : U64) => r.val ≤ 2 ^ 48 ∧ |(r.val : ℝ) / 2 ^ 48 - pairR F (v.val / 2 ^ 31) G (w.val / 2 ^ 31)| ≤ 7.5 / 10 ^ 9 ⦄ := by
  apply WP.spec_mono (pair_spec e f v g w he hf hg hv hw)
  intro r ⟨r1, r2, r3⟩
  refine ⟨r1, ?_⟩
  have hV0 : (0 : ℝ) ≤ (v.val : ℝ) / 2 ^ 31 := by positivity
  have hW0 : (0 : ℝ) ≤ (w.val : ℝ) / 2 ^ 31 := by positivity
  have hV1 : (v.val : ℝ) / 2 ^ 31 ≤ 1 := by rw [div_le_one (by positivity)]; exact_mod_cast hv
  have hW1 : (w.val : ℝ) / 2 ^ 31 ≤ 1 := by rw [div_le_one (by positivity)]; exact_mod_cast hw
  have hVW0 := mul_nonneg hV0 hW0
  have hVW1 : (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) ≤ 1 := by nlinarith
  have eR : pairR F (v.val / 2 ^ 31) G (w.val / 2 ^ 31) = (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31) * phi (apartR F G) := by
    rw [pairR, ite_eq_right (by push Not; exact ⟨hF.ne', hG.ne'⟩)]
  rw [eR]
  by_cases hz : f.val = 0 ∨ g.val = 0
  · obtain ⟨g1, g2⟩ := h0 hz
    have a0 := apartR_nonneg hF.le hG.le
    have hph := (phi_range a0).1
    have hl := phi_lip a0 le_rfl
    rw [show phi 0 = 0 by simp [phi], sub_zero, sub_zero, abs_of_nonneg a0, abs_of_nonneg hph] at hl
    have ha : apartR F G ≤ 0.24 / 19 * (1 / 10 ^ 7) := by
      unfold apartR
      have m0 : 0 ≤ min F G := le_min hF.le hG.le
      have hd : |F - G| ≤ 1 / 10 ^ 7 := by rw [abs_le]; constructor <;> linarith
      apply mul_le_mul _ hd (abs_nonneg _) (by norm_num)
      apply div_le_div_of_nonneg_left (by norm_num) (by norm_num) (by linarith)
    rw [r2 hz, Nat.cast_zero, zero_div, zero_sub, abs_neg, abs_of_nonneg (mul_nonneg hVW0 hph)]
    have := mul_le_mul_of_nonneg_right hVW1 hph
    norm_num at ha hl this ⊢; linarith
  · rw [pairR, ite_eq_right (by
      push Not at hz ⊢
      have a1 : (0 : ℝ) < f.val := by exact_mod_cast Nat.pos_of_ne_zero hz.1
      have a2 : (0 : ℝ) < g.val := by exact_mod_cast Nat.pos_of_ne_zero hz.2
      constructor <;> positivity)] at r3
    have hc := phi_close hF.le hG.le (by positivity) (by positivity) h1 h2
    set A := phi ((apartR (f.val / 2 ^ 32) (g.val / 2 ^ 32)))
    set B := phi (apartR F G)
    set VW := (v.val : ℝ) / 2 ^ 31 * (w.val / 2 ^ 31)
    have s : |VW * (A - B)| ≤ 4.2399 / 10 ^ 9 := by
      rw [abs_mul, abs_of_nonneg hVW0]; nlinarith [abs_nonneg (A - B)]
    have e1 : (r.val : ℝ) / 2 ^ 48 - VW * B = ((r.val : ℝ) / 2 ^ 48 - VW * A) + VW * (A - B) := by ring
    rw [e1]
    refine (abs_add_le _ _).trans ?_
    norm_num at r3 s ⊢; linarith

/-! ## The partials of a key -/

/-- Partial k of key n in hertz, on an ideal stiff string of inharmonicity B whose first partial is in equal temperament at A4 = a. -/
def stiffR (a B : ℝ) (n k : ℕ) : ℝ := a * 2 ^ (((n : ℝ) - 48) / 12) * k * Real.sqrt ((1 + k ^ 2 * B) / (1 + B))

/-- The same in cents, the way the code works it out. -/
theorem stiffR_cents {a B : ℝ} (hB : 0 ≤ B) (n k : ℕ) :
    stiffR a B n k = shiftR (a * k) (((n : ℝ) - 48) * 100 + (pOff B (k ^ 2) - pOff B 1)) := by
  have h1 : 0 < 1 + (k : ℝ) ^ 2 * B := by positivity
  have h2 : 0 < 1 + B := by positivity
  unfold stiffR shiftR pOff
  have e : (((n : ℝ) - 48) * 100 + (600 * Real.logb 2 (1 + k ^ 2 * B) - 600 * Real.logb 2 (1 + 1 * B))) / 1200
      = ((n : ℝ) - 48) / 12 + Real.logb 2 ((1 + k ^ 2 * B) / (1 + B)) * (1 / 2) := by
    rw [one_mul, Real.logb_div h1.ne' h2.ne']; ring
  rw [e, Real.rpow_add (by norm_num), Real.rpow_mul (by norm_num), Real.rpow_logb (by norm_num) (by norm_num) (by positivity), ← Real.sqrt_eq_rpow]
  ring

theorem stiffR_formula {a B : ℝ} (hB : 0 ≤ B) (n k : ℕ) :
    stiffR a B n k = a * k * 2 ^ (((((n : ℝ) - 48) * 100) + 600 * Real.logb 2 ((1 + k ^ 2 * B) / (1 + B))) / 1200) := by
  have h1 : 0 < 1 + (k : ℝ) ^ 2 * B := by positivity
  have h2 : 0 < 1 + B := by positivity
  rw [stiffR_cents hB, Real.logb_div h1.ne' h2.ne']
  unfold shiftR pOff
  rw [one_mul]; congr 3; ring

/-- At least k times the first partial and at most k² times. -/
theorem stiffR_range {a B : ℝ} (ha : 0 ≤ a) (hB : 0 ≤ B) (n : ℕ) {k : ℕ} (hk : 1 ≤ k) :
    a * 2 ^ (((n : ℝ) - 48) / 12) * k ≤ stiffR a B n k ∧ stiffR a B n k ≤ a * 2 ^ (((n : ℝ) - 48) / 12) * k ^ 2 := by
  have hkR : (1 : ℝ) ≤ k := by exact_mod_cast hk
  have h2 : 0 < 1 + B := by positivity
  have hP := two_rpow_pos (((n : ℝ) - 48) / 12)
  have l : 1 ≤ Real.sqrt ((1 + k ^ 2 * B) / (1 + B)) := by
    rw [Real.one_le_sqrt, one_le_div h2]; nlinarith [mul_nonneg (by nlinarith : (0 : ℝ) ≤ k ^ 2 - 1) hB]
  have u : Real.sqrt ((1 + k ^ 2 * B) / (1 + B)) ≤ k := by
    rw [Real.sqrt_le_left (by linarith), div_le_iff₀ h2]; nlinarith
  have hc : 0 ≤ a * 2 ^ (((n : ℝ) - 48) / 12) * k := by positivity
  unfold stiffR
  constructor
  · nlinarith
  · calc _ ≤ a * 2 ^ (((n : ℝ) - 48) / 12) * k * k := mul_le_mul_of_nonneg_left u hc
      _ = _ := by ring

/-- A whole number of 2^-32 hertz that stands for the frequency X: at most one part in 2^41 off, and cut to a whole unit. -/
def Near (f : ℕ) (X : ℝ) : Prop := (f : ℝ) / 2 ^ 32 ≤ X * (1 + 1 / 2 ^ 41) ∧ X * (1 - 1 / 2 ^ 41) - 1 / 2 ^ 32 < (f : ℝ) / 2 ^ 32

theorem two_rpow_small {x : ℝ} (h : |x| ≤ 2.4 / 2 ^ 32) : 1 - 3.3 / 10 ^ 13 ≤ (2 : ℝ) ^ (x / 1200) ∧ (2 : ℝ) ^ (x / 1200) ≤ 1 + 3.3 / 10 ^ 13 := by
  rw [Real.rpow_def_of_pos (by norm_num)]
  have l1 := Real.log_two_lt_d9
  have l0 : 0 < Real.log 2 := Real.log_pos (by norm_num)
  set y := Real.log 2 * (x / 1200) with hy
  have hy1 : |y| ≤ 3.24 / 10 ^ 13 := by
    rw [hy, abs_mul, abs_of_pos l0, abs_div, abs_of_pos (by norm_num : (0 : ℝ) < 1200)]
    calc Real.log 2 * (|x| / 1200) ≤ 0.6931471808 * (2.4 / 2 ^ 32 / 1200) := by gcongr
      _ ≤ _ := by norm_num
  have h5 := Real.abs_exp_sub_one_sub_id_le (x := y) (hy1.trans (by norm_num))
  have h6 : y ^ 2 ≤ 1 / 10 ^ 20 := by
    rw [← sq_abs]; calc |y| ^ 2 ≤ (3.24 / 10 ^ 13) ^ 2 := by gcongr
      _ ≤ _ := by norm_num
  rw [abs_le] at h5 hy1
  constructor <;> norm_num at * <;> linarith [h5.1, h5.2, hy1.1, hy1.2]

/-- What `shift_cents` gives for cents that are themselves a little off. -/
theorem near_of_shift {f o : ℕ} {a c C : ℝ} (ha : (f : ℝ) = a * 2 ^ 32) (ha0 : 0 ≤ a) (hc : |c - C| ≤ 2.4 / 2 ^ 32) (h1 : (o : ℝ) ≤ shiftR f c)
    (h2 : shiftR f c * (1 - 1 / 2 ^ 43) - 1 < o) : Near o (shiftR a C) := by
  have hs := two_rpow_small hc
  have e : shiftR f c = shiftR a C * 2 ^ 32 * 2 ^ ((c - C) / 1200) := by
    unfold shiftR; rw [ha]
    have : (2 : ℝ) ^ (c / 1200) = 2 ^ (C / 1200) * 2 ^ ((c - C) / 1200) := by rw [← Real.rpow_add (by norm_num)]; congr 1; ring
    rw [this]; ring
  have hX : 0 ≤ shiftR a C := mul_nonneg ha0 (two_rpow_pos _).le
  rw [e] at h1 h2
  set X := shiftR a C
  set q := (2 : ℝ) ^ ((c - C) / 1200)
  constructor
  · rw [div_le_iff₀ (by positivity)]
    calc (o : ℝ) ≤ X * 2 ^ 32 * q := h1
      _ ≤ X * 2 ^ 32 * (1 + 1 / 2 ^ 41) := by apply mul_le_mul_of_nonneg_left _ (by positivity); refine hs.2.trans (by norm_num)
      _ = _ := by ring
  · rw [lt_div_iff₀ (by positivity), sub_mul, one_div_mul_cancel (by positivity)]
    refine lt_of_le_of_lt ?_ h2
    have : X * 2 ^ 32 * (1 - 1 / 2 ^ 41) ≤ X * 2 ^ 32 * (q * (1 - 1 / 2 ^ 43)) := by
      apply mul_le_mul_of_nonneg_left _ (by positivity)
      have := mul_le_mul_of_nonneg_right hs.1 (by norm_num : (0 : ℝ) ≤ 1 - 1 / 2 ^ 43)
      refine le_trans (by norm_num) this
    linarith

theorem repeat_uent {n : Usize} (i : ℕ) : uent (Array.repeat n 0#u64) i = 0 := by
  unfold uent
  by_cases h : i < n.val
  · rw [get_eq (by simpa using h)]; simp
  · rw [getElem!_neg _ _ (by simpa using h)]; rfl

/-- What `tone` makes of a key: the first c partials, each to one part in 2^41, and then nothing. -/
def ToneOk (t : Array U64 16#usize) (X : ℕ → ℝ) (c : ℕ) : Prop :=
  (∀ i < c, Near (uent t i) (X (i + 1)) ∧ uent t i ≤ 12000 * 2 ^ 32) ∧ ∀ i < 16, c ≤ i → uent t i = 0

/-- Where the partials end: after the c-th, when there are enough or the next is above 12,000 Hz. None of the c is above it. All to one part in
2^40, which is a hundred-millionth of a hertz. -/
def EndsAt (X : ℕ → ℝ) (count c : ℕ) : Prop :=
  c ≤ count ∧ (∀ k, 1 ≤ k → k ≤ c → X k ≤ 12000 * (1 + 1 / 2 ^ 40)) ∧ (c < count → 12000 * (1 - 1 / 2 ^ 40) < X (c + 1))

theorem kept_low {t : Array U64 16#usize} {X : ℕ → ℝ} {c : ℕ} (h : ToneOk t X c) : ∀ k, 1 ≤ k → k ≤ c → X k ≤ 12000 * (1 + 1 / 2 ^ 40) := by
  intro k h1 h2
  obtain ⟨n1, n2⟩ := h.1 (k - 1) (by omega)
  rw [show k - 1 + 1 = k by omega] at n1
  have h3 : (uent t (k - 1) : ℝ) / 2 ^ 32 ≤ 12000 := by rw [div_le_iff₀ (by positivity)]; exact_mod_cast n2
  have h4 := n1.2
  norm_num at h3 h4 ⊢; linarith

theorem tone_loop_spec (b a4 : U64) (n : ℕ) (count : Usize) (t : Array U64 16#usize) (at' : I64) (i : Usize) (hb : b.val ≤ 2 ^ 48) (ha : a4.val < 2 ^ 42)
    (hn : n < 88) (hc : count.val ≤ 16) (hi : i.val ≤ count.val) (hat : |(at'.val : ℝ) - (((n : ℝ) - 48) * 100 - pOff (bR b) 1) * 2 ^ 32| < 1.2) (hat2 : |at'.val| < 2 ^ 46)
    (ht : ToneOk t (stiffR (a4.val / 2 ^ 32) (bR b) n) i.val) :
    rough.tone_loop b a4 count t at' i ⦃ t' => ∃ c, EndsAt (stiffR (a4.val / 2 ^ 32) (bR b) n) count.val c ∧ ToneOk t' (stiffR (a4.val / 2 ^ 32) (bR b) n) c ⦄ := by
  have hB0 : 0 ≤ bR b := by unfold bR; positivity
  unfold rough.tone_loop
  split
  · rename_i hlt
    have hlt' : i.val < count.val := by scalar_tac
    step as ⟨i1, h1⟩
    step as ⟨k, hk⟩
    have hk' : k.val = i.val + 1 := by omega
    have hak : a4.val * k.val ≤ 2 ^ 42 * 16 := Nat.mul_le_mul (by omega) (by omega)
    step as ⟨i2, h2⟩
    step as ⟨i3, h3, h3b⟩
    rw [abs_lt] at h3 hat2
    step as ⟨i4, h4⟩
    have hkR1 : (1 : ℝ) ≤ k.val := by exact_mod_cast (by omega : 1 ≤ k.val)
    have hkR16 : (k.val : ℝ) ≤ 16 := by exact_mod_cast (by omega : k.val ≤ 16)
    set C : ℝ := ((n : ℝ) - 48) * 100 + (pOff (bR b) (k.val ^ 2) - pOff (bR b) 1) with hC
    have hcents : |(i4.val : ℝ) / 2 ^ 32 - C| ≤ 2.4 / 2 ^ 32 := by
      rw [h4]; push_cast
      rw [abs_lt] at hat h3b
      rw [abs_le]
      constructor
      · rw [le_sub_iff_add_le, le_div_iff₀ (by positivity)]; norm_num at *; linarith [hat.1, h3b.1]
      · rw [sub_le_iff_le_add, div_le_iff₀ (by positivity)]; norm_num at *; linarith [hat.2, h3b.2]
    have p1 := pOff_mono hB0 (by norm_num : (0 : ℝ) ≤ 1) le_rfl (by nlinarith : (1 : ℝ) ≤ (k.val : ℝ) ^ 2)
    have p2 := pOff_le b hb (k := (k.val : ℝ) ^ 2) (by positivity) (by nlinarith)
    have p3 := pOff_nonneg hB0 (by norm_num : (0 : ℝ) ≤ 1)
    have hnR : (n : ℝ) ≤ 87 := by exact_mod_cast Nat.le_of_lt_succ hn
    have hnR0 : (0 : ℝ) ≤ n := Nat.cast_nonneg _
    have hbig : |i4.val| < 12000 * 2 ^ 32 := by
      have : |(i4.val : ℝ)| < 12000 * 2 ^ 32 := by
        rw [abs_le] at hcents
        rw [abs_lt]
        have q1 := hcents.1
        have q2 := hcents.2
        rw [le_sub_iff_add_le, le_div_iff₀ (by positivity)] at q1
        rw [sub_le_iff_le_add, div_le_iff₀ (by positivity)] at q2
        constructor <;> norm_num at q1 q2 ⊢ <;> linarith
      exact_mod_cast this
    step with shift_cents_spec i2 i4 (by omega) hbig as ⟨x, o, hx, o1, o2, o3⟩
    subst hx
    have hnear : Near o.val (stiffR (a4.val / 2 ^ 32) (bR b) n k.val) := by
      rw [stiffR_cents hB0]
      exact near_of_shift (by rw [h2]; push_cast; ring) (by positivity) hcents o2 o3
    simp only
    split
    · rename_i hgt
      have hgt' : 12000 * 2 ^ 32 < o.val := by scalar_tac
      simp only [WP.spec_ok]
      refine ⟨i.val, ⟨hi, kept_low ht, fun _ => ?_⟩, ht⟩
      rw [← hk']
      have h5 : (12000 : ℝ) < (o.val : ℝ) / 2 ^ 32 := by rw [lt_div_iff₀ (by positivity)]; exact_mod_cast hgt'
      have h6 := hnear.1
      norm_num at h5 h6 ⊢; linarith
    · rename_i hle
      have hle' : o.val ≤ 12000 * 2 ^ 32 := by scalar_tac
      step as ⟨a, ha'⟩
      step as ⟨i5, h5⟩
      have hs := set_uent t i o (by simp; omega)
      rw [← ha'] at hs
      apply tone_loop_spec b a4 n count a at' i5 hb ha hn hc (by omega) hat (by rw [abs_lt]; exact hat2)
      constructor
      · intro m hm
        rw [hs]
        by_cases h : m = i.val
        · rw [ite_eq_left h, h, ← hk']; exact ⟨hnear, hle'⟩
        · rw [ite_eq_right h]; exact ht.1 m (by omega)
      · intro m hm1 hm2
        rw [hs, ite_eq_right (by omega)]; exact ht.2 m hm1 (by omega)
  · rename_i hge
    have : i.val = count.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨i.val, ⟨hi, kept_low ht, fun h => by omega⟩, ht⟩
termination_by count.val - i.val
decreasing_by scalar_tac

/-- `tone`: the partials of an ideal stiff string whose first is in equal temperament, up to 12,000 Hz. -/
theorem tone_spec (b a4 : U64) (n count : Usize) (hb : b.val ≤ 2 ^ 48) (ha : a4.val < 2 ^ 42) (hn : n.val < 88) (hc : count.val ≤ 16) :
    rough.tone b a4 n count ⦃ t => ∃ c, EndsAt (stiffR (a4.val / 2 ^ 32) (bR b) n.val) count.val c ∧ ToneOk t (stiffR (a4.val / 2 ^ 32) (bR b) n.val) c ⦄ := by
  unfold rough.tone
  have hC := CENT_val
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4, h4b⟩
  have h3' : i3.val = ((n.val : ℤ) - 48) * 100 * 2 ^ 32 := by rw [h3, h2, h1, hi, hC]
  rw [abs_lt] at h4
  step as ⟨at', hat⟩
  apply tone_loop_spec b a4 n.val count _ at' 0#usize hb ha hn hc (by simp)
  · rw [hat, h3']
    push_cast
    rw [Nat.cast_one, one_pow] at h4b
    rw [abs_lt] at h4b ⊢
    constructor <;> linarith [h4b.1, h4b.2]
  · rw [hat, h3', abs_lt]; constructor <;> omega
  · exact ⟨fun i hi => by simp at hi, fun i _ _ => repeat_uent i⟩

/-! ## Two tones -/

@[step] theorem cast_ii' {s : IScalarTy} (t : IScalarTy) (x : IScalar s) (h : IScalar.min t ≤ x.val ∧ x.val ≤ IScalar.max t) :
    lift (IScalar.cast t x) ⦃ y => y.val = x.val ⦄ := IScalar.cast_inBounds_spec t x h

/-- The ratio of a move by x cents, with 40 binary places. -/
def RatioOk (r : ℕ) (x : ℝ) : Prop := (r : ℝ) ≤ shiftR (2 ^ 40) x ∧ shiftR (2 ^ 40) x * (1 - 1 / 2 ^ 43) - 1 < r

theorem ratio_range {x : ℝ} (h1 : -5 ≤ x) (h2 : x ≤ 61) : 0.99 ≤ (2 : ℝ) ^ (x / 1200) ∧ (2 : ℝ) ^ (x / 1200) ≤ 1.04 := by
  rw [Real.rpow_def_of_pos (by norm_num)]
  have l1 := Real.log_two_lt_d9
  have l0 : 0 < Real.log 2 := Real.log_pos (by norm_num)
  have hy1 : -0.003 ≤ Real.log 2 * (x / 1200) := by nlinarith
  have hy2 : Real.log 2 * (x / 1200) ≤ 0.0353 := by nlinarith
  set y := Real.log 2 * (x / 1200)
  have h5 := Real.abs_exp_sub_one_sub_id_le (x := y) (by rw [abs_le]; constructor <;> linarith)
  rw [abs_le] at h5
  constructor
  · linarith [Real.add_one_le_exp y]
  · nlinarith [h5.2]

theorem moved_loop_spec (t : Array U64 16#usize) (ratio : U64) (o : Array U64 16#usize) (i : Usize) (hi : i.val ≤ 16)
    (ht : ∀ m < 16, uent t m < 2 ^ 46) (hr : ratio.val < 2 ^ 41) (h : ∀ m < i.val, uent o m = uent t m * ratio.val / 2 ^ 40) :
    rough.moved_loop t ratio o i ⦃ o' => ∀ m < 16, uent o' m = uent t m * ratio.val / 2 ^ 40 ⦄ := by
  unfold rough.moved_loop
  split
  · rename_i hlt
    have hlt' : i.val < 16 := by scalar_tac
    step as ⟨i1, h1⟩
    replace h1 := get_uent h1
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    have hb := ht _ hlt'
    have hm : uent t i.val * ratio.val < 2 ^ 46 * 2 ^ 41 := by
      apply Nat.mul_lt_mul'' hb hr
    step as ⟨i4, h4⟩
    have h4' : i4.val = uent t i.val * ratio.val := by rw [h4, h2, h3, h1]
    step as ⟨i5, h5⟩
    have h5' : i5.val < 2 ^ 47 := by rw [h5, h4']; omega
    step as ⟨i6, h6⟩
    step as ⟨a, ha⟩
    step as ⟨i7, h7⟩
    apply moved_loop_spec t ratio a i7 (by omega) ht hr
    intro m hm
    rw [ha, set_uent _ _ _ (by simpa using hlt')]
    split
    · rename_i hmi; rw [h6, h5, h4', hmi]; norm_num
    · exact h m (by omega)
  · rename_i hge
    have : i.val = 16 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact h m (by omega)
termination_by 16 - i.val
decreasing_by scalar_tac

theorem moved_spec (t : Array U64 16#usize) (ratio : U64) (ht : ∀ m < 16, uent t m < 2 ^ 46) (hr : ratio.val < 2 ^ 41) :
    rough.moved t ratio ⦃ o => ∀ m < 16, uent o m = uent t m * ratio.val / 2 ^ 40 ⦄ := by
  unfold rough.moved
  exact moved_loop_spec t ratio _ _ (by simp) ht hr (fun m hm => by simp at hm)

theorem against_loop_spec (e : Array U64 640#usize) (f v : U64) (g w : Array U64 16#usize) (s : U64) (j : Usize) (T η : ℕ → ℝ) (hj : j.val ≤ 16)
    (hs : s.val ≤ j.val * 2 ^ 48)
    (h : ∀ m < 16, ∀ x y : U64, x.val = uent g m → y.val = uent w m → rough.pair e f v x y ⦃ (r : U64) => r.val ≤ 2 ^ 48 ∧ |(r.val : ℝ) / 2 ^ 48 - T m| ≤ η m ⦄) :
    rough.against_loop e f v g w s j ⦃ (r : U64) => r.val ≤ 16 * 2 ^ 48 ∧
      |(r.val : ℝ) / 2 ^ 48 - (s.val / 2 ^ 48 + ∑ m ∈ Finset.Ico j.val 16, T m)| ≤ ∑ m ∈ Finset.Ico j.val 16, η m ⦄ := by
  unfold rough.against_loop
  split
  · rename_i hlt
    have hlt' : j.val < 16 := by scalar_tac
    step as ⟨x, hx⟩
    step as ⟨y, hy⟩
    step with h j.val hlt' x y (get_uent hx) (get_uent hy) as ⟨p, p1, p2⟩
    step as ⟨s1, h1⟩
    step as ⟨j1, hj1⟩
    apply WP.spec_mono (against_loop_spec e f v g w s1 j1 T η (by omega) (by rw [h1, hj1]; omega) h)
    intro r ⟨r1, r2⟩
    refine ⟨r1, ?_⟩
    rw [Finset.sum_eq_sum_Ico_succ_bot hlt', Finset.sum_eq_sum_Ico_succ_bot hlt', ← hj1]
    rw [h1] at r2
    push_cast at r2
    have e1 : (r.val : ℝ) / 2 ^ 48 - (s.val / 2 ^ 48 + (T j.val + ∑ m ∈ Finset.Ico j1.val 16, T m))
        = ((r.val : ℝ) / 2 ^ 48 - ((s.val + p.val) / 2 ^ 48 + ∑ m ∈ Finset.Ico j1.val 16, T m)) + ((p.val : ℝ) / 2 ^ 48 - T j.val) := by ring
    rw [e1]
    refine (abs_add_le _ _).trans ?_
    norm_num at r2 p2 ⊢; linarith
  · rename_i hge
    have : j.val = 16 := by scalar_tac
    simp only [WP.spec_ok, this, Finset.Ico_self, Finset.sum_empty, add_zero, sub_self, abs_zero, le_refl, and_true]
    rw [this] at hs; exact hs
termination_by 16 - j.val
decreasing_by scalar_tac

theorem roughness_loop_spec (e : Array U64 640#usize) (f v w g : Array U64 16#usize) (s : U64) (i : Usize) (T η : ℕ → ℕ → ℝ) (hi : i.val ≤ 16)
    (hs : s.val ≤ i.val * (16 * 2 ^ 48))
    (h : ∀ k < 16, ∀ m < 16, ∀ a b x y : U64, a.val = uent f k → b.val = uent v k → x.val = uent g m → y.val = uent w m →
      rough.pair e a b x y ⦃ (r : U64) => r.val ≤ 2 ^ 48 ∧ |(r.val : ℝ) / 2 ^ 48 - T k m| ≤ η k m ⦄) :
    rough.roughness_loop e f v w g s i ⦃ (r : U64) => r.val ≤ 2 ^ 56 ∧
      |(r.val : ℝ) / 2 ^ 48 - (s.val / 2 ^ 48 + ∑ k ∈ Finset.Ico i.val 16, ∑ m ∈ Finset.Ico 0 16, T k m)| ≤ ∑ k ∈ Finset.Ico i.val 16, ∑ m ∈ Finset.Ico 0 16, η k m ⦄ := by
  unfold rough.roughness_loop
  split
  · rename_i hlt
    have hlt' : i.val < 16 := by scalar_tac
    step as ⟨a, ha⟩
    step as ⟨b, hb⟩
    unfold rough.against
    step with against_loop_spec e a b g w 0#u64 0#usize (T i.val) (η i.val) (by simp) (by simp)
      (fun m hm x y hx hy => h i.val hlt' m hm a b x y (get_uent ha) (get_uent hb) hx hy) as ⟨p, p1, p2⟩
    step as ⟨s1, h1⟩
    step as ⟨i4, h4⟩
    apply WP.spec_mono (roughness_loop_spec e f v w g s1 i4 T η (by omega) (by rw [h1, h4]; omega) h)
    intro r ⟨r1, r2⟩
    refine ⟨r1, ?_⟩
    rw [Finset.sum_eq_sum_Ico_succ_bot hlt', Finset.sum_eq_sum_Ico_succ_bot hlt', ← h4]
    rw [h1] at r2
    push_cast at r2
    rw [Nat.cast_zero, zero_div, zero_add] at p2
    set A := ∑ m ∈ Finset.Ico 0 16, T i.val m
    set B := ∑ k ∈ Finset.Ico i4.val 16, ∑ m ∈ Finset.Ico 0 16, T k m
    have e1 : (r.val : ℝ) / 2 ^ 48 - (s.val / 2 ^ 48 + (A + B)) = ((r.val : ℝ) / 2 ^ 48 - ((s.val + p.val) / 2 ^ 48 + B)) + ((p.val : ℝ) / 2 ^ 48 - A) := by ring
    rw [e1]
    refine (abs_add_le _ _).trans ?_
    norm_num at r2 p2 ⊢; linarith
  · rename_i hge
    have : i.val = 16 := by scalar_tac
    simp only [WP.spec_ok, this, Finset.Ico_self, Finset.sum_empty, add_zero, sub_self, abs_zero, le_refl, and_true]
    rw [this] at hs; exact hs.trans (by norm_num)
termination_by 16 - i.val
decreasing_by scalar_tac

/-- Loudness of a partial, from 0 to 1. -/
def loudR (v : Array U64 16#usize) (i : ℕ) : ℝ := (uent v i : ℝ) / 2 ^ 31

/-- The roughness of two tones: of every partial of the lower with every one of the upper, which is moved up by x cents. F and G are their
partials in hertz from 1, of which c and d count; v and w are how loud those are. -/
def roughR (F : ℕ → ℝ) (v : Array U64 16#usize) (c : ℕ) (G : ℕ → ℝ) (w : Array U64 16#usize) (d : ℕ) (x : ℝ) : ℝ :=
  ∑ i ∈ Finset.range c, ∑ j ∈ Finset.range d, pairR (F (i + 1)) (loudR v i) (G (j + 1) * 2 ^ (x / 1200)) (loudR w j)

/-- Partials of an octave of real strings: none is nothing while others are something. -/
def Octave (F G : ℕ → ℝ) : Prop := ∃ u : ℝ, 0 < u ∧ (∀ k, 1 ≤ k → u * k ≤ F k ∧ F k ≤ u * k ^ 2) ∧ ∀ k, 1 ≤ k → 2 * u * k ≤ G k ∧ G k ≤ 2 * u * k ^ 2

/-- A partial of the upper tone, after the move. -/
theorem moved_close {t r m : ℕ} {G x : ℝ} (hG : 0 < G) (ht : Near t G) (ht2 : t ≤ 12000 * 2 ^ 32) (hr : RatioOk r x) (h1 : -5 ≤ x) (h2 : x ≤ 61) (hm : m = t * r / 2 ^ 40) :
    m < 2 ^ 46 ∧ |(m : ℝ) / 2 ^ 32 - G * 2 ^ (x / 1200)| ≤ 3 / 10 ^ 8 ∧ (m = 0 → G ≤ 2.03 / 2 ^ 32) := by
  obtain ⟨p1, p2⟩ := ratio_range h1 h2
  obtain ⟨r1, r2⟩ := hr
  obtain ⟨t1, t2⟩ := ht
  unfold shiftR at r1 r2
  set P := (2 : ℝ) ^ (x / 1200)
  have f := ndiv_real (t * r) (d := 2 ^ 40) (by norm_num)
  rw [← hm, Nat.cast_mul, Nat.cast_pow, Nat.cast_ofNat] at f
  set R : ℝ := (r : ℝ) / 2 ^ 40 with hR
  set τ : ℝ := (t : ℝ) / 2 ^ 32 with hτ
  have hτ0 : 0 ≤ τ := by positivity
  have hτ1 : τ ≤ 12000 := by rw [hτ, div_le_iff₀ (by positivity)]; exact_mod_cast ht2
  have hR1 : R ≤ P := by rw [hR, div_le_iff₀ (by positivity)]; linarith
  have hR2 : P - 1.2 / 2 ^ 40 ≤ R := by rw [hR, le_div_iff₀ (by positivity)]; norm_num at r2 ⊢; linarith
  have hR0 : 0 ≤ R := by positivity
  have e : (t : ℝ) * r / 2 ^ 40 / 2 ^ 32 = τ * R := by rw [hR, hτ]; ring
  have m1 : (m : ℝ) / 2 ^ 32 ≤ τ * R := by rw [← e]; exact div_le_div_of_nonneg_right f.1 (by positivity)
  have m2 : τ * R - 1 / 2 ^ 32 < (m : ℝ) / 2 ^ 32 := by rw [← e, ← sub_div]; exact div_lt_div_of_pos_right (by linarith [f.2]) (by positivity)
  have hG1 : G ≤ 12001 := by norm_num at t2; linarith
  have hd : |τ - G| ≤ 0.6 / 10 ^ 8 := by rw [abs_le]; constructor <;> norm_num at t1 t2 ⊢ <;> linarith
  rw [abs_le] at hd
  have k1 : τ * R ≤ G * P + 0.63 / 10 ^ 8 := by
    calc τ * R ≤ τ * P := mul_le_mul_of_nonneg_left hR1 hτ0
      _ = G * P + (τ - G) * P := by ring
      _ ≤ _ := by nlinarith [hd.1, hd.2]
  have k2 : G * P - 2.3 / 10 ^ 8 ≤ τ * R := by
    have a1 : τ * (P - 1.2 / 2 ^ 40) ≤ τ * R := mul_le_mul_of_nonneg_left hR2 hτ0
    have a2 : τ * (1.2 / 2 ^ 40) ≤ 12000 * (1.2 / 2 ^ 40) := mul_le_mul_of_nonneg_right hτ1 (by positivity)
    have a3 : -(0.63 / 10 ^ 8) ≤ (τ - G) * P := by nlinarith [hd.1, hd.2]
    norm_num at a1 a2 a3 ⊢; linarith
  refine ⟨?_, ?_, ?_⟩
  · have : (m : ℝ) < 2 ^ 46 := by
      have b1 : τ * R ≤ 12000 * 1.04 := mul_le_mul hτ1 (hR1.trans p2) hR0 (by norm_num)
      have b2 := m1.trans b1
      rw [div_le_iff₀ (by positivity)] at b2
      refine lt_of_le_of_lt b2 (by norm_num)
    exact_mod_cast this
  · rw [abs_le]; constructor <;> norm_num at m1 m2 k1 k2 ⊢ <;> linarith
  · intro h0
    rw [h0, Nat.cast_zero, zero_div] at m2
    have hR9 : 0.98 ≤ R := by norm_num at hR2; linarith
    have a1 : τ * 0.98 ≤ τ * R := mul_le_mul_of_nonneg_left hR9 hτ0
    norm_num at a1 m2 t2 ⊢; linarith

/-- `roughness` is the roughness of the two tones by the formula, at their exact frequencies, to less than a millionth. -/
theorem roughness_spec (e : Array U64 640#usize) (f v g w : Array U64 16#usize) (ratio : U64) {F G : ℕ → ℝ} {c d : ℕ} {x : ℝ} (he : FadesOk e)
    (hf : ToneOk f F c) (hg : ToneOk g G d) (hc : c ≤ 16) (hd : d ≤ 8) (hFG : Octave F G) (hv : ∀ i < 16, uent v i ≤ 2 ^ 31) (hw : ∀ i < 16, uent w i ≤ 2 ^ 31)
    (hr : RatioOk ratio.val x) (h1 : -5 ≤ x) (h2 : x ≤ 61) :
    rough.roughness e f v g w ratio ⦃ (r : U64) => r.val ≤ 2 ^ 56 ∧ |(r.val : ℝ) / 2 ^ 48 - roughR F v c G w d x| ≤ 0.96 / 10 ^ 6 ⦄ := by
  obtain ⟨u, hu, hF, hG⟩ := hFG
  obtain ⟨p1, p2⟩ := ratio_range h1 h2
  have hP := two_rpow_pos (x / 1200)
  have hgb : ∀ m < 16, uent g m ≤ 12000 * 2 ^ 32 := by
    intro m hm
    by_cases h : m < d
    · exact (hg.1 m h).2
    · rw [hg.2 m hm (by omega)]; omega
  have hrb : ratio.val < 2 ^ 41 := by
    have := hr.1; unfold shiftR at this
    have h3 : (ratio.val : ℝ) < 2 ^ 41 := by
      refine lt_of_le_of_lt (this.trans (mul_le_mul_of_nonneg_left p2 (by positivity))) (by norm_num)
    exact_mod_cast h3
  unfold rough.roughness
  step with moved_spec g ratio (fun m hm => lt_of_le_of_lt (hgb m hm) (by norm_num)) hrb as ⟨g1, hg1⟩
  have hpair : ∀ k < 16, ∀ m < 16, ∀ a b x' y : U64, a.val = uent f k → b.val = uent v k → x'.val = uent g1 m → y.val = uent w m →
      rough.pair e a b x' y ⦃ (r : U64) => r.val ≤ 2 ^ 48 ∧
        |(r.val : ℝ) / 2 ^ 48 - (if k < c ∧ m < d then pairR (F (k + 1)) (loudR v k) (G (m + 1) * 2 ^ (x / 1200)) (loudR w m) else 0)| ≤ (if k < c ∧ m < d then 7.5 / 10 ^ 9 else 0) ⦄ := by
    intro k hk m hm a b x' y ha hb hx hy
    have hbv : b.val ≤ 2 ^ 31 := by rw [hb]; exact hv k hk
    have hyv : y.val ≤ 2 ^ 31 := by rw [hy]; exact hw m hm
    by_cases hkm : k < c ∧ m < d
    · rw [ite_eq_left hkm, ite_eq_left hkm]
      obtain ⟨n1, n2⟩ := hf.1 k hkm.1
      obtain ⟨n3, n4⟩ := hg.1 m hkm.2
      obtain ⟨f1, f2⟩ := hF (k + 1) (by omega)
      obtain ⟨g1', g2'⟩ := hG (m + 1) (by omega)
      have hk0 : (1 : ℝ) ≤ ((k + 1 : ℕ) : ℝ) := by exact_mod_cast (by omega : 1 ≤ k + 1)
      have hm0 : (1 : ℝ) ≤ ((m + 1 : ℕ) : ℝ) := by exact_mod_cast (by omega : 1 ≤ m + 1)
      have hk1 : ((k + 1 : ℕ) : ℝ) ≤ 16 := by exact_mod_cast (by omega : k + 1 ≤ 16)
      have hm1 : ((m + 1 : ℕ) : ℝ) ≤ 8 := by exact_mod_cast (by omega : m + 1 ≤ 8)
      have hF0 : 0 < F (k + 1) := lt_of_lt_of_le (by positivity) f1
      have hG0 : 0 < G (m + 1) := lt_of_lt_of_le (by positivity) g1'
      obtain ⟨m1, m2, m3⟩ := moved_close (m := x'.val) hG0 n3 n4 hr h1 h2 (by rw [hx, hg1 m hm])
      rw [← ha] at n1 n2
      have hfa : |(a.val : ℝ) / 2 ^ 32 - F (k + 1)| ≤ 1 / 10 ^ 8 := by
        obtain ⟨t1, t2⟩ := n1
        have : (a.val : ℝ) / 2 ^ 32 ≤ 12000 := by rw [div_le_iff₀ (by positivity)]; exact_mod_cast n2
        have : F (k + 1) ≤ 12001 := by norm_num at t2 this; linarith
        rw [abs_le]; constructor <;> norm_num at t1 t2 ⊢ <;> linarith
      have h0 : a.val = 0 ∨ x'.val = 0 → F (k + 1) ≤ 1 / 10 ^ 7 ∧ G (m + 1) * 2 ^ (x / 1200) ≤ 1 / 10 ^ 7 := by
        intro h0
        have hu1 : u ≤ 1.02 / 2 ^ 32 := by
          rcases h0 with h0 | h0
          · have t2 := n1.2
            rw [h0, Nat.cast_zero, zero_div] at t2
            have : u ≤ u * ((k + 1 : ℕ) : ℝ) := by nlinarith
            norm_num at t2 this f1 ⊢; linarith
          · have t2 := m3 h0
            have : 2 * u ≤ 2 * u * ((m + 1 : ℕ) : ℝ) := by nlinarith
            norm_num at t2 this g1' ⊢; linarith
        constructor
        · refine f2.trans ?_
          calc u * ((k + 1 : ℕ) : ℝ) ^ 2 ≤ 1.02 / 2 ^ 32 * 16 ^ 2 := by gcongr
            _ ≤ _ := by norm_num
        · calc G (m + 1) * 2 ^ (x / 1200) ≤ (2 * (1.02 / 2 ^ 32) * 8 ^ 2) * 1.04 := by
                apply mul_le_mul _ p2 hP.le (by positivity)
                refine g2'.trans ?_; gcongr
            _ ≤ _ := by norm_num
      have := pair_close e a b x' y he (by omega) m1 hbv hyv hF0 (mul_pos hG0 hP) hfa m2 h0
      rw [hb, hy] at this
      exact this
    · rw [ite_eq_right hkm, ite_eq_right hkm]
      have hz : a.val = 0 ∨ x'.val = 0 := by
        by_cases hkc : k < c
        · right; rw [hx, hg1 m hm, hg.2 m hm (by omega)]; simp
        · left; rw [ha, hf.2 k hk (by omega)]
      have ha46 : a.val < 2 ^ 46 := by
        rw [ha]
        by_cases h : k < c
        · have := (hf.1 k h).2; omega
        · rw [hf.2 k hk (by omega)]; norm_num
      have hx46 : x'.val < 2 ^ 46 := by
        have : uent g m * ratio.val ≤ 12000 * 2 ^ 32 * 2 ^ 41 := Nat.mul_le_mul (hgb m hm) hrb.le
        rw [hx, hg1 m hm]
        by_cases h : m < d
        · exact (moved_close (lt_of_lt_of_le (by have : (0 : ℝ) < ((m + 1 : ℕ) : ℝ) := by positivity
                                                 positivity) (hG (m + 1) (by omega)).1) (hg.1 m h).1 (hg.1 m h).2 hr h1 h2 rfl).1
        · rw [hg.2 m hm (by omega)]; simp
      apply WP.spec_mono (pair_spec e a b x' y he ha46 hx46 hbv hyv)
      intro r ⟨r1, r2, _⟩
      refine ⟨r1, ?_⟩
      rw [r2 hz]; simp
  apply WP.spec_mono (roughness_loop_spec e f v w g1 0#u64 0#usize _ _ (by simp) (by simp) hpair)
  intro r ⟨r1, r2⟩
  refine ⟨r1, ?_⟩
  rw [show (0#u64 : U64).val = 0 from rfl, show (0#usize : Usize).val = 0 from rfl, Nat.cast_zero, zero_div, zero_add] at r2
  have cut : ∀ T : ℕ → ℕ → ℝ, (∑ k ∈ Finset.Ico 0 16, ∑ m ∈ Finset.Ico 0 16, if k < c ∧ m < d then T k m else 0) = ∑ k ∈ Finset.range c, ∑ m ∈ Finset.range d, T k m := by
    intro T
    rw [← Finset.range_eq_Ico]
    have a1 : ∀ k, (∑ m ∈ Finset.range 16, if k < c ∧ m < d then T k m else 0) = if k < c then ∑ m ∈ Finset.range d, T k m else 0 := by
      intro k
      by_cases hk : k < c
      · simp only [hk, true_and, ite_true]
        rw [← Finset.sum_filter]
        apply Finset.sum_congr _ (fun _ _ => rfl)
        ext m; simp only [Finset.mem_filter, Finset.mem_range]; omega
      · simp [hk]
    simp only [a1]
    rw [← Finset.sum_filter]
    apply Finset.sum_congr _ (fun _ _ => rfl)
    ext m; simp only [Finset.mem_filter, Finset.mem_range]; omega
  rw [cut (fun k m => pairR (F (k + 1)) (loudR v k) (G (m + 1) * 2 ^ (x / 1200)) (loudR w m)), cut (fun _ _ => 7.5 / 10 ^ 9)] at r2
  refine r2.trans ?_
  rw [Finset.sum_const, Finset.sum_const, Finset.card_range, Finset.card_range, nsmul_eq_mul, nsmul_eq_mul]
  have c1 : (c : ℝ) ≤ 16 := by exact_mod_cast hc
  have d1 : (d : ℝ) ≤ 8 := by exact_mod_cast hd
  calc (c : ℝ) * (d * (7.5 / 10 ^ 9)) ≤ 16 * (8 * (7.5 / 10 ^ 9)) := by gcongr
    _ ≤ _ := by norm_num

/-! ## The tries -/

/-- Try i, in cents past 1200: a quarter of a cent at a time, try 1 at -4. -/
def tryR (i : ℕ) : ℝ := ((i : ℝ) - 17) / 4

@[step]
theorem width_of_spec (i : Usize) (hi : i.val ≤ 300) : rough.width_of i ⦃ (r : I64) => r.val = ((i.val : ℤ) - 17) * 2 ^ 30 ⦄ := by
  unfold rough.width_of
  have hS := STEP_val
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨r, hr⟩
  rw [hr, h2, h1, hS]

theorem tryR_unit {i : ℕ} {r : ℤ} (h : r = ((i : ℤ) - 17) * 2 ^ 30) : (r : ℝ) / 2 ^ 32 = tryR i := by
  unfold tryR; rw [h]; push_cast; ring

theorem tryR_range {i : ℕ} (h : i < 259) : -5 ≤ tryR i ∧ tryR i ≤ 61 := by
  have h1 : (i : ℝ) ≤ 258 := by exact_mod_cast Nat.le_of_lt_succ h
  have h0 : (0 : ℝ) ≤ i := Nat.cast_nonneg _
  unfold tryR; constructor <;> linarith

theorem ratios_loop_spec (o : Array U64 259#usize) (i : Usize) (hi : i.val ≤ 259) (h : ∀ m < i.val, RatioOk (uent o m) (tryR m)) :
    rough.ratios_loop o i ⦃ r => ∀ m < 259, RatioOk (uent r m) (tryR m) ⦄ := by
  unfold rough.ratios_loop
  split
  · rename_i hlt
    have hlt' : i.val < 259 := by scalar_tac
    step as ⟨i1, h1⟩
    step with shift_cents_spec 1099511627776#u64 i1 (by simp) (by rw [h1, abs_lt]; constructor <;> omega) as ⟨x, q, hx, q1, q2, q3⟩
    subst hx
    simp only
    step as ⟨a, ha⟩
    step as ⟨i2, h2⟩
    apply ratios_loop_spec a i2 (by omega)
    intro m hm
    rw [ha, set_uent _ _ _ (by simpa using hlt')]
    split
    · rename_i hmi
      have e : ((1099511627776 : ℕ) : ℝ) = 2 ^ 40 := by norm_num
      rw [e, tryR_unit h1, ← hmi] at q2 q3
      exact ⟨q2, q3⟩
    · exact h m (by omega)
  · rename_i hge
    have : i.val = 259 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact h m (by omega)
termination_by 259 - i.val
decreasing_by scalar_tac

theorem ratios_spec : rough.ratios ⦃ r => ∀ m < 259, RatioOk (uent r m) (tryR m) ⦄ := by
  unfold rough.ratios
  exact ratios_loop_spec _ _ (by simp) (by intro m hm; simp at hm)

/-- How wide an octave the search allows: 1.2 times the stretch of its lower key's 8th partial and 6 cents more, but 60 cents at most. -/
def limitR (B : ℝ) : ℝ := min 60 (1.2 * (pOff B (8 ^ 2) - pOff B 1) + 6)

/-- `last_try`: the last quarter of a cent within the limit. -/
theorem last_try_spec (b : U64) (hb : b.val ≤ 2 ^ 48) :
    rough.last_try b ⦃ (l : Usize) => 17 ≤ l.val ∧ l.val ≤ 257 ∧ tryR l.val ≤ limitR (bR b) + 1 / 10 ^ 9 ∧ limitR (bR b) < tryR l.val + 1 / 4 + 1 / 10 ^ 9 ⦄ := by
  have hB0 : 0 ≤ bR b := by unfold bR; positivity
  have hC := CENT_val
  have hS := STEP_val
  have p1 := pOff_mono hB0 (by norm_num : (0 : ℝ) ≤ 1) le_rfl (by norm_num : (1 : ℝ) ≤ 8 ^ 2)
  unfold rough.last_try
  step as ⟨i, h1, h1b⟩
  step as ⟨i1, h2, h2b⟩
  rw [abs_lt] at h1 h2
  rw [Nat.cast_ofNat] at h1b
  rw [Nat.cast_one, one_pow] at h2b
  step as ⟨i2, h3⟩
  step as ⟨i3, h4⟩
  step as ⟨i4, h5⟩
  have t := tdiv_real i3.val (d := 5) (by norm_num)
  have h5' : i4.val = i3.val.tdiv 5 := h5
  rw [← h5', h4, h3] at t
  push_cast at t
  have hi4 : |i4.val| < 2 ^ 48 := by
    rw [h5']; apply tdiv_abs_lt (by norm_num); rw [abs_le]; constructor <;> omega
  rw [abs_lt] at hi4
  step as ⟨i5, h6⟩
  step as ⟨c, hc⟩
  set L : ℝ := 1.2 * (pOff (bR b) (8 ^ 2) - pOff (bR b) 1) + 6 with hL
  have hcL : |(c.val : ℝ) - L * 2 ^ 32| ≤ 3.88 := by
    rw [hc, h6, hC]; push_cast
    rw [abs_lt] at t h1b h2b
    rw [hL, abs_le]
    constructor <;> norm_num at * <;> linarith [t.1, t.2, h1b.1, h1b.2, h2b.1, h2b.2]
  have hclamp : (if c < 0#i64 then ok 0#i64 else do
         let i6 ← 60#i64 * CENT
         if c > i6 then ok i6 else ok c : Result I64) ⦃ (c1 : I64) => 0 ≤ c1.val ∧ c1.val ≤ 60 * 2 ^ 32 ∧ |(c1.val : ℝ) - min 60 L * 2 ^ 32| ≤ 3.88 ⦄ := by
    have hL6 : 6 ≤ L := by
      have := mul_nonneg (by norm_num : (0 : ℝ) ≤ 1.2) (sub_nonneg.mpr p1)
      rw [hL]; linarith
    rw [abs_le] at hcL
    split
    · rename_i h
      have h' : c.val < 0 := by scalar_tac
      have : (c.val : ℝ) < 0 := by exact_mod_cast h'
      norm_num at hcL; linarith [hcL.1]
    · rename_i h
      have h' : 0 ≤ c.val := by scalar_tac
      step as ⟨i6, h7⟩
      rw [hC] at h7
      split
      · rename_i hgt
        have hgt' : 60 * 2 ^ 32 < c.val := by scalar_tac
        have hR : (60 : ℝ) * 2 ^ 32 < c.val := by exact_mod_cast hgt'
        simp only [WP.spec_ok]
        refine ⟨by omega, by omega, ?_⟩
        rw [h7]; push_cast
        rcases le_total 60 L with hl | hl
        · rw [min_eq_left hl]; norm_num
        · rw [min_eq_right hl, abs_le]; constructor <;> norm_num at * <;> linarith [hcL.1, hcL.2]
      · rename_i hle
        have hle' : c.val ≤ 60 * 2 ^ 32 := by scalar_tac
        have hR : (c.val : ℝ) ≤ 60 * 2 ^ 32 := by exact_mod_cast hle'
        simp only [WP.spec_ok]
        refine ⟨h', hle', ?_⟩
        rcases le_total 60 L with hl | hl
        · rw [min_eq_left hl, abs_le]; constructor <;> norm_num at * <;> linarith [hcL.1, hcL.2]
        · rw [min_eq_right hl, abs_le]; exact hcL
  step with hclamp as ⟨c1, c0, c60, hc1⟩
  step as ⟨i6, h7⟩
  step as ⟨i7, h8⟩
  step as ⟨i8, h9⟩
  rw [h7, hC] at h8
  have h9' : i8.val = i7.val / 2 ^ 30 := by
    rw [h9, hS]; exact Int.tdiv_eq_ediv_of_nonneg (by omega)
  have h9b : 0 ≤ i8.val ∧ i8.val ≤ 256 := by omega
  step as ⟨i9, h10⟩
  clear hclamp
  step as ⟨l, hl⟩
  have hl' : (l.val : ℤ) = (c1.val + 4 * 2 ^ 32) / 2 ^ 30 + 1 := by omega
  have k1 : ((l.val : ℤ) - 17) * 2 ^ 30 ≤ c1.val ∧ c1.val < ((l.val : ℤ) - 16) * 2 ^ 30 := by omega
  refine ⟨by omega, by omega, ?_⟩
  have k1a : ((l.val : ℝ) - 17) * 2 ^ 30 ≤ c1.val := by exact_mod_cast k1.1
  have k1b : (c1.val : ℝ) < ((l.val : ℝ) - 16) * 2 ^ 30 := by exact_mod_cast k1.2
  unfold limitR tryR
  rw [← hL]
  rw [abs_le] at hc1
  generalize min 60 L = K at hc1 ⊢
  constructor <;> norm_num at hc1 k1a k1b ⊢ <;> linarith [hc1.1, hc1.2]

theorem smoothest_loop_spec (e : Array U64 640#usize) (f v g w : Array U64 16#usize) (r : Array U64 259#usize) (last best : Usize) (least : U64) (i : Usize)
    (S : ℕ → ℕ) (hS : ∀ m < 259, ∀ x : U64, x.val = uent r m → rough.roughness e f v g w x ⦃ (s : U64) => s.val = S m ⦄) (hl : last.val < 259)
    (hi : 2 ≤ i.val ∧ i.val ≤ last.val + 1) (hb : 1 ≤ best.val ∧ best.val ≤ last.val) (h1 : least.val = S best.val) (h : ∀ m, 1 ≤ m → m < i.val → S best.val ≤ S m) :
    rough.smoothest_loop e f v g w r last best least i ⦃ (o : Usize) => 1 ≤ o.val ∧ o.val ≤ last.val ∧ ∀ m, 1 ≤ m → m ≤ last.val → S o.val ≤ S m ⦄ := by
  unfold rough.smoothest_loop
  split
  · rename_i hle
    have hle' : i.val ≤ last.val := by scalar_tac
    step as ⟨i1, hi1⟩
    step with hS i.val (by omega) i1 (get_uent hi1) as ⟨s, hs⟩
    split
    · rename_i hlt
      have hlt' : s.val < least.val := by scalar_tac
      step as ⟨i2, h2⟩
      apply smoothest_loop_spec e f v g w r last i s i2 S hS hl (by omega) (by omega) hs
      intro m hm1 hm2
      by_cases hmi : m = i.val
      · rw [hmi]
      · have := h m hm1 (by omega); omega
    · rename_i hge
      have hge' : least.val ≤ s.val := by scalar_tac
      step as ⟨i2, h2⟩
      apply smoothest_loop_spec e f v g w r last best least i2 S hS hl (by omega) hb h1
      intro m hm1 hm2
      by_cases hmi : m = i.val
      · rw [hmi]; omega
      · exact h m hm1 (by omega)
  · rename_i hgt
    have : last.val < i.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨hb.1, hb.2, fun m h1 h2 => h m h1 (by omega)⟩
termination_by last.val + 1 - i.val
decreasing_by all_goals scalar_tac

/-- `smoothest`: one of the tries, and none of them has a smaller sum S. -/
theorem smoothest_spec (e : Array U64 640#usize) (f v g w : Array U64 16#usize) (r : Array U64 259#usize) (last : Usize)
    (S : ℕ → ℕ) (hS : ∀ m < 259, ∀ x : U64, x.val = uent r m → rough.roughness e f v g w x ⦃ (s : U64) => s.val = S m ⦄) (hl : 1 ≤ last.val ∧ last.val < 259) :
    rough.smoothest e f v g w r last ⦃ (o : Usize) => 1 ≤ o.val ∧ o.val ≤ last.val ∧ ∀ m, 1 ≤ m → m ≤ last.val → S o.val ≤ S m ⦄ := by
  unfold rough.smoothest
  step as ⟨i, hi⟩
  step with hS 1 (by norm_num) i (get_uent hi) as ⟨s, hs⟩
  apply smoothest_loop_spec e f v g w r last 1#usize s 2#usize S hS hl.2 (by simp; omega) (by simp; omega) hs
  intro m h1 h2
  have : m = 1 := by have : m < 2 := h2
                     omega
  rw [this]; exact le_rfl

/-- `nudge` moves by a quarter of a cent at most. -/
theorem nudge_spec (p least q : U64) (hp : p.val ≤ 2 ^ 56) (hl : least.val ≤ 2 ^ 56) (hq : q.val ≤ 2 ^ 56) :
    rough.nudge p least q ⦃ (r : I64) => |r.val| ≤ 2 ^ 30 ⦄ := by
  unfold rough.nudge
  have hS := STEP_val
  step as ⟨i, h1⟩
  step as ⟨i1, h2⟩
  step as ⟨i2, h3⟩
  step as ⟨i3, h4⟩
  step as ⟨i4, h5⟩
  step as ⟨bend, h6⟩
  split
  · simp
  · rename_i hb
    have hb' : 0 < bend.val := by scalar_tac
    step as ⟨i5, h7⟩
    have h7' : i5.val = 2 ^ 29 := by rw [h7, hS]; rfl
    step as ⟨i6, h8⟩
    step as ⟨i7, h9⟩
    step as ⟨i8, h10⟩
    step as ⟨i9, h11⟩
    have hprod : |i6.val * i9.val| ≤ 2 ^ 29 * 2 ^ 57 := by
      rw [abs_mul]; apply mul_le_mul _ _ (abs_nonneg _) (by norm_num)
      · rw [h8, h7']; norm_num
      · rw [abs_le]; constructor <;> omega
    rw [abs_le] at hprod
    step as ⟨i10, h12⟩
    rw [← h12] at hprod
    have hx : |i10.val.tdiv bend.val| ≤ 2 ^ 86 := by
      have := tdiv_abs_mul_le i10.val hb'
      have h13 : |i10.val| ≤ 2 ^ 86 := by rw [abs_le]; constructor <;> omega
      have h14 := abs_nonneg (i10.val.tdiv bend.val)
      nlinarith
    rw [abs_le] at hx
    step as ⟨x, h13⟩
    step as ⟨i11, h14⟩
    split
    · simp only [WP.spec_ok]; rw [hS]; norm_num
    · rename_i hle
      have hle' : x.val ≤ 2 ^ 30 := by scalar_tac
      step as ⟨i12, h15⟩
      step as ⟨i13, h16⟩
      split
      · step as ⟨y, h17⟩
        rw [h17, hS]; norm_num
      · rename_i hge
        have hge' : -2 ^ 30 ≤ x.val := by scalar_tac
        have e : (IScalar.cast .I64 x).val = x.val := by
          have := cast_ii' .I64 x (by scalar_tac)
          simpa [lift] using this
        simp only [WP.spec_ok]
        rw [e, abs_le]; exact ⟨hge', hle'⟩

/-! ## The width of every octave -/

/-- How many partials of the lower key count. The upper key brings half as many. -/
def partialsN (n : ℕ) : ℕ := if n < 25 then 16 else if n < 37 then 10 else if n < 49 then 8 else 6

@[step]
theorem partials_spec (n : Usize) : rough.partials n ⦃ (c : Usize) => c.val = partialsN n.val ⦄ := by
  unfold rough.partials partialsN
  repeat' split
  all_goals first | (simp only [WP.spec_ok]; rfl) | (exfalso; scalar_tac)

theorem partialsN_le (n : ℕ) : partialsN n ≤ 16 := by unfold partialsN; split_ifs <;> omega

/-- The loudness of every partial of every key. -/
abbrev Loud := Array (Array U64 16#usize) 88#usize

/-- Loudness from 0 to 1, all of it. -/
def SaneLoud (loud : Loud) : Prop := ∀ n < 88, ∀ k < 16, uent (loud.val[n]!) k ≤ 2 ^ 31

/-- Partial k of key n in hertz. a4 has 32 binary places. -/
def keyR (b : Array U64 88#usize) (a4 : U64) (n k : ℕ) : ℝ := stiffR (a4.val / 2 ^ 32) (bA b n) n k

/-- The roughness of the octave above key n when it is x cents wider than 1200, of the first c partials below and the first d above. -/
def octaveR (b : Array U64 88#usize) (a4 : U64) (loud : Loud) (n c d : ℕ) (x : ℝ) : ℝ :=
  roughR (keyR b a4 n) (loud.val[n]!) c (keyR b a4 (n + 12)) (loud.val[n + 12]!) d x

/-- y is the smoothest width of the octave above key n, as far as the tries tell: within a quarter of a cent of a try, and of all the tries, which
go a quarter of a cent at a time from -4 up to the limit, none is less rough by more than two parts in a million. Every partial up to 12,000 Hz
counts, or as many as `partialsN` says. -/
def SmoothestWidth (b : Array U64 88#usize) (a4 : U64) (loud : Loud) (n : ℕ) (y : ℝ) : Prop :=
  ∃ c d last best : ℕ, EndsAt (keyR b a4 n) (partialsN n) c ∧ EndsAt (keyR b a4 (n + 12)) (partialsN n / 2) d ∧
    17 ≤ last ∧ last ≤ 257 ∧ tryR last ≤ limitR (bA b n) + 1 / 10 ^ 9 ∧ limitR (bA b n) < tryR last + 1 / 4 + 1 / 10 ^ 9 ∧
    1 ≤ best ∧ best ≤ last ∧ |y - tryR best| ≤ 1 / 4 ∧
    ∀ i, 1 ≤ i → i ≤ last → octaveR b a4 loud n c d (tryR best) ≤ octaveR b a4 loud n c d (tryR i) + 2 / 10 ^ 6

theorem octave_of {a B C : ℝ} (ha : 0 < a) (hB : 0 ≤ B) (hC : 0 ≤ C) (n : ℕ) : Octave (stiffR a B n) (stiffR a C (n + 12)) := by
  refine ⟨a * 2 ^ (((n : ℝ) - 48) / 12), mul_pos ha (two_rpow_pos _), fun k hk => stiffR_range ha.le hB n hk, fun k hk => ?_⟩
  have h := stiffR_range ha.le hC (n + 12) hk
  have e : (2 : ℝ) ^ ((((n + 12 : ℕ) : ℝ) - 48) / 12) = 2 * 2 ^ (((n : ℝ) - 48) / 12) := by
    have : (((n + 12 : ℕ) : ℝ) - 48) / 12 = 1 + ((n : ℝ) - 48) / 12 := by push_cast; ring
    rw [this, Real.rpow_add (by norm_num), Real.rpow_one]
  rw [e] at h
  constructor
  · calc _ = a * (2 * 2 ^ (((n : ℝ) - 48) / 12)) * k := by ring
      _ ≤ _ := h.1
  · calc _ ≤ _ := h.2
      _ = _ := by ring

theorem width_spec (e : Array U64 640#usize) (b : Array U64 88#usize) (a4 : U64) (loud : Loud) (r : Array U64 259#usize) (n : Usize) (he : FadesOk e)
    (hr : ∀ m < 259, RatioOk (uent r m) (tryR m)) (hb : Fine b) (hl : SaneLoud loud) (ha0 : 0 < a4.val) (ha : a4.val < 2 ^ 42) (hn : n.val < 76) :
    rough.width e b a4 loud r n ⦃ (o : I64) => SmoothestWidth b a4 loud n.val ((o.val : ℝ) / 2 ^ 32) ⦄ := by
  have hlen : b.val.length = 88 := by simp
  have hlen2 : loud.val.length = 88 := by simp
  have haR : (0 : ℝ) < (a4.val : ℝ) / 2 ^ 32 := by have : (0 : ℝ) < a4.val := by exact_mod_cast ha0
                                                   positivity
  unfold rough.width
  step as ⟨count, hc⟩
  have hc16 : count.val ≤ 16 := by rw [hc]; exact partialsN_le _
  step as ⟨i, hi⟩
  have hi' : i = b.val[n.val]! := by rw [hi, get_eq]
  have hib : i.val ≤ 2 ^ 48 := by rw [hi']; exact hb _ (by omega)
  step with tone_spec i a4 n count hib ha (by omega) hc16 as ⟨f, c, c1, c2⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  have h2' : i2 = b.val[n.val + 12]! := by rw [h2, get_eq (by omega)]; simp only [h1]
  have h2b : i2.val ≤ 2 ^ 48 := by rw [h2']; exact hb _ (by omega)
  step as ⟨i3, h3⟩
  step with tone_spec i2 a4 i1 i3 h2b ha (by omega) (by omega) as ⟨g, d, d1, d2⟩
  step as ⟨v, hv⟩
  have hv' : v = loud.val[n.val]! := by rw [hv, get_eq]
  step as ⟨w, hw⟩
  have hw' : w = loud.val[n.val + 12]! := by rw [hw, get_eq (by omega)]; simp only [h1]
  have hvb : ∀ k < 16, uent v k ≤ 2 ^ 31 := by rw [hv']; exact hl _ (by omega)
  have hwb : ∀ k < 16, uent w k ≤ 2 ^ 31 := by rw [hw']; exact hl _ (by omega)
  have eF : stiffR (a4.val / 2 ^ 32) (bR i) n.val = keyR b a4 n.val := by unfold keyR bA; rw [hi']
  have eG : stiffR (a4.val / 2 ^ 32) (bR i2) i1.val = keyR b a4 (n.val + 12) := by unfold keyR bA; rw [h2', h1]
  rw [eF] at c1 c2
  rw [eG] at d1 d2
  have hc16' : c ≤ 16 := c1.1.trans hc16
  have hd8 : d ≤ 8 := d1.1.trans (by omega)
  have hoct : Octave (keyR b a4 n.val) (keyR b a4 (n.val + 12)) := octave_of haR (bA_nonneg _ _) (bA_nonneg _ _) _
  have hR : ∀ m < 259, ∀ x : U64, x.val = uent r m → rough.roughness e f v g w x ⦃ (s : U64) => s.val ≤ 2 ^ 56 ∧
      |(s.val : ℝ) / 2 ^ 48 - octaveR b a4 loud n.val c d (tryR m)| ≤ 0.96 / 10 ^ 6 ⦄ := by
    intro m hm x hx
    obtain ⟨t1, t2⟩ := tryR_range hm
    have := roughness_spec e f v g w x he c2 d2 hc16' hd8 hoct hvb hwb (by rw [hx]; exact hr m hm) t1 t2
    unfold octaveR
    rw [← hv', ← hw']
    exact this
  have hSex : ∀ m : ℕ, ∃ s : ℕ, m < 259 → s ≤ 2 ^ 56 ∧ |(s : ℝ) / 2 ^ 48 - octaveR b a4 loud n.val c d (tryR m)| ≤ 0.96 / 10 ^ 6 ∧
      ∀ x : U64, x.val = uent r m → rough.roughness e f v g w x ⦃ (s' : U64) => s'.val = s ⦄ := by
    intro m
    by_cases hm : m < 259
    · have hrl : m < r.val.length := by simpa using hm
      obtain ⟨s, s1, s2, s3⟩ := WP.spec_exists (spec_eq (hR m hm (r.val[m]) (get_uent rfl)))
      refine ⟨s.val, fun _ => ⟨s2, s3, fun x hx => ?_⟩⟩
      have : x = r.val[m] := UScalar.eq_of_val_eq (hx.trans (get_uent (h := hrl) rfl).symm)
      rw [this, s1, WP.spec_ok]
    · exact ⟨0, fun h => absurd h hm⟩
  choose S hS using hSex
  have hS' : ∀ m < 259, ∀ x : U64, x.val = uent r m → rough.roughness e f v g w x ⦃ (s : U64) => s.val = S m ⦄ := fun m hm => (hS m hm).2.2
  step with last_try_spec i hib as ⟨last, l1, l2, l3, l4⟩
  have eL : bR i = bA b n.val := by unfold bA; rw [hi']
  rw [eL] at l3 l4
  step with smoothest_spec e f v g w r last S hS' (by omega) as ⟨best, b1, b2, b3⟩
  step as ⟨i5, h5⟩
  step as ⟨i6, h6⟩
  step with hS' i5.val (by omega) i6 (get_uent h6) as ⟨p, hp⟩
  step as ⟨i7, h7⟩
  step with hS' best.val (by omega) i7 (get_uent h7) as ⟨least, hleast⟩
  step as ⟨i8, h8⟩
  step as ⟨i9, h9⟩
  step with hS' i8.val (by omega) i9 (get_uent h9) as ⟨q, hq⟩
  step as ⟨i10, h10⟩
  step with nudge_spec p least q (by rw [hp]; exact (hS _ (by omega)).1) (by rw [hleast]; exact (hS _ (by omega)).1) (by rw [hq]; exact (hS _ (by omega)).1) as ⟨i11, h11⟩
  rw [abs_le] at h11
  step as ⟨o, ho⟩
  refine ⟨c, d, last.val, best.val, by rw [← hc]; exact c1, by rw [← hc, ← h3]; exact d1, l1, l2, l3, l4, b1, b2, ?_, ?_⟩
  · rw [← tryR_unit h10, ho]
    have a1 : (-(2 ^ 30) : ℝ) ≤ i11.val := by exact_mod_cast h11.1
    have a2 : (i11.val : ℝ) ≤ 2 ^ 30 := by exact_mod_cast h11.2
    push_cast
    rw [← sub_div, add_sub_cancel_left, abs_le]
    constructor
    · rw [le_div_iff₀ (by positivity)]; norm_num at a1 ⊢; linarith
    · rw [div_le_iff₀ (by positivity)]; norm_num at a2 ⊢; linarith
  · intro j hj1 hj2
    have s1 := (hS best.val (by omega)).2.1
    have s2 := (hS j (by omega)).2.1
    have s3 : ((S best.val : ℕ) : ℝ) / 2 ^ 48 ≤ (S j : ℝ) / 2 ^ 48 := by
      apply div_le_div_of_nonneg_right _ (by positivity); exact_mod_cast b3 j hj1 hj2
    rw [abs_le] at s1 s2
    norm_num at s1 s2 s3 ⊢; linarith [s1.1, s1.2, s2.1, s2.2]

theorem sane_row_loop_spec (v : Array U64 16#usize) (k : Usize) (hk : k.val ≤ 16) (h : ∀ m < k.val, uent v m ≤ 2 ^ 31) :
    rough.sane_row_loop v k ⦃ (r : Bool) => r = true ↔ ∀ m < 16, uent v m ≤ 2 ^ 31 ⦄ := by
  unfold rough.sane_row_loop
  split
  · rename_i hlt
    have hlt' : k.val < 16 := by scalar_tac
    step as ⟨i, hi⟩
    replace hi := get_uent hi
    split
    · rename_i hgt
      have hgt' : 2 ^ 31 < i.val := by scalar_tac
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff, not_forall]
      exact ⟨k.val, hlt', by omega⟩
    · rename_i hle
      have hle' : i.val ≤ 2 ^ 31 := by scalar_tac
      step as ⟨k1, h1⟩
      apply sane_row_loop_spec v k1 (by omega)
      intro m hm
      by_cases hmk : m = k.val
      · rw [hmk, ← hi]; exact hle'
      · exact h m (by omega)
  · rename_i hge
    simp only [WP.spec_ok, true_iff]
    intro m hm; exact h m (by scalar_tac)
termination_by 16 - k.val
decreasing_by scalar_tac

theorem sane_loop_spec (loud : Loud) (n : Usize) (hn : n.val ≤ 88) (h : ∀ m < n.val, ∀ k < 16, uent (loud.val[m]!) k ≤ 2 ^ 31) :
    rough.sane_loop loud n ⦃ (r : Bool) => r = true ↔ SaneLoud loud ⦄ := by
  have hlen : loud.val.length = 88 := by simp
  have hK := KEYS_val
  unfold rough.sane_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨a, ha⟩
    have ha' : a = loud.val[n.val]! := by rw [ha, get_eq]
    unfold rough.sane_row
    step with sane_row_loop_spec a 0#usize (by simp) (by intro m hm; simp at hm) as ⟨r, hr⟩
    split
    · rename_i ht
      step as ⟨n1, h1⟩
      apply sane_loop_spec loud n1 (by omega)
      intro m hm
      by_cases hmn : m = n.val
      · rw [hmn, ← ha']; exact hr.mp ht
      · exact h m (by omega)
    · rename_i ht
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hs
      exact ht (hr.mpr (by rw [ha']; exact hs _ hlt'))
  · rename_i hge
    simp only [WP.spec_ok, true_iff]
    intro m hm; exact h m (by scalar_tac)
termination_by 88 - n.val
decreasing_by scalar_tac

theorem widths_loop_spec (b : Array U64 88#usize) (a4 : U64) (loud : Loud) (e : Array U64 640#usize) (r : Array U64 259#usize) (o : Array I64 76#usize) (n : Usize)
    (he : FadesOk e) (hr : ∀ m < 259, RatioOk (uent r m) (tryR m)) (hb : Fine b) (hl : SaneLoud loud) (ha0 : 0 < a4.val) (ha : a4.val < 2 ^ 42) (hn : n.val ≤ 76)
    (h : ∀ m < n.val, SmoothestWidth b a4 loud m (((o.val[m]!).val : ℝ) / 2 ^ 32)) :
    rough.widths_loop b a4 loud e r o n ⦃ o' => ∀ m < 76, SmoothestWidth b a4 loud m (((o'.val[m]!).val : ℝ) / 2 ^ 32) ⦄ := by
  have hlen : o.val.length = 76 := by simp
  unfold rough.widths_loop
  split
  · rename_i hlt
    have hlt' : n.val < 76 := by scalar_tac
    step with width_spec e b a4 loud r n he hr hb hl ha0 ha hlt' as ⟨i, hi⟩
    step as ⟨a, ha'⟩
    step as ⟨n1, h1⟩
    apply widths_loop_spec b a4 loud e r a n1 he hr hb hl ha0 ha (by omega)
    intro m hm
    by_cases hmn : m = n.val
    · have : a.val[m]! = i := by rw [ha', hmn]; simp [hlen, hlt']
      rw [this, hmn]; exact hi
    · have : a.val[m]! = o.val[m]! := by rw [ha']; simp [List.getElem!_eq_getElem?_getD, Ne.symm hmn]
      rw [this]; exact h m (by omega)
  · rename_i hge
    simp only [WP.spec_ok]
    intro m hm; exact h m (by scalar_tac)
termination_by 76 - n.val
decreasing_by scalar_tac

/-- What `widths` takes: strings of inharmonicity up to 1, loudness up to 1, and an A4 above 0 and under 1,024 Hz. -/
def Allowed (b : Array U64 88#usize) (a4 : U64) (loud : Loud) : Prop := Fine b ∧ SaneLoud loud ∧ 0 < a4.val ∧ a4.val < 2 ^ 42

/-- `widths` never stops short, whatever it is given. It gives nothing exactly when the numbers aren't sane, and otherwise the smoothest width of
every octave. -/
theorem widths_spec (b : Array U64 88#usize) (a4 : U64) (loud : Loud) :
    rough.widths b a4 loud ⦃ r => (r = none ↔ ¬ Allowed b a4 loud) ∧
      ∀ o, r = some o → ∀ n < 76, SmoothestWidth b a4 loud n (((o.val[n]!).val : ℝ) / 2 ^ 32) ⦄ := by
  unfold rough.widths Allowed
  step as ⟨b1, h1⟩
  split
  swap
  · rename_i h
    simp only [WP.spec_ok, true_iff]
    exact ⟨fun hA => h (h1.mpr hA.1), by simp⟩
  rename_i hb1
  have hb := h1.mp hb1
  unfold rough.sane
  step with sane_loop_spec loud 0#usize (by simp) (by intro m hm; simp at hm) as ⟨b2, h2⟩
  split
  swap
  · rename_i h
    simp only [WP.spec_ok, true_iff]
    exact ⟨fun hA => h (h2.mpr hA.2.1), by simp⟩
  rename_i hb2
  have hl := h2.mp hb2
  split
  · rename_i h
    have h' : a4.val = 0 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    exact ⟨fun hA => by omega, by simp⟩
  rename_i h0
  have h0' : 0 < a4.val := by scalar_tac
  split
  · rename_i h
    have h' : 2 ^ 42 ≤ a4.val := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    exact ⟨fun hA => by omega, by simp⟩
  rename_i h3
  have h3' : a4.val < 2 ^ 42 := by scalar_tac
  step as ⟨e, he⟩
  step with ratios_spec as ⟨r, hr⟩
  step with widths_loop_spec b a4 loud e r _ 0#usize he hr hb hl h0' h3' (by simp) (by intro m hm; simp at hm) as ⟨o1, ho⟩
  refine ⟨?_, ?_⟩
  · simp only [reduceCtorEq, false_iff, not_not]; exact ⟨hb, hl, h0', h3'⟩
  · intro o ho'
    have : o1 = o := by simpa using ho'
    rw [← this]; exact ho

/-- Every width is between 4.25 cents narrow of 1200 and 60.25 cents wide of it. -/
theorem SmoothestWidth.range {b : Array U64 88#usize} {a4 : U64} {loud : Loud} {n : ℕ} {y : ℝ} (h : SmoothestWidth b a4 loud n y) : -4.25 ≤ y ∧ y ≤ 60.25 := by
  obtain ⟨c, d, last, best, -, -, -, l2, l3, -, b1, b2, hy, -⟩ := h
  have hb1 : (1 : ℝ) ≤ best := by exact_mod_cast b1
  have hb2 : (best : ℝ) ≤ 257 := by exact_mod_cast b2.trans l2
  rw [abs_le] at hy
  unfold tryR at hy
  constructor <;> linarith [hy.1, hy.2]

end

end Tuning.Rough
