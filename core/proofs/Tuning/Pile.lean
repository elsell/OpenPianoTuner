import Tuning.Width
import Tuning.Times

/-! # The search behind "Tightest partials"
Every key's energy lies on a grid of cents, and the pile is the sum over the whole piano. The search moves one key at a time by whole
cents. Proven here: the logarithm it scores with; that every move really makes the pile tighter, which is a lower entropy; that no key
leaves its leash and A4 stays put; that the search always ends; and what holds when it comes to rest. How a key's energy is spread over
the cents is a model of hearing that is taken as given. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-! ## The logarithm -/

theorem nat_div_real (a : ℕ) {b : ℕ} (hb : 0 < b) : ((a / b : ℕ) : ℝ) ≤ (a : ℝ) / b ∧ (a : ℝ) / b < ((a / b : ℕ) : ℝ) + 1 := by
  refine ⟨Nat.cast_div_le, ?_⟩
  rw [div_lt_iff₀ (by exact_mod_cast hb)]
  have := Nat.lt_div_mul_add (a := a) hb
  have h : ((a : ℕ) : ℝ) < ((a / b * b + b : ℕ) : ℝ) := by exact_mod_cast this
  push_cast at h ⊢; linarith

/-- One entry of the table of logarithms. -/
def logN (t : Array U64 1024#usize) (i : ℕ) : ℕ := (t.val[i]!).val

/-- The table holds log2(1 + i / 1024) with 32 binary places, rounded down. -/
def IsLogs (t : Array U64 1024#usize) : Prop :=
  ∀ i < 1024, (logN t i : ℝ) ≤ Real.logb 2 ((1024 + i : ℕ) / 1024) * 2 ^ 32 ∧ Real.logb 2 ((1024 + i : ℕ) / 1024) * 2 ^ 32 < logN t i + 1.001 ∧
    logN t i < 2 ^ 33

theorem logb_1024 {x : ℝ} (hx : 0 < x) : Real.logb 2 (x / 1024) = Real.logb 2 x - 10 := by
  rw [Real.logb_div hx.ne' (by norm_num)]
  have : Real.logb 2 (1024 : ℝ) = 10 := by rw [show (1024 : ℝ) = 2 ^ 10 by norm_num, Real.logb_pow]; norm_num
  rw [this]

theorem set_logN (t : Array U64 1024#usize) (i : Usize) (v : U64) (hi : i.val < 1024) (n : ℕ) :
    logN (t.set i v) n = if n = i.val then v.val else logN t n := by
  have hlen : t.val.length = 1024 := by simp
  unfold logN
  by_cases h : n = i.val
  · subst h; simp [hlen, hi]
  · simp [h, List.getElem!_eq_getElem?_getD, Ne.symm h]

/-- log2 of a number of 1024 or more is 10 or more, also after rounding down. -/
theorem log2_ge_ten (x : U64) (hx : 1024 ≤ x.val) : logs.log2_q44 x ⦃ (L : I64) => 10 * 2 ^ 44 ≤ L.val ⦄ := by
  unfold logs.log2_q44 logs.normalise logs.log_digits
  split
  · rename_i h; simp [h] at hx
  · step as ⟨m, e, h1, h2, h3⟩
    have he : 10 ≤ e.val := by
      by_contra hc
      have h1' : m.val * 2 ^ e.val = x.val * 2 ^ 63 := h1
      have a1 : 2 ^ e.val ≤ 2 ^ 9 := Nat.pow_le_pow_right (by norm_num) (by omega)
      have a2 : m.val < 2 ^ 64 := by scalar_tac
      have : m.val * 2 ^ e.val < 2 ^ 64 * 2 ^ 9 := by nlinarith [Nat.pos_of_ne_zero (show 2 ^ e.val ≠ 0 by positivity)]
      omega
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨R, r1, r2, r3⟩
    step as ⟨i3, hi3⟩
    step as ⟨L, hL⟩
    rw [hL, hi1, hi3, hi]; norm_num; omega

theorem logs_loop_spec (o : Array U64 1024#usize) (i : Usize) (hi : i.val ≤ 1024)
    (h : ∀ n < i.val, (logN o n : ℝ) ≤ Real.logb 2 ((1024 + n : ℕ) / 1024) * 2 ^ 32 ∧
      Real.logb 2 ((1024 + n : ℕ) / 1024) * 2 ^ 32 < logN o n + 1.001 ∧ logN o n < 2 ^ 33) :
    pile.logs_loop o i ⦃ t => IsLogs t ⦄ := by
  unfold pile.logs_loop
  have hlo : o.val.length = 1024 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < 1024 := by scalar_tac
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    have h2' : i2.val = 1024 + i.val := by rw [h2, h1]
    apply WP.spec_bind (WP.spec_and (log2_q44_spec i2 (by omega)) (log2_ge_ten i2 (by omega)))
    rintro L ⟨⟨l0, l1, l2, l3⟩, hL1'⟩
    have hx0 : (0 : ℝ) < i2.val := by rw [h2']; positivity
    have g1 : 10 ≤ Real.logb 2 i2.val := by
      calc (10 : ℝ) = Real.logb 2 ((2 : ℝ) ^ 10) := by rw [Real.logb_pow]; norm_num
        _ ≤ _ := by
          apply Real.logb_le_logb_of_le (by norm_num) (by positivity)
          rw [h2']; push_cast; norm_num
    have g2 : Real.logb 2 i2.val ≤ 11 := by
      calc _ ≤ Real.logb 2 ((2 : ℝ) ^ 11) := by
            apply Real.logb_le_logb_of_le (by norm_num) hx0
            have : i2.val ≤ 2048 := by omega
            norm_num; exact_mod_cast this
        _ = 11 := by rw [Real.logb_pow]; norm_num
    norm_num at l2 l3
    have hL2 : L.val ≤ 11 * 2 ^ 44 := by
      have : (L.val : ℝ) ≤ 11 * 2 ^ 44 := by norm_num; linarith
      exact_mod_cast this
    step as ⟨i4, h4⟩
    step as ⟨i5, h5⟩
    step as ⟨i6, h6⟩
    step as ⟨a, ha⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = i.val + 1 := h7
    have hs := set_logN o i i6 (by omega)
    rw [← ha] at hs
    apply logs_loop_spec a i7 (by omega)
    intro n hn
    rw [hs]
    by_cases hni : n = i.val
    · rw [ite_eq_left hni]
      have e5 : (i5.val : ℤ) = L.val - 10 * 2 ^ 44 := by rw [h5, h4]; norm_num
      have e5R : (i5.val : ℝ) = L.val - 10 * 2 ^ 44 := by exact_mod_cast e5
      obtain ⟨d1, d2⟩ := nat_div_real i5.val (b := 4096) (by norm_num)
      have e6 : i6.val = i5.val / 4096 := h6
      rw [← e6, e5R] at d1 d2
      rw [logb_1024 (by positivity), hni, ← h2']
      norm_num at d1 d2 ⊢
      refine ⟨by linarith, by linarith, by omega⟩
    · rw [ite_eq_right hni]; exact h n (by omega)
  · rename_i hge
    have : i.val = 1024 := by scalar_tac
    simp only [WP.spec_ok]
    intro n hn; exact h n (by omega)
termination_by 1024 - i.val
decreasing_by omega

@[step]
theorem logs_spec : pile.logs ⦃ t => IsLogs t ⦄ := by
  unfold pile.logs
  apply logs_loop_spec <;> simp

/-- One halving of the way up in `doubled`. -/
theorem doubled_stage (k : ℕ) (X : ℕ) (x e lim mul sub : U64) (hk : k ≤ 16) (hlim : lim.val = 2 ^ (48 - k)) (hmul : mul.val = 2 ^ k)
    (hsub : sub.val = k) (h1 : 2 ^ (48 - 2 * k) ≤ x.val) (h2 : x.val < 2 ^ 48) (h3 : e.val ≤ 47) (hX : 1 ≤ X)
    (h4 : x.val * 2 ^ e.val = X * 2 ^ 47) :
    (if x < lim then do
        let i ← x * mul
        let i1 ← e - sub
        ok (i, i1)
      else ok (x, e) : Result (U64 × U64)) ⦃ (r : U64 × U64) =>
      2 ^ (48 - k) ≤ r.1.val ∧ r.1.val < 2 ^ 48 ∧ r.2.val ≤ 47 ∧ r.1.val * 2 ^ r.2.val = X * 2 ^ 47 ⦄ := by
  have p1 : 2 ^ (48 - k) * 2 ^ k = 2 ^ 48 := by rw [← pow_add]; congr 1; omega
  have p2 : 2 ^ (48 - 2 * k) * 2 ^ k = 2 ^ (48 - k) := by rw [← pow_add]; congr 1; omega
  have p0 : 0 < 2 ^ k := by positivity
  split
  · rename_i hlt
    have hlt' : x.val < 2 ^ (48 - k) := by rw [← hlim]; scalar_tac
    have hm : x.val * 2 ^ k < 2 ^ 48 := by rw [← p1]; exact Nat.mul_lt_mul_of_pos_right hlt' p0
    have hke : k ≤ e.val := by
      by_contra hc
      have a1 : 2 ^ e.val < 2 ^ k := Nat.pow_lt_pow_right (by norm_num) (by omega)
      have a2 : x.val * 2 ^ e.val ≤ x.val * 2 ^ (k - 1) := by
        apply Nat.mul_le_mul_left; exact Nat.pow_le_pow_right (by norm_num) (by omega)
      have a3 : x.val * 2 ^ (k - 1) * 2 = x.val * 2 ^ k := by
        rw [mul_assoc, ← pow_succ]; congr 2; omega
      omega
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    refine ⟨?_, by rw [hi, hmul]; exact hm, by omega, ?_⟩
    · rw [hi, hmul, ← p2]; exact Nat.mul_le_mul_right _ h1
    · have : i1.val = e.val - k := by omega
      rw [hi, hmul, this, mul_assoc, ← pow_add, show k + (e.val - k) = e.val by omega, h4]
  · rename_i hge
    simp only [WP.spec_ok]
    refine ⟨by rw [← hlim]; scalar_tac, h2, h3, h4⟩

/-- `doubled` gives m between 2^47 and 2^48 and e with m 2^e = x 2^47. -/
@[step]
theorem doubled_spec (x : U64) (hx : 1 ≤ x.val) (hx2 : x.val < 2 ^ 48) :
    pile.doubled x ⦃ (r : U64 × U64) => 2 ^ 47 ≤ r.1.val ∧ r.1.val < 2 ^ 48 ∧ r.2.val ≤ 47 ∧ r.1.val * 2 ^ r.2.val = x.val * 2 ^ 47 ⦄ := by
  unfold pile.doubled
  apply WP.spec_bind (Pₘ := fun (r : U64 × U64) => 2 ^ 16 ≤ r.1.val ∧ r.1.val < 2 ^ 48 ∧ r.2.val ≤ 47 ∧ r.1.val * 2 ^ r.2.val = x.val * 2 ^ 47)
  · split
    · rename_i h
      have h' : x.val < 65536 := by scalar_tac
      step as ⟨i, hi⟩
      refine ⟨by omega, by omega, ?_⟩
      rw [hi]; norm_num; omega
    · rename_i h
      have h' : 65536 ≤ x.val := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨by norm_num; exact h', hx2, by simp, by simp⟩
  rintro ⟨x1, e1⟩ ⟨a1, a2, a3, a4⟩
  apply WP.spec_bind (doubled_stage 16 x.val x1 e1 _ _ _ (by norm_num) (by simp) (by simp) (by simp) a1 a2 a3 hx a4)
  rintro ⟨x2, e2⟩ ⟨b1, b2, b3, b4⟩
  apply WP.spec_bind (doubled_stage 8 x.val x2 e2 _ _ _ (by norm_num) (by simp) (by simp) (by simp) b1 b2 b3 hx b4)
  rintro ⟨x3, e3⟩ ⟨c1, c2, c3, c4⟩
  apply WP.spec_bind (doubled_stage 4 x.val x3 e3 _ _ _ (by norm_num) (by simp) (by simp) (by simp) c1 c2 c3 hx c4)
  rintro ⟨x4, e4⟩ ⟨d1, d2, d3, d4⟩
  apply WP.spec_bind (doubled_stage 2 x.val x4 e4 _ _ _ (by norm_num) (by simp) (by simp) (by simp) d1 d2 d3 hx d4)
  rintro ⟨x5, e5⟩ ⟨g1, g2, g3, g4⟩
  exact doubled_stage 1 x.val x5 e5 _ _ _ (by norm_num) (by simp) (by simp) (by simp) g1 g2 g3 hx g4

/-- log(1 + v) for v up to 1/1024, by the first terms of its series. -/
theorem log_series {v : ℝ} (h0 : 0 ≤ v) (h1 : v ≤ 1 / 1024) :
    v - v ^ 2 / 2 ≤ Real.log (1 + v) ∧ Real.log (1 + v) ≤ v - v ^ 2 / 2 + 0.3344 * v ^ 3 := by
  have h := Real.abs_log_sub_add_sum_range_le (x := -v) (by rw [abs_neg, abs_of_nonneg h0]; linarith) 3
  simp only [Finset.sum_range_succ, Finset.sum_range_zero, abs_neg, abs_of_nonneg h0, sub_neg_eq_add] at h
  have hb : v ^ (3 + 1) / (1 - v) ≤ v ^ 3 / 1023 := by
    rw [div_le_iff₀ (by linarith)]
    have : 0 ≤ v ^ 3 := by positivity
    nlinarith
  have hv3 : 0 ≤ v ^ 3 := by positivity
  rw [abs_le] at h
  obtain ⟨a, b⟩ := h
  norm_num at a b hb ⊢
  constructor <;> nlinarith

theorem inv_log_two : 24204406 / 2 ^ 24 ≤ (Real.log 2)⁻¹ ∧ (Real.log 2)⁻¹ ≤ 24204406.36 / 2 ^ 24 := by
  have a := Real.log_two_gt_d9
  have b := Real.log_two_lt_d9
  have h0 : (0 : ℝ) < Real.log 2 := by linarith
  constructor
  · rw [le_inv_comm₀ (by norm_num) h0]; refine b.le.trans ?_; norm_num
  · rw [inv_le_comm₀ h0 (by norm_num)]; refine le_trans ?_ a.le; norm_num

/-- The fine part of `log` in whole numbers against log2(1 + v), in units of 2^-32. -/
theorem fine_part {v : ℝ} (h0 : 0 ≤ v) (h1 : v ≤ 1 / 1024) (u : ℕ) (hu1 : (u : ℝ) ≤ v * 2 ^ 48) (hu2 : v * 2 ^ 48 < u + 1) :
    u / 128 * (u / 128) / 2 ^ 35 ≤ u ∧ u < 2 ^ 38 + 1 ∧
    (((u - u / 128 * (u / 128) / 2 ^ 35) * 24204406 / 2 ^ 40 : ℕ) : ℝ) ≤ Real.logb 2 (1 + v) * 2 ^ 32 + 1 / 2 ^ 14 ∧
    Real.logb 2 (1 + v) * 2 ^ 32 < (((u - u / 128 * (u / 128) / 2 ^ 35) * 24204406 / 2 ^ 40 : ℕ) : ℝ) + 3.04 := by
  have hub : (u : ℝ) ≤ 2 ^ 38 := by linarith
  have hubN : u ≤ 2 ^ 38 := by exact_mod_cast hub
  obtain ⟨h, hh⟩ : ∃ h, h = u / 128 := ⟨_, rfl⟩
  rw [← hh]
  obtain ⟨g, hg⟩ : ∃ g, g = h * h / 2 ^ 35 := ⟨_, rfl⟩
  rw [← hg]
  have hhb : h ≤ 2 ^ 31 := by omega
  have hgu : g ≤ u := by
    rw [hg]
    calc h * h / 2 ^ 35 ≤ 2 ^ 31 * h / 2 ^ 35 := Nat.div_le_div_right (Nat.mul_le_mul_right _ hhb)
      _ ≤ u := by omega
  refine ⟨hgu, by omega, ?_⟩
  obtain ⟨a1, a2⟩ := nat_div_real u (b := 128) (by norm_num)
  rw [← hh] at a1 a2
  obtain ⟨b1, b2⟩ := nat_div_real (h * h) (b := 2 ^ 35) (by norm_num)
  rw [← hg] at b1 b2
  obtain ⟨c1, c2⟩ := nat_div_real ((u - g) * 24204406) (b := 2 ^ 40) (by norm_num)
  set C : ℝ := (((u - g) * 24204406 / 2 ^ 40 : ℕ) : ℝ)
  push_cast [Nat.cast_sub hgu] at b1 b2 c1 c2
  have h0R : (0 : ℝ) ≤ h := Nat.cast_nonneg _
  -- h^2 / 2^35 against v^2 2^47
  have e1 : (h : ℝ) ≤ v * 2 ^ 41 := by norm_num at a1 hu1 ⊢; linarith
  have e2 : v * 2 ^ 41 - 1.01 ≤ h := by norm_num at a2 hu2 ⊢; linarith
  have e3 : (h : ℝ) * h ≤ (v * 2 ^ 41) * (v * 2 ^ 41) := by gcongr
  have e4 : (v * 2 ^ 41) * (v * 2 ^ 41) - 2.02 * (v * 2 ^ 41) ≤ (h : ℝ) * h := by
    nlinarith [mul_nonneg h0 (by positivity : (0:ℝ) ≤ 2 ^ 41)]
  have e5 : (h : ℝ) * h / 2 ^ 35 ≤ v ^ 2 * 2 ^ 47 := by
    rw [div_le_iff₀ (by positivity)]; calc _ ≤ _ := e3
      _ = _ := by ring
  have e6 : v ^ 2 * 2 ^ 47 - 0.13 ≤ (h : ℝ) * h / 2 ^ 35 := by
    rw [le_div_iff₀ (by positivity)]
    refine le_trans ?_ e4
    norm_num; nlinarith
  obtain ⟨l1, l2⟩ := log_series h0 h1
  obtain ⟨k1, k2⟩ := inv_log_two
  have hL : Real.logb 2 (1 + v) = Real.log (1 + v) * (Real.log 2)⁻¹ := by unfold Real.logb; rw [div_eq_mul_inv]
  rw [hL]
  set A := Real.log (1 + v)
  set c := (Real.log 2)⁻¹
  have hw : 0 ≤ v - v ^ 2 / 2 := by nlinarith
  have hw2 : v - v ^ 2 / 2 ≤ 1 / 1024 := by nlinarith [sq_nonneg v]
  have hv3 : v ^ 3 ≤ 1 / 2 ^ 30 := by
    calc v ^ 3 ≤ (1 / 1024) ^ 3 := by gcongr
      _ = _ := by norm_num
  have m1 : (v - v ^ 2 / 2) * (24204406 / 2 ^ 24) ≤ A * c := by
    apply mul_le_mul l1 k1 (by norm_num) (le_trans hw l1)
  have m2 : A * c ≤ (v - v ^ 2 / 2 + 0.3344 / 2 ^ 30) * (24204406.36 / 2 ^ 24) := by
    apply mul_le_mul (l2.trans (by linarith)) k2 (le_trans (by norm_num) k1) (by positivity)
  norm_num at m1 m2 c1 c2 b1 b2 e5 e6 hu1 hu2 hw hw2 ⊢
  constructor
  · nlinarith
  · nlinarith

/-- **The logarithm the search scores with is right to a billionth**: with 32 binary places, at most 4.05 units too low and never
more than 2^-14 of a unit too high. -/
theorem log_spec (t : Array U64 1024#usize) (x : U64) (ht : IsLogs t) (hx : 1 ≤ x.val) (hx2 : x.val < 2 ^ 48) :
    pile.log t x ⦃ (l : U64) => l.val < 48 * 2 ^ 32 + 1 ∧ (l.val : ℝ) ≤ Real.logb 2 x.val * 2 ^ 32 + 1 / 2 ^ 14 ∧
      Real.logb 2 x.val * 2 ^ 32 < l.val + 4.05 ⦄ := by
  unfold pile.log
  step as ⟨m, e, h1, h2, h3, h4⟩
  step as ⟨i, hi⟩
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  have hiN : 1024 ≤ i.val ∧ i.val < 2048 := by omega
  step as ⟨u, hu⟩
  have hiR : (0 : ℝ) < i.val := by have : 0 < i.val := by omega
                                   exact_mod_cast this
  have hi1b : i1.val < 2 ^ 37 := by omega
  set v : ℝ := (i1.val : ℝ) / (i.val * 2 ^ 37) with hv
  have hv0 : 0 ≤ v := by positivity
  have hv1 : v ≤ 1 / 1024 := by
    rw [hv, div_le_iff₀ (by positivity)]
    have a1 : (i1.val : ℝ) ≤ 2 ^ 37 := by exact_mod_cast hi1b.le
    have a2 : (1024 : ℝ) ≤ i.val := by exact_mod_cast hiN.1
    nlinarith
  have hur : (u.val : ℝ) ≤ v * 2 ^ 48 ∧ v * 2 ^ 48 < u.val + 1 := by
    have := nat_div_real (i1.val * 2048) (b := i.val) (by omega)
    rw [show i1.val * 2048 / i.val = u.val by rw [hu, hi2]] at this
    have e : ((i1.val * 2048 : ℕ) : ℝ) / i.val = v * 2 ^ 48 := by rw [hv]; push_cast; field_simp; norm_num
    rw [e] at this; exact this
  obtain ⟨f1, f2, f3, f4⟩ := fine_part hv0 hv1 u.val hur.1 hur.2
  step as ⟨h, hh⟩
  have hhb : h.val ≤ 2 ^ 31 := by omega
  have hh2 : h.val * h.val ≤ 2 ^ 31 * 2 ^ 31 := Nat.mul_le_mul hhb hhb
  step with times_spec as ⟨i3, hi3⟩
  step as ⟨i4, hi4⟩
  have hi4' : i4.val = u.val / 128 * (u.val / 128) / 2 ^ 35 := by rw [hi4, hi3, hh]; norm_num
  step as ⟨s, hs⟩
  step as ⟨i5, hi5⟩
  step as ⟨i6, hi6⟩
  step as ⟨i7, hi7⟩
  step as ⟨i8, hi8⟩
  have hi7' : i7.val = i.val - 1024 := by omega
  obtain ⟨t1, t2, t3⟩ := ht i7.val (by omega)
  have hi8' : i8.val = logN t i7.val := by
    unfold logN; rw [hi8, List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem]; rfl
  rw [← hi8'] at t1 t2 t3
  step as ⟨i9, hi9⟩
  have hsN : s.val = u.val - u.val / 128 * (u.val / 128) / 2 ^ 35 := by omega
  have hsb : s.val ≤ 2 ^ 38 := by omega
  have hs2 : s.val * 24204406 ≤ 2 ^ 38 * 24204406 := Nat.mul_le_mul hsb (by simp)
  step with times_spec as ⟨i10, hi10⟩
  step as ⟨i11, hi11⟩
  have hi11' : i11.val = (u.val - u.val / 128 * (u.val / 128) / 2 ^ 35) * 24204406 / 2 ^ 40 := by rw [hi11, hi10, hsN]; simp
  rw [← hi11'] at f3 f4
  have hi11b : i11.val < 2 ^ 24 := by omega
  step as ⟨l, hl⟩
  -- the log of x in parts
  have key : Real.logb 2 x.val = e.val + Real.logb 2 ((1024 + i7.val : ℕ) / 1024) + Real.logb 2 (1 + v) := by
    have hm : (m.val : ℝ) = i.val * 2 ^ 37 + i1.val := by
      have : m.val = i.val * 2 ^ 37 + i1.val := by omega
      exact_mod_cast this
    have hxm : (x.val : ℝ) * 2 ^ 47 = m.val * 2 ^ e.val := by exact_mod_cast h4.symm
    have e1 : (x.val : ℝ) = 2 ^ e.val * (((1024 + i7.val : ℕ) / 1024) * (1 + v)) := by
      have : ((1024 + i7.val : ℕ) : ℝ) = i.val := by rw [hi7']; congr 1; omega
      rw [this, hv]
      field_simp
      rw [hm] at hxm
      norm_num at hxm ⊢; linarith
    rw [e1, Real.logb_mul (by positivity) (by positivity), Real.logb_mul (by positivity) (by positivity), Real.logb_pow]
    norm_num; ring
  have hlv : (l.val : ℝ) = e.val * 2 ^ 32 + i8.val + i11.val := by
    have : l.val = e.val * 2 ^ 32 + i8.val + i11.val := by rw [hl, hi9, hi5]; norm_num
    exact_mod_cast this
  have r1 : (l.val : ℝ) ≤ Real.logb 2 x.val * 2 ^ 32 + 1 / 2 ^ 14 := by rw [key, hlv]; linarith
  refine ⟨?_, r1, ?_⟩
  · have hx48 : Real.logb 2 x.val ≤ 48 := by
      calc _ ≤ Real.logb 2 ((2 : ℝ) ^ 48) := by
            apply Real.logb_le_logb_of_le (by norm_num) (by exact_mod_cast hx) (by exact_mod_cast hx2.le)
        _ = 48 := by rw [Real.logb_pow]; norm_num
    have : (l.val : ℝ) < 48 * 2 ^ 32 + 1 := by linarith
    exact_mod_cast this
  · rw [key, hlv]; norm_num at t2 f4 ⊢; linarith

/-- x log2 x. -/
def xlog (x : ℕ) : ℝ := x * Real.logb 2 x

/-- `term` is x log2 x to within x billionths and 2 units: at most x 4.05 / 2^32 + 2 too low, at most x / 2^46 too high. -/
@[step]
theorem term_spec (t : Array U64 1024#usize) (x : U64) (ht : IsLogs t) (hx2 : x.val < 2 ^ 48) :
    pile.term t x ⦃ (r : U64) => r.val < 2 ^ 55 ∧ (r.val : ℝ) ≤ xlog x.val + x.val / 2 ^ 46 ∧
      xlog x.val < r.val + x.val * (4.05 / 2 ^ 32) + 2.001 ⦄ := by
  unfold pile.term
  split
  · rename_i h
    simp only [WP.spec_ok]
    rw [h]; simp [xlog]; norm_num
  · rename_i h
    have hx1 : 1 ≤ x.val := by scalar_tac
    step with log_spec as ⟨l, l1, l2, l3⟩
    step as ⟨low, hlow⟩
    step as ⟨i, hi⟩
    have hib : i.val ≤ 48 := by omega
    have hxi : x.val * i.val ≤ 2 ^ 48 * 48 := Nat.mul_le_mul hx2.le hib
    step with times_spec as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    have hlowb : low.val < 2 ^ 32 := by omega
    have b2 : i2.val * low.val < 2 ^ 32 * 2 ^ 32 := Nat.mul_lt_mul'' (by omega) hlowb
    step with times_spec as ⟨i3, hi3⟩
    step as ⟨i4, hi4⟩
    step as ⟨i5, hi5⟩
    step as ⟨i6, hi6⟩
    have b6 : i6.val * low.val < 2 ^ 16 * 2 ^ 32 := Nat.mul_lt_mul'' (by omega) hlowb
    step with times_spec as ⟨i7, hi7⟩
    step as ⟨i8, hi8⟩
    step as ⟨r, hr⟩
    have hrb : r.val < 2 ^ 55 := by omega
    obtain ⟨p1, p2⟩ := nat_div_real i3.val (b := 65536) (by norm_num)
    obtain ⟨q1, q2⟩ := nat_div_real i7.val (b := 4294967296) (by norm_num)
    rw [show i3.val / 65536 = i4.val by rw [hi4], hi3] at p1 p2
    rw [show i7.val / 4294967296 = i8.val by rw [hi8], hi7] at q1 q2
    have hrR : (r.val : ℝ) = x.val * i.val + i4.val + i8.val := by
      have : r.val = x.val * i.val + i4.val + i8.val := by rw [hr, hi5, hi1]
      exact_mod_cast this
    have hlR : (l.val : ℝ) = i.val * 2 ^ 32 + low.val := by
      have : l.val = i.val * 2 ^ 32 + low.val := by omega
      exact_mod_cast this
    have hxR : (x.val : ℝ) = i2.val * 2 ^ 16 + i6.val := by
      have : x.val = i2.val * 2 ^ 16 + i6.val := by omega
      exact_mod_cast this
    have e : (x.val : ℝ) * l.val / 2 ^ 32 = x.val * i.val + (i2.val * low.val : ℕ) / 65536 + (i6.val * low.val : ℕ) / 4294967296 := by
      rw [hlR, mul_add, add_div]
      have : (x.val : ℝ) * low.val = i2.val * 2 ^ 16 * low.val + i6.val * low.val := by rw [hxR]; ring
      rw [this]; push_cast; ring
    have x0 : (0 : ℝ) < x.val := by exact_mod_cast hx1
    have k1 : (x.val : ℝ) * l.val / 2 ^ 32 ≤ xlog x.val + x.val / 2 ^ 46 := by
      unfold xlog
      have := mul_le_mul_of_nonneg_left l2 x0.le
      rw [div_le_iff₀ (by positivity)]
      calc _ ≤ _ := this
        _ = _ := by ring
    have k2 : xlog x.val < (x.val : ℝ) * l.val / 2 ^ 32 + x.val * (4.05 / 2 ^ 32) := by
      unfold xlog
      have := mul_lt_mul_of_pos_left l3 x0
      have e2 : (x.val : ℝ) * l.val / 2 ^ 32 + x.val * (4.05 / 2 ^ 32) = x.val * (l.val + 4.05) / 2 ^ 32 := by ring
      rw [e2, lt_div_iff₀ (by positivity)]
      calc _ = _ := by ring
        _ < _ := this
    refine ⟨hrb, ?_, ?_⟩
    · rw [hrR]; norm_num at p1 q1 e k1 ⊢; linarith
    · rw [hrR]; norm_num at p2 q2 e k2 ⊢; linarith

/-! ## The energies of the keys -/

instance : Inhabited pile.Bin := ⟨⟨0#usize, 0#u64⟩⟩

/-- Cent of the grid that bin i lies on while its key is in equal temperament. -/
def atN (bins : Slice pile.Bin) (i : ℕ) : ℕ := (bins.val[i]!).at.val
/-- Energy of bin i. -/
def enN (bins : Slice pile.Bin) (i : ℕ) : ℕ := (bins.val[i]!).energy.val
/-- Where the bins of key n begin; those of the last key stop at 88. -/
def eN (ends : Array Usize 89#usize) (n : ℕ) : ℕ := (ends.val[n]!).val

/-- What `in_order`, `energy` and `total` check: every key has its own stretch of bins, on rising cents between 700 and 12,100, and all
energy together is `all`, at most 2^47. -/
structure Good (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (all : ℕ) : Prop where
  mono : ∀ n < 88, eN ends n ≤ eN ends (n + 1)
  len : eN ends 88 ≤ bins.val.length
  rise : ∀ n < 88, ∀ i j, eN ends n ≤ i → i < j → j < eN ends (n + 1) → atN bins i < atN bins j
  grid : ∀ n < 88, ∀ i, eN ends n ≤ i → i < eN ends (n + 1) → 700 ≤ atN bins i ∧ atN bins i < 12100
  sum : ∑ n ∈ Finset.range 88, ∑ i ∈ Finset.Ico (eN ends n) (eN ends (n + 1)), enN bins i = all
  most : all ≤ 2 ^ 47

theorem BINS_val : pile.BINS.val = 12800 := by simp [global_simps]
theorem MOST_val : pile.MOST.val = 2 ^ 47 := by simp [global_simps]

@[step]
theorem ends_spec (ends : Array Usize 89#usize) (n : Usize) (h : n.val < 89) :
    Array.index_usize ends n ⦃ (r : Usize) => r.val = eN ends n.val ⦄ := by
  have hl : ends.val.length = 89 := by simp
  step as ⟨r, hr⟩
  unfold eN; rw [hr, List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem]; rfl

@[step]
theorem bin_spec (bins : Slice pile.Bin) (i : Usize) (h : i.val < bins.val.length) :
    Slice.index_usize bins i ⦃ (b : pile.Bin) => b.at.val = atN bins i.val ∧ b.energy.val = enN bins i.val ⦄ := by
  step as ⟨r, hr⟩
  unfold atN enN
  rw [hr, List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem h]
  exact ⟨rfl, rfl⟩

theorem mono_le {ends : Array Usize 89#usize} (h : ∀ n < 88, eN ends n ≤ eN ends (n + 1)) {a b : ℕ} (hab : a ≤ b) (hb : b ≤ 88) :
    eN ends a ≤ eN ends b := by
  induction b, hab using Nat.le_induction with
  | base => exact le_refl _
  | succ k hk ih => exact (ih (by omega)).trans (h k (by omega))

@[step]
theorem in_order_loop_spec (ends : Array Usize 89#usize) (len n : Usize) (hn : n.val ≤ 88) (h : ∀ m < n.val, eN ends m ≤ eN ends (m + 1)) :
    pile.in_order_loop ends len n ⦃ (r : Bool) => r = true ↔ (∀ m < 88, eN ends m ≤ eN ends (m + 1)) ∧ eN ends 88 ≤ len.val ⦄ := by
  unfold pile.in_order_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by have := KEYS_val; scalar_tac
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    have hi1' : i1.val = n.val + 1 := hi1
    rw [hi1'] at hi2
    split
    · rename_i hgt
      simp only [WP.spec_ok]
      have : i2.val < i.val := by scalar_tac
      constructor
      · intro hc; cases hc
      · rintro ⟨h1, _⟩; have := h1 n.val hlt'; omega
    · rename_i hle
      have : i.val ≤ i2.val := by scalar_tac
      apply in_order_loop_spec ends len i1 (by omega)
      intro m hm
      by_cases e : m = n.val
      · rw [e, ← hi, ← hi2]; exact this
      · exact h m (by omega)
  · rename_i hge
    have hn' : n.val = 88 := by have := KEYS_val; scalar_tac
    have hk : pile.BINS.val = 12800 := BINS_val
    have hK : KEYS.val = 88 := KEYS_val
    step as ⟨i, hi⟩
    rw [hK] at hi
    rw [hn'] at h
    constructor
    · intro hc
      refine ⟨h, ?_⟩
      have : i ≤ len := by simpa using hc
      have : i.val ≤ len.val := by scalar_tac
      omega
    · rintro ⟨_, h2⟩
      have : i ≤ len := by scalar_tac
      simpa using this
termination_by 88 - n.val
decreasing_by omega

/-- `in_order` says yes exactly when every key has its own stretch of the bins. -/
@[step]
theorem in_order_spec (ends : Array Usize 89#usize) (len : Usize) :
    pile.in_order ends len ⦃ (r : Bool) => r = true ↔ (∀ m < 88, eN ends m ≤ eN ends (m + 1)) ∧ eN ends 88 ≤ len.val ⦄ := by
  unfold pile.in_order
  apply in_order_loop_spec <;> simp

theorem energy_loop_spec (bins : Slice pile.Bin) («to» : Usize) (s : U64) (low i : Usize) (ht : «to».val ≤ bins.val.length)
    (hs : s.val ≤ 2 ^ 47) :
    pile.energy_loop bins «to» s low i ⦃ (r : Option U64) => ∀ e, r = some e →
      e.val = s.val + ∑ k ∈ Finset.Ico i.val «to».val, enN bins k ∧ e.val ≤ 2 ^ 47 ∧
      (∀ k, i.val ≤ k → k < «to».val → low.val ≤ atN bins k ∧ atN bins k < 12100) ∧
      ∀ k l, i.val ≤ k → k < l → l < «to».val → atN bins k < atN bins l ⦄ := by
  have hB := BINS_val
  have hM := MOST_val
  unfold pile.energy_loop
  split
  · rename_i hlt
    have hlt' : i.val < «to».val := by scalar_tac
    step as ⟨b, hb1, hb2⟩
    split
    · simp
    rename_i h1
    have h1' : low.val ≤ b.at.val := by scalar_tac
    step as ⟨i1, hi1⟩
    split
    · simp
    rename_i h2
    have h2' : b.at.val < 12100 := by scalar_tac
    split
    · simp
    rename_i h3
    have h3' : b.energy.val ≤ 2 ^ 47 := by scalar_tac
    step as ⟨low1, hl1⟩
    step as ⟨s1, hs1⟩
    split
    · simp
    rename_i h4
    have h4' : s1.val ≤ 2 ^ 47 := by scalar_tac
    step as ⟨i2, hi2⟩
    have hi2' : i2.val = i.val + 1 := hi2
    apply WP.spec_mono (energy_loop_spec bins «to» s1 low1 i2 ht h4')
    intro r hr e he
    obtain ⟨a1, a2, a3, a4⟩ := hr e he
    refine ⟨?_, a2, ?_, ?_⟩
    · rw [a1, hi2', hs1, Finset.sum_eq_sum_Ico_succ_bot hlt', hb2]; ring
    · intro k k1 k2
      by_cases hk : k = i.val
      · rw [hk]; omega
      · have := a3 k (by omega) k2; omega
    · intro k l k1 k2 k3
      by_cases hk : k = i.val
      · have := a3 l (by omega) k3; rw [hk]; omega
      · exact a4 k l (by omega) k2 k3
  · rename_i hge
    have hge' : «to».val ≤ i.val := by scalar_tac
    simp only [WP.spec_ok]
    intro e he
    cases he
    refine ⟨by rw [Finset.Ico_eq_empty (by omega)]; simp, hs, ?_, ?_⟩
    · intro k k1 k2; omega
    · intro k l k1 k2 k3; omega
termination_by «to».val - i.val
decreasing_by omega

theorem total_loop_spec (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (s : U64) (n : Usize) (hn : n.val ≤ 88)
    (hm : ∀ m < 88, eN ends m ≤ eN ends (m + 1)) (hl : eN ends 88 ≤ bins.val.length) (hs : s.val ≤ 2 ^ 47)
    (h1 : ∀ m < n.val, ∀ i j, eN ends m ≤ i → i < j → j < eN ends (m + 1) → atN bins i < atN bins j)
    (h2 : ∀ m < n.val, ∀ i, eN ends m ≤ i → i < eN ends (m + 1) → 700 ≤ atN bins i ∧ atN bins i < 12100)
    (h3 : ∑ m ∈ Finset.range n.val, ∑ i ∈ Finset.Ico (eN ends m) (eN ends (m + 1)), enN bins i = s.val) :
    pile.total_loop bins ends s n ⦃ (r : Option U64) => ∀ all, r = some all → Good bins ends all.val ⦄ := by
  have hM := MOST_val
  have hK := KEYS_val
  unfold pile.total_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    have hi1' : i1.val = n.val + 1 := hi1
    rw [hi1'] at hi2
    have hle : i2.val ≤ bins.val.length := by rw [hi2]; exact (mono_le hm (by omega) (le_refl _)).trans hl
    step with energy_loop_spec as ⟨o, ho⟩
    cases o with
    | none => simp
    | some e =>
      simp only
      obtain ⟨a1, a2, a3, a4⟩ := ho e rfl
      rw [hi, hi2] at a1 a3 a4
      step as ⟨s1, hs1⟩
      split
      · simp
      rename_i h4
      have h4' : s1.val ≤ 2 ^ 47 := by scalar_tac
      apply total_loop_spec bins ends s1 i1 (by omega) hm hl h4'
      · intro m hm' i j
        by_cases hmn : m = n.val
        · rw [hmn]; exact a4 i j
        · exact h1 m (by omega) i j
      · intro m hm' i k1 k2
        by_cases hmn : m = n.val
        · rw [hmn] at k1 k2; have := a3 i k1 k2; simpa using this
        · exact h2 m (by omega) i k1 k2
      · rw [hi1', Finset.sum_range_succ, h3, hs1, a1]; simp
  · rename_i hge
    have hn' : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro all ha
    cases ha
    rw [hn'] at h1 h2 h3
    exact ⟨hm, hl, h1, h2, h3, hs⟩
termination_by 88 - n.val
decreasing_by omega

/-- `total` never fails on bins that are in order, and when it gives a number the bins are good and that is all their energy. -/
@[step]
theorem total_spec (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (hm : ∀ m < 88, eN ends m ≤ eN ends (m + 1))
    (hl : eN ends 88 ≤ bins.val.length) :
    pile.total bins ends ⦃ (r : Option U64) => ∀ all, r = some all → Good bins ends all.val ⦄ := by
  unfold pile.total
  apply total_loop_spec <;> simp_all

/-! ## The pile -/

/-- The bins from a to b, one key's, lie on rising cents between 700 and 12,100. -/
structure Run (bins : Slice pile.Bin) (a b : ℕ) : Prop where
  rise : ∀ i j, a ≤ i → i < j → j < b → atN bins i < atN bins j
  grid : ∀ i, a ≤ i → i < b → 700 ≤ atN bins i ∧ atN bins i < 12100

theorem Good.run {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} (h : Good bins ends all) {n : ℕ} (hn : n < 88) :
    Run bins (eN ends n) (eN ends (n + 1)) := ⟨h.rise n hn, h.grid n hn⟩

/-- The cent that bin i lands on with its key moved s cents. -/
def land (bins : Slice pile.Bin) (s : ℤ) (i : ℕ) : ℕ := ((atN bins i : ℤ) + s).toNat

/-- What the bins from a to b, moved s cents, put on cent j. -/
def part (bins : Slice pile.Bin) (a b : ℕ) (s : ℤ) (j : ℕ) : ℕ := ∑ i ∈ Finset.Ico a b, if (atN bins i : ℤ) + s = j then enN bins i else 0

/-- The energy of the whole piano on cent j, with key n moved p n cents. -/
def pileAt (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) (j : ℕ) : ℕ :=
  ∑ n ∈ Finset.range 88, part bins (eN ends n) (eN ends (n + 1)) (p n) j

/-- What the array holds on cent j. -/
def valN (P : Array U64 12800#usize) (j : ℕ) : ℕ := (P.val[j]!).val

theorem Run.land {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) {i : ℕ} (h1 : a ≤ i) (h2 : i < b) :
    (land bins s i : ℤ) = atN bins i + s ∧ land bins s i < 12800 := by
  have := h.grid i h1 h2
  rw [abs_le] at hs
  unfold Tuning.land
  omega

theorem Run.inj {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) :
    Set.InjOn (Tuning.land bins s) (Finset.Ico a b : Set ℕ) := by
  intro i hi j hj hij
  simp only [Finset.coe_Ico, Set.mem_Ico] at hi hj
  have a1 := (h.land hs hi.1 hi.2).1
  have a2 := (h.land hs hj.1 hj.2).1
  rw [hij] at a1
  rcases lt_trichotomy i j with c | c | c
  · have := h.rise i j hi.1 c hj.2; omega
  · exact c
  · have := h.rise j i hj.1 c hi.2; omega

theorem Run.part_land {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) {i : ℕ} (h1 : a ≤ i) (h2 : i < b) :
    part bins a b s (Tuning.land bins s i) = enN bins i := by
  unfold part
  rw [Finset.sum_eq_single i]
  · rw [ite_eq_left (h.land hs h1 h2).1.symm]
  · intro k hk hki
    rw [ite_eq_right]
    intro hc
    have := h.inj hs (by simpa using hk) (by simpa using ⟨h1, h2⟩ : i ∈ (Finset.Ico a b : Set ℕ))
      (by rw [show Tuning.land bins s k = ((atN bins k : ℤ) + s).toNat from rfl, hc, Int.toNat_natCast])
    exact hki this
  · intro hc; exact absurd (Finset.mem_Ico.mpr ⟨h1, h2⟩) hc

theorem Run.part_off {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) {j : ℕ}
    (hj : j ∉ (Finset.Ico a b).image (Tuning.land bins s)) : part bins a b s j = 0 := by
  unfold part
  apply Finset.sum_eq_zero
  intro i hi
  rw [ite_eq_right]
  intro hc
  apply hj
  rw [Finset.mem_image]
  refine ⟨i, hi, ?_⟩
  rw [Finset.mem_Ico] at hi
  have := (h.land hs hi.1 hi.2).1
  omega

/-- A sum over the grid of something that only changes where the key lands is a sum over the key's bins. -/
theorem Run.sum_grid {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) {M : Type} [AddCommMonoid M]
    (f : ℕ → M) (hf : ∀ j, part bins a b s j = 0 → f j = 0) :
    ∑ j ∈ Finset.range 12800, f j = ∑ i ∈ Finset.Ico a b, f (Tuning.land bins s i) := by
  rw [← Finset.sum_image (h.inj hs)]
  symm
  apply Finset.sum_subset
  · intro j hj
    rw [Finset.mem_image] at hj
    obtain ⟨i, hi, rfl⟩ := hj
    rw [Finset.mem_Ico] at hi
    exact Finset.mem_range.mpr (h.land hs hi.1 hi.2).2
  · intro j _ hj
    exact hf j (h.part_off hs hj)

/-- No energy falls off the grid. -/
theorem Run.sum_part {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) :
    ∑ j ∈ Finset.range 12800, part bins a b s j = ∑ i ∈ Finset.Ico a b, enN bins i := by
  rw [h.sum_grid hs _ (fun j hj => hj)]
  apply Finset.sum_congr rfl
  intro i hi
  rw [Finset.mem_Ico] at hi
  exact h.part_land hs hi.1 hi.2

theorem Run.count {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) : (Finset.Ico a b).card ≤ 11400 := by
  have h1 : (Finset.Ico a b).card = ((Finset.Ico a b).image (atN bins)).card := by
    rw [Finset.card_image_of_injOn]
    intro i hi j hj hij
    simp only [Finset.coe_Ico, Set.mem_Ico] at hi hj
    rcases lt_trichotomy i j with c | c | c
    · have := h.rise i j hi.1 c hj.2; omega
    · exact c
    · have := h.rise j i hj.1 c hi.2; omega
  rw [h1]
  calc _ ≤ (Finset.Ico 700 12100).card := by
        apply Finset.card_le_card
        intro x hx
        rw [Finset.mem_image] at hx
        obtain ⟨i, hi, rfl⟩ := hx
        rw [Finset.mem_Ico] at hi ⊢
        exact h.grid i hi.1 hi.2
    _ = 11400 := by simp

/-- The energy never changes: with every key within 700 cents of equal temperament, the pile holds all of it. -/
theorem pileAt_sum {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} (h : Good bins ends all) {p : ℕ → ℤ}
    (hp : ∀ n < 88, |p n| ≤ 700) : ∑ j ∈ Finset.range 12800, pileAt bins ends p j = all := by
  unfold pileAt
  rw [Finset.sum_comm, ← h.sum]
  apply Finset.sum_congr rfl
  intro n hn
  rw [Finset.mem_range] at hn
  exact (h.run hn).sum_part (hp n hn)

theorem pileAt_le {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} (h : Good bins ends all) {p : ℕ → ℤ}
    (hp : ∀ n < 88, |p n| ≤ 700) {j : ℕ} (hj : j < 12800) : pileAt bins ends p j ≤ all := by
  rw [← pileAt_sum h hp]
  exact Finset.single_le_sum (f := pileAt bins ends p) (fun _ _ => Nat.zero_le _) (Finset.mem_range.mpr hj)

/-! ## Putting a key in and taking it out -/

theorem set_valN (P : Array U64 12800#usize) (i : Usize) (v : U64) (hi : i.val < 12800) (n : ℕ) :
    valN (P.set i v) n = if n = i.val then v.val else valN P n := by
  have hlen : P.val.length = 12800 := P.property
  unfold valN
  by_cases h : n = i.val
  · subst h; simp [hlen, hi]
  · simp [h, List.getElem!_eq_getElem?_getD, Ne.symm h]

@[step]
theorem pile_get_spec (P : Array U64 12800#usize) (j : Usize) (h : j.val < 12800) :
    Array.index_usize P j ⦃ (r : U64) => r.val = valN P j.val ⦄ := by
  have hl : P.val.length = 12800 := P.property
  step as ⟨r, hr⟩
  unfold valN; rw [hr, List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem]; rfl

@[step]
theorem pile_set_spec (P : Array U64 12800#usize) (j : Usize) (v : U64) (h : j.val < 12800) :
    Array.update P j v ⦃ (r : Array U64 12800#usize) => ∀ n, valN r n = if n = j.val then v.val else valN P n ⦄ := by
  have hl : P.val.length = 12800 := P.property
  step as ⟨r, hr⟩
  rw [hr]; exact set_valN P j v h _

@[step]
theorem cent_spec (bins : Slice pile.Bin) (i : ℕ) (b : pile.Bin) (s : I64) (hb : b.at.val = atN bins i) (h1 : atN bins i < 12800)
    (hs : |s.val| ≤ 700) (h2 : 0 ≤ (atN bins i : ℤ) + s.val) :
    pile.cent b s ⦃ (r : Usize) => r.val = land bins s.val i ⦄ := by
  rw [abs_le] at hs
  unfold pile.cent
  step as ⟨x, hx⟩
  step as ⟨y, hy⟩
  have h : (IScalar.hcast .Usize y : Usize).val = y.val.toNat := by
    have := cast_iu .Usize y ⟨by omega, by scalar_tac⟩
    simp only [lift, WP.spec_ok] at this
    have h3 : ((IScalar.hcast .Usize y : Usize).val : ℤ) = y.val := this
    omega
  rw [h, hy, hx, hb]; rfl

theorem part_bot (bins : Slice pile.Bin) {a b : ℕ} (hab : a < b) (s : ℤ) (j : ℕ) (hl : (land bins s a : ℤ) = atN bins a + s) :
    part bins a b s j = (if j = land bins s a then enN bins a else 0) + part bins (a + 1) b s j := by
  unfold part
  rw [Finset.sum_eq_sum_Ico_succ_bot hab]
  congr 1
  by_cases h : j = land bins s a
  · rw [ite_eq_left h, ite_eq_left (by rw [h, hl])]
  · rw [ite_eq_right h, ite_eq_right (by omega)]

theorem Run.tail {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) : Run bins (a + 1) b :=
  ⟨fun i j h1 h2 h3 => h.rise i j (by omega) h2 h3, fun i h1 h2 => h.grid i (by omega) h2⟩

/-- Putting a key in adds its bins to the pile, each on its own cent. -/
theorem put_loop_spec (P : Array U64 12800#usize) (bins : Slice pile.Bin) («to» : Usize) (s : I64) (i : Usize)
    (ht : «to».val ≤ bins.val.length) (hr : Run bins i.val «to».val) (hs : |s.val| ≤ 700)
    (hm : ∀ j < 12800, valN P j + part bins i.val «to».val s.val j < 2 ^ 64) :
    pile.put_loop P bins «to» s i ⦃ (R : Array U64 12800#usize) => ∀ j < 12800, valN R j = valN P j + part bins i.val «to».val s.val j ⦄ := by
  unfold pile.put_loop
  split
  · rename_i hlt
    have hlt' : i.val < «to».val := by scalar_tac
    obtain ⟨g1, g2⟩ := hr.grid i.val (le_refl _) hlt'
    obtain ⟨l1, l2⟩ := hr.land hs (le_refl _) hlt'
    have hb := part_bot bins hlt' s.val
    step as ⟨b, hb1, hb2⟩
    step with (cent_spec bins i.val) as ⟨j, hj⟩
    step as ⟨x, hx⟩
    have hmj := hm j.val (by omega)
    rw [hb j.val l1, ite_eq_left hj] at hmj
    step as ⟨y, hy⟩
    step as ⟨Q, hQ⟩
    step as ⟨i3, hi3⟩
    have hi3' : i3.val = i.val + 1 := hi3
    have hmQ : ∀ j < 12800, valN P j + part bins i.val «to».val s.val j = valN Q j + part bins i3.val «to».val s.val j := by
      intro k hk
      rw [hQ k, hb k l1, hi3', hj]
      by_cases h : k = land bins s.val i.val
      · rw [ite_eq_left h, ite_eq_left h, hy, hx, hb2, h, hj]; ring
      · rw [ite_eq_right h, ite_eq_right h]; ring
    apply WP.spec_mono (put_loop_spec Q bins «to» s i3 ht (by rw [hi3']; exact hr.tail) hs (fun k hk => by rw [← hmQ k hk]; exact hm k hk))
    intro R hR k hk
    rw [hR k hk, hmQ k hk]
  · rename_i hge
    have hge' : «to».val ≤ i.val := by scalar_tac
    simp only [WP.spec_ok]
    intro j hj
    unfold part; rw [Finset.Ico_eq_empty (by omega)]; simp
termination_by «to».val - i.val
decreasing_by omega

/-- Taking it out takes just that away, and never goes below nothing. -/
theorem take_loop_spec (P : Array U64 12800#usize) (bins : Slice pile.Bin) («to» : Usize) (s : I64) (i : Usize)
    (ht : «to».val ≤ bins.val.length) (hr : Run bins i.val «to».val) (hs : |s.val| ≤ 700)
    (hm : ∀ j < 12800, part bins i.val «to».val s.val j ≤ valN P j) :
    pile.take_loop P bins «to» s i ⦃ (R : Array U64 12800#usize) => ∀ j < 12800, valN R j + part bins i.val «to».val s.val j = valN P j ⦄ := by
  unfold pile.take_loop
  split
  · rename_i hlt
    have hlt' : i.val < «to».val := by scalar_tac
    obtain ⟨g1, g2⟩ := hr.grid i.val (le_refl _) hlt'
    obtain ⟨l1, l2⟩ := hr.land hs (le_refl _) hlt'
    have hb := part_bot bins hlt' s.val
    step as ⟨b, hb1, hb2⟩
    step with (cent_spec bins i.val) as ⟨j, hj⟩
    step as ⟨x, hx⟩
    have hmj := hm j.val (by omega)
    rw [hb j.val l1, ite_eq_left hj] at hmj
    step as ⟨y, hy⟩
    step as ⟨Q, hQ⟩
    step as ⟨i3, hi3⟩
    have hi3' : i3.val = i.val + 1 := hi3
    have hmQ : ∀ k < 12800, valN Q k + (if k = j.val then enN bins i.val else 0) = valN P k := by
      intro k hk
      rw [hQ k]
      by_cases h : k = j.val
      · rw [ite_eq_left h, ite_eq_left h, h]; omega
      · rw [ite_eq_right h, ite_eq_right h]; ring
    have hpk : ∀ k, part bins i.val «to».val s.val k = (if k = j.val then enN bins i.val else 0) + part bins i3.val «to».val s.val k := by
      intro k; rw [hb k l1, hi3', hj]
    apply WP.spec_mono (take_loop_spec Q bins «to» s i3 ht (by rw [hi3']; exact hr.tail) hs
      (fun k hk => by have a1 := hm k hk; have a2 := hmQ k hk; rw [hpk k] at a1; omega))
    intro R hR k hk
    have a1 := hR k hk; have a2 := hmQ k hk; rw [hpk k]; omega
  · rename_i hge
    have hge' : «to».val ≤ i.val := by scalar_tac
    simp only [WP.spec_ok]
    intro j hj
    unfold part; rw [Finset.Ico_eq_empty (by omega)]; simp
termination_by «to».val - i.val
decreasing_by omega

/-! ## How tight the pile is -/

/-- How tight a pile is: the sum over the grid of x log2 x. With the same energy in all, tighter is a lower entropy (`entropy_eq`). -/
def tightR (T : ℕ → ℕ) : ℝ := ∑ j ∈ Finset.range 12800, xlog (T j)

/-- How much tighter the pile T gets with the bins from a to b added, moved s cents. -/
def gainR (bins : Slice pile.Bin) (a b : ℕ) (s : ℤ) (T : ℕ → ℕ) : ℝ :=
  ∑ i ∈ Finset.Ico a b, (xlog (T (land bins s i) + enN bins i) - xlog (T (land bins s i)))

theorem tight_add {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) (T : ℕ → ℕ) :
    tightR (fun j => T j + part bins a b s j) = tightR T + gainR bins a b s T := by
  have h1 := h.sum_grid hs (fun j => xlog (T j + part bins a b s j) - xlog (T j)) (by intro j hj; simp only [hj]; simp)
  rw [Finset.sum_sub_distrib] at h1
  unfold tightR gainR
  have h2 : ∑ i ∈ Finset.Ico a b, (xlog (T (Tuning.land bins s i) + part bins a b s (Tuning.land bins s i)) - xlog (T (Tuning.land bins s i))) =
      ∑ i ∈ Finset.Ico a b, (xlog (T (Tuning.land bins s i) + enN bins i) - xlog (T (Tuning.land bins s i))) := by
    apply Finset.sum_congr rfl
    intro i hi
    rw [Finset.mem_Ico] at hi
    rw [h.part_land hs hi.1 hi.2]
  linarith

theorem usize_lt (x : Usize) : x.val < 2 ^ 64 := by
  have h := x.hBounds
  simp only [UScalarTy.Usize_numBits_eq] at h
  exact lt_of_lt_of_le h (Nat.pow_le_pow_right (by norm_num) (by rcases System.Platform.numBits_eq with h | h <;> omega))

theorem gain_loop_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) («to» : Usize) (s : I64) (g : I128)
    (i : Usize) (tab : IsLogs t) (ht : «to».val ≤ bins.val.length) (hi : i.val ≤ «to».val) (hr : Run bins i.val «to».val) (hs : |s.val| ≤ 700)
    (hm : ∀ k, i.val ≤ k → k < «to».val → valN P (land bins s.val k) + enN bins k < 2 ^ 48) (hg : |g.val| ≤ i.val * 2 ^ 55) :
    pile.gain_loop t P bins «to» s g i ⦃ (r : I128) => |r.val| ≤ «to».val * 2 ^ 55 ∧
      |(r.val : ℝ) - g.val - gainR bins i.val «to».val s.val (valN P)| ≤
        ∑ k ∈ Finset.Ico i.val «to».val, ((2 * valN P (land bins s.val k) + enN bins k : ℝ) * (4.05 / 2 ^ 32) + 2.001) ⦄ := by
  have hto := usize_lt «to»
  unfold pile.gain_loop
  split
  · rename_i hlt
    have hlt' : i.val < «to».val := by scalar_tac
    obtain ⟨g1, g2⟩ := hr.grid i.val (le_refl _) hlt'
    obtain ⟨l1, l2⟩ := hr.land hs (le_refl _) hlt'
    have hmi := hm i.val (le_refl _) hlt'
    step as ⟨b, hb1, hb2⟩
    step with (cent_spec bins i.val) as ⟨j, hj⟩
    step as ⟨x, hx⟩
    rw [hj] at hx
    step as ⟨y, hy⟩
    have hy' : y.val = valN P (land bins s.val i.val) + enN bins i.val := by rw [hy, hx, hb2]
    step as ⟨i3, a1, a2, a3⟩
    step as ⟨i4, hi4⟩
    step as ⟨i5, c1, c2, c3⟩
    step as ⟨i6, hi6⟩
    step as ⟨i7, hi7⟩
    have hgg := abs_le.mp hg
    have hd : |i7.val| ≤ 2 ^ 55 := by rw [hi7, hi4, hi6, abs_le]; constructor <;> omega
    have hdd := abs_le.mp hd
    have hii : (i.val : ℤ) * 2 ^ 55 ≤ 2 ^ 64 * 2 ^ 55 := by
      have : (i.val : ℤ) ≤ 2 ^ 64 := by omega
      gcongr
    step as ⟨s1, hs1⟩
    step as ⟨i8, hi8⟩
    have hi8' : i8.val = i.val + 1 := hi8
    have hg1 : |s1.val| ≤ i8.val * 2 ^ 55 := by
      rw [hs1, hi8']; push_cast; rw [abs_le]; constructor <;> linarith [hgg.1, hgg.2, hdd.1, hdd.2]
    apply WP.spec_mono (gain_loop_spec t P bins «to» s s1 i8 tab ht (by omega) (by rw [hi8']; exact hr.tail) hs
      (fun k h1 h2 => hm k (by omega) h2) hg1)
    rintro r ⟨r1, r2⟩
    refine ⟨r1, ?_⟩
    unfold gainR at r2 ⊢
    rw [hi8'] at r2
    rw [Finset.sum_eq_sum_Ico_succ_bot hlt', Finset.sum_eq_sum_Ico_succ_bot hlt']
    have e1 : (s1.val : ℝ) = g.val + (i3.val - i5.val) := by
      have : s1.val = g.val + ((i3.val : ℤ) - (i5.val : ℤ)) := by rw [hs1, hi7, hi4, hi6]
      rw [this]; push_cast; ring
    rw [e1] at r2
    rw [hy'] at a2 a3
    rw [hx] at c2 c3
    push_cast at a2 a3
    have n1 : (0 : ℝ) ≤ valN P (land bins s.val i.val) := Nat.cast_nonneg _
    have n2 : (0 : ℝ) ≤ enN bins i.val := Nat.cast_nonneg _
    rw [abs_le] at r2 ⊢
    norm_num at a2 a3 c2 c3 r2 ⊢
    constructor <;> linarith [r2.1, r2.2]
  · rename_i hge
    have hge' : i.val = «to».val := by scalar_tac
    simp only [WP.spec_ok]
    unfold gainR
    rw [Finset.Ico_eq_empty (by omega), ← hge']
    exact ⟨hg, by simp⟩
termination_by «to».val - i.val
decreasing_by omega

theorem sum_land_le {bins : Slice pile.Bin} {a b : ℕ} (h : Run bins a b) {s : ℤ} (hs : |s| ≤ 700) (T : ℕ → ℕ) :
    ∑ i ∈ Finset.Ico a b, T (land bins s i) ≤ ∑ j ∈ Finset.range 12800, T j := by
  rw [← Finset.sum_image (h.inj hs)]
  apply Finset.sum_le_sum_of_subset
  intro j hj
  rw [Finset.mem_image] at hj
  obtain ⟨i, hi, rfl⟩ := hj
  rw [Finset.mem_Ico] at hi
  exact Finset.mem_range.mpr (h.land hs hi.1 hi.2).2

/-- All rounding in one `gain`, in the units of the score. -/
def slack (all : ℕ) : ℝ := all * (8.1 / 2 ^ 32) + 22812

/-- **What `gain` computes is how much tighter the pile gets**, to within `slack`: two billionths of the whole energy, plus 22,812. -/
theorem gain_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) («from» «to» : Usize) (s : I64) (all : ℕ)
    (tab : IsLogs t) (ht : «to».val ≤ bins.val.length) (hi : «from».val ≤ «to».val) (hr : Run bins «from».val «to».val) (hs : |s.val| ≤ 700)
    (hall : all ≤ 2 ^ 47) (hsum : ∑ j ∈ Finset.range 12800, valN P j + ∑ i ∈ Finset.Ico «from».val «to».val, enN bins i ≤ all) :
    pile.gain t P bins «from» «to» s ⦃ (r : I128) => |r.val| ≤ 2 ^ 119 ∧
      |(r.val : ℝ) - (tightR (fun j => valN P j + part bins «from».val «to».val s.val j) - tightR (valN P))| ≤ slack all ⦄ := by
  have hto := usize_lt «to»
  have hE : ∀ k, «from».val ≤ k → k < «to».val → valN P (land bins s.val k) + enN bins k < 2 ^ 48 := by
    intro k h1 h2
    have a1 : valN P (land bins s.val k) ≤ ∑ j ∈ Finset.range 12800, valN P j :=
      Finset.single_le_sum (f := valN P) (fun _ _ => Nat.zero_le _) (Finset.mem_range.mpr (hr.land hs h1 h2).2)
    have a2 : enN bins k ≤ ∑ i ∈ Finset.Ico «from».val «to».val, enN bins i :=
      Finset.single_le_sum (f := enN bins) (fun _ _ => Nat.zero_le _) (Finset.mem_Ico.mpr ⟨h1, h2⟩)
    omega
  unfold pile.gain
  apply WP.spec_mono (gain_loop_spec t P bins «to» s 0#i128 «from» tab ht hi hr hs hE (by simp))
  rintro r ⟨r1, r2⟩
  constructor
  · refine r1.trans ?_
    calc («to».val : ℤ) * 2 ^ 55 ≤ 2 ^ 64 * 2 ^ 55 := by
          have : («to».val : ℤ) ≤ 2 ^ 64 := by omega
          gcongr
      _ = 2 ^ 119 := by norm_num
  · rw [tight_add hr hs]
    have e0 : ((0#i128 : I128).val : ℝ) = 0 := by simp
    rw [e0] at r2
    rw [show (r.val : ℝ) - (tightR (valN P) + gainR bins «from».val «to».val s.val (valN P) - tightR (valN P)) =
      r.val - 0 - gainR bins «from».val «to».val s.val (valN P) by ring]
    refine r2.trans ?_
    rw [Finset.sum_add_distrib, ← Finset.sum_mul, Finset.sum_add_distrib, ← Finset.mul_sum, Finset.sum_const, nsmul_eq_mul]
    have b1 : ((∑ i ∈ Finset.Ico «from».val «to».val, valN P (land bins s.val i) : ℕ) : ℝ) ≤ (∑ j ∈ Finset.range 12800, valN P j : ℕ) := by
      exact_mod_cast sum_land_le hr hs (valN P)
    have b2 : ((∑ j ∈ Finset.range 12800, valN P j : ℕ) : ℝ) + (∑ i ∈ Finset.Ico «from».val «to».val, enN bins i : ℕ) ≤ all := by exact_mod_cast hsum
    have b3 : ((Finset.Ico «from».val «to».val).card : ℝ) ≤ 11400 := by exact_mod_cast hr.count
    have b4 : (0 : ℝ) ≤ (∑ i ∈ Finset.Ico «from».val «to».val, enN bins i : ℕ) := Nat.cast_nonneg _
    rw [Nat.cast_sum, Nat.cast_sum] at b1
    rw [Nat.cast_sum (Finset.Ico _ _)] at b2 b4
    unfold slack
    rw [Nat.cast_sum] at b2
    set A := ∑ i ∈ Finset.Ico «from».val «to».val, (valN P (land bins s.val i) : ℝ)
    set B := ∑ i ∈ Finset.Ico «from».val «to».val, (enN bins i : ℝ)
    set C := ∑ j ∈ Finset.range 12800, (valN P j : ℝ)
    have b5 : (2 * A + B) * (4.05 / 2 ^ 32) ≤ (2 * (all : ℝ)) * (4.05 / 2 ^ 32) := by gcongr; linarith
    linarith

/-! ## The leash, and the best place for one key -/

/-- How far key n may go from its start, in 24ths of a cent: 30 cents at both ends, 5 at A4. -/
def leashN (n : ℕ) : ℤ :=
  if n ≤ 24 then 720 - 15 * n else if n ≤ 48 then 360 - 10 * (n - 24) else if n ≤ 72 then 120 + 10 * (n - 48)
  else if n ≤ 84 then 360 + 30 * (n - 72) else 720

theorem leashN_range {n : ℕ} (h : n < 88) : 120 ≤ leashN n ∧ leashN n ≤ 720 := by unfold leashN; split_ifs <;> omega

/-- Key n standing at q whole cents is on its leash: within `leashN n` / 24 cents of its start (which has 32 binary places). -/
def OnLeash (start : ℤ) (n : ℕ) (q : ℤ) : Prop := 24 * |q * 2 ^ 32 - start| ≤ leashN n * 2 ^ 32

theorem OnLeash.near {start : ℤ} {n : ℕ} {q : ℤ} (h : OnLeash start n q) (hn : n < 88) (hs : |start| ≤ 600 * 2 ^ 32) : |q| ≤ 630 := by
  have := (leashN_range hn).2
  unfold OnLeash at h
  have h1 : |q * 2 ^ 32 - start| ≤ 30 * 2 ^ 32 := by linarith
  rw [abs_le] at h1 hs ⊢
  omega

@[step]
theorem leash_spec (n : Usize) (h : n.val < 88) : pile.leash n ⦃ (r : I64) => r.val = leashN n.val ⦄ := by
  unfold pile.leash leashN
  step as ⟨n1, h1⟩
  split
  · rename_i c
    have c' : n1.val ≤ 24 := by scalar_tac
    step as ⟨i, hi⟩; step as ⟨r, hr⟩
    split_ifs <;> omega
  split
  · rename_i c0 c
    have c' : n1.val ≤ 48 := by scalar_tac
    have c0' : ¬ n1.val ≤ 24 := by scalar_tac
    step as ⟨i, hi⟩; step as ⟨i1, hi1⟩; step as ⟨r, hr⟩
    split_ifs <;> omega
  split
  · rename_i c0 c1 c
    have c' : n1.val ≤ 72 := by scalar_tac
    have c0' : ¬ n1.val ≤ 48 := by scalar_tac
    step as ⟨i, hi⟩; step as ⟨i1, hi1⟩; step as ⟨r, hr⟩
    split_ifs <;> omega
  split
  · rename_i c0 c1 c2 c
    have c' : n1.val ≤ 84 := by scalar_tac
    have c0' : ¬ n1.val ≤ 72 := by scalar_tac
    step as ⟨i, hi⟩; step as ⟨i1, hi1⟩; step as ⟨r, hr⟩
    split_ifs <;> omega
  · rename_i c0 c1 c2 c
    have c0' : ¬ n1.val ≤ 84 := by scalar_tac
    simp only [WP.spec_ok]
    split_ifs <;> first | omega | rfl

@[step]
theorem allowed_spec (start : I64) (n : Usize) (q : I64) (h : n.val < 88) (hs : |start.val| ≤ 600 * 2 ^ 32) (hq : |q.val| ≤ 1000) :
    pile.allowed start n q ⦃ (r : Bool) => r = true ↔ OnLeash start.val n.val q.val ⦄ := by
  have hC := CENT_val
  have hl := leashN_range h
  rw [abs_le] at hs hq
  unfold pile.allowed
  have e1 : q.val * CENT.val = q.val * 2 ^ 32 := by rw [hC]
  step as ⟨i, hi⟩
  rw [e1] at hi
  step as ⟨d, hd⟩
  apply WP.spec_bind (Pₘ := fun (d1 : I64) => d1.val = |q.val * 2 ^ 32 - start.val|)
  · split
    · rename_i c
      have c' : d.val < 0 := by scalar_tac
      step as ⟨d1, hd1⟩
      rw [abs_of_neg (by omega)]; omega
    · rename_i c
      have c' : 0 ≤ d.val := by scalar_tac
      simp only [WP.spec_ok]
      rw [abs_of_nonneg (by omega)]; omega
  intro d1 hd1
  have hd2 : d1.val ≤ 1600 * 2 ^ 32 ∧ 0 ≤ d1.val := by
    rw [hd1]; exact ⟨by rw [abs_le]; omega, abs_nonneg _⟩
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  have e2 : i2.val * CENT.val = leashN n.val * 2 ^ 32 := by rw [hC, hi2]
  step as ⟨i3, hi3⟩
  rw [e2] at hi3
  unfold OnLeash
  rw [← hd1]
  constructor
  · intro hc
    have hc' : i1 ≤ i3 := by simpa using hc
    have : i1.val ≤ i3.val := by scalar_tac
    omega
  · intro hc
    have : i1 ≤ i3 := by scalar_tac
    simpa using this

/-- What a move must gain to be made: more than all rounding of two scores. -/
def marginN (all : ℕ) : ℕ := all / 2 ^ 28 + 65536

/-- How much tighter another place may still be, unnoticed: seven billionths of the energy, plus 131,072. -/
def tiny (all : ℕ) : ℝ := all / 2 ^ 27 + 2 ^ 17

theorem slack_margin {all : ℕ} (h : all ≤ 2 ^ 47) : 2 * slack all < marginN all ∧ marginN all + 2 * slack all ≤ tiny all := by
  obtain ⟨a, b⟩ := nat_div_real all (b := 2 ^ 28) (by norm_num)
  have h' : (all : ℝ) ≤ 2 ^ 47 := by exact_mod_cast h
  unfold slack marginN tiny
  push_cast at a b ⊢
  norm_num at a b ⊢
  constructor <;> linarith

/-- How tight the pile P gets with a key's bins added at q cents. -/
def withKey (P : Array U64 12800#usize) (bins : Slice pile.Bin) (a b : ℕ) (q : ℤ) : ℝ :=
  tightR (fun j => valN P j + part bins a b q j)

theorem withKey_eq (P : Array U64 12800#usize) (bins : Slice pile.Bin) (a b : ℕ) (q : ℤ) :
    withKey P bins a b q = tightR (fun j => valN P j + part bins a b q j) := rfl

attribute [irreducible] withKey

theorem move_up {m w0 wb wq g σ k : ℝ} (h1 : |m - (wb - w0)| ≤ σ) (h2 : |g - (wq - w0)| ≤ σ) (h : m + k < g) (hk : 2 * σ < k) : wb < wq := by
  rw [abs_le] at h1 h2; linarith [h1.1, h1.2, h2.1, h2.2]

theorem le_more {a b δ : ℝ} (h : a ≤ b) (h0 : 0 ≤ δ) : a ≤ b + δ := by linarith

theorem move_no {m w0 wb wq g σ k δ : ℝ} (h1 : |m - (wb - w0)| ≤ σ) (h2 : |g - (wq - w0)| ≤ σ) (h : g ≤ m + k) (hk : k + 2 * σ ≤ δ) :
    wq ≤ wb + δ := by
  rw [abs_le] at h1 h2; linarith [h1.1, h1.2, h2.1, h2.2]

theorem best_place_loop_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) («from» «to» : Usize)
    (start : I64) (n : Usize) (here : I64) (margin : I128) (best : I64) (most : I128) (d : I64) (all : ℕ)
    (tab : IsLogs t) (ht : «to».val ≤ bins.val.length) (hi : «from».val ≤ «to».val) (hr : Run bins «from».val «to».val)
    (hall : all ≤ 2 ^ 47) (hsum : ∑ j ∈ Finset.range 12800, valN P j + ∑ i ∈ Finset.Ico «from».val «to».val, enN bins i ≤ all)
    (hn : n.val < 88) (hst : |start.val| ≤ 600 * 2 ^ 32) (hh : |here.val| ≤ 700) (hmar : margin.val = marginN all)
    (hd : -6 ≤ d.val ∧ d.val ≤ 7) (hmost : |most.val| ≤ 2 ^ 119)
    (h1 : |(most.val : ℝ) - (withKey P bins «from».val «to».val best.val - tightR (valN P))| ≤ slack all)
    (h2 : |best.val - here.val| ≤ 6)
    (h3 : best.val = here.val ∨ (OnLeash start.val n.val best.val ∧
      withKey P bins «from».val «to».val here.val < withKey P bins «from».val «to».val best.val))
    (h4 : ∀ q : ℤ, here.val - 6 ≤ q → q < here.val + d.val → q ≠ here.val → OnLeash start.val n.val q →
      withKey P bins «from».val «to».val q ≤ withKey P bins «from».val «to».val best.val + tiny all) :
    pile.best_place_loop t P bins «from» «to» start n here margin best most d ⦃ (r : I64) =>
      |r.val - here.val| ≤ 6 ∧
      (r.val = here.val ∨ (OnLeash start.val n.val r.val ∧
        withKey P bins «from».val «to».val here.val < withKey P bins «from».val «to».val r.val)) ∧
      ∀ q : ℤ, |q - here.val| ≤ 6 → OnLeash start.val n.val q →
        withKey P bins «from».val «to».val q ≤ withKey P bins «from».val «to».val r.val + tiny all ⦄ := by
  obtain ⟨m1, m2⟩ := slack_margin hall
  have hmN : marginN all ≤ 2 ^ 20 := by unfold marginN; omega
  have hmar2 : margin.val ≤ 2 ^ 20 ∧ 0 ≤ margin.val := by rw [hmar]; omega
  have hh' := abs_le.mp hh
  have hsl : 0 ≤ slack all := by unfold slack; positivity
  have htin : 0 ≤ tiny all := by unfold tiny; positivity
  unfold pile.best_place_loop
  split
  · rename_i hle
    have hle' : d.val ≤ 6 := by scalar_tac
    step as ⟨q, hq⟩
    apply WP.spec_bind (Pₘ := fun (r : I64 × I128) => |r.2.val| ≤ 2 ^ 119 ∧
      |(r.2.val : ℝ) - (withKey P bins «from».val «to».val r.1.val - tightR (valN P))| ≤ slack all ∧
      |r.1.val - here.val| ≤ 6 ∧
      (r.1.val = here.val ∨ (OnLeash start.val n.val r.1.val ∧
        withKey P bins «from».val «to».val here.val < withKey P bins «from».val «to».val r.1.val)) ∧
      withKey P bins «from».val «to».val best.val ≤ withKey P bins «from».val «to».val r.1.val ∧
      (d.val ≠ 0 → OnLeash start.val n.val q.val →
        withKey P bins «from».val «to».val q.val ≤ withKey P bins «from».val «to».val r.1.val + tiny all))
    · split
      · rename_i h0
        have h0' : d.val ≠ 0 := by intro hc; simp [IScalar.eq_equiv, hc] at h0
        step with allowed_spec as ⟨b, hb⟩
        · rw [abs_le]; omega
        split
        · rename_i hbt
          have hon := hb.mp hbt
          have hq7 : |q.val| ≤ 700 := (hon.near hn hst).trans (by norm_num)
          step with (gain_spec t P bins «from» «to» q all tab ht hi hr hq7 hall hsum) as ⟨g, g1, g2⟩
          have hmm := abs_le.mp hmost
          step as ⟨i, hi'⟩
          have iR : (i.val : ℝ) = most.val + marginN all := by
            have : i.val = most.val + (marginN all : ℤ) := by rw [hi', hmar]
            rw [this]; push_cast; ring
          rw [← withKey_eq] at g2
          split
          · rename_i hgt
            have hgt' : i.val < g.val := by scalar_tac
            have hgR : (i.val : ℝ) < g.val := by exact_mod_cast hgt'
            rw [iR] at hgR
            have up : withKey P bins «from».val «to».val best.val < withKey P bins «from».val «to».val q.val := move_up h1 g2 hgR m1
            simp only [WP.spec_ok]
            refine ⟨g1, g2, by rw [hq, abs_le]; omega, Or.inr ⟨hon, ?_⟩, up.le, fun _ _ => le_more (le_refl _) htin⟩
            rcases h3 with h3 | h3
            · rw [← h3]; exact up
            · exact h3.2.trans up
          · rename_i hgt
            have hgt' : g.val ≤ i.val := by scalar_tac
            have hgR : (g.val : ℝ) ≤ i.val := by exact_mod_cast hgt'
            rw [iR] at hgR
            simp only [WP.spec_ok]
            exact ⟨hmost, h1, h2, h3, le_refl _, fun _ _ => move_no h1 g2 hgR m2⟩
        · rename_i hbt
          simp only [WP.spec_ok]
          exact ⟨hmost, h1, h2, h3, le_refl _, fun _ hc => absurd (hb.mpr hc) hbt⟩
      · rename_i h0
        have h0' : d.val = 0 := by simpa [IScalar.eq_equiv] using h0
        simp only [WP.spec_ok]
        exact ⟨hmost, h1, h2, h3, le_refl _, fun hc => absurd h0' hc⟩
    rintro ⟨best1, most1⟩ ⟨a1, a2, a3, a4, a5, a6⟩
    simp only at a1 a2 a3 a4 a5 a6 ⊢
    step as ⟨d1, hd1⟩
    have hd1' : d1.val = d.val + 1 := hd1
    apply best_place_loop_spec t P bins «from» «to» start n here margin best1 most1 d1 all tab ht hi hr hall hsum hn hst hh hmar
      (by omega) a1 a2 a3 a4
    intro x x1 x2 x3 x4
    by_cases hx : x = q.val
    · rw [hx] at x3 x4 ⊢; exact a6 (by omega) x4
    · exact (h4 x x1 (by omega) x3 x4).trans (add_le_add_left a5 _)
  · rename_i hgt
    have hgt' : d.val = 7 := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨h2, h3, ?_⟩
    intro q hq hon
    rw [abs_le] at hq
    by_cases hc : q = here.val
    · rw [hc]
      rcases h3 with h3 | h3
      · rw [h3]; exact le_more (le_refl _) htin
      · exact le_more h3.2.le htin
    · exact h4 q (by omega) (by omega) hc hon
termination_by (7 - d.val).toNat
decreasing_by omega

/-- **The place found for one key.** It is within 6 cents of where the key is. If it is another place, it is on the key's leash and
the pile is really tighter with the key there. And no place on the leash within 6 cents is tighter by more than `tiny`. -/
theorem best_place_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) («from» «to» : Usize)
    (start : I64) (n : Usize) (here : I64) (margin : I128) (all : ℕ)
    (tab : IsLogs t) (ht : «to».val ≤ bins.val.length) (hi : «from».val ≤ «to».val) (hr : Run bins «from».val «to».val)
    (hall : all ≤ 2 ^ 47) (hsum : ∑ j ∈ Finset.range 12800, valN P j + ∑ i ∈ Finset.Ico «from».val «to».val, enN bins i ≤ all)
    (hn : n.val < 88) (hst : |start.val| ≤ 600 * 2 ^ 32) (hh : |here.val| ≤ 700) (hmar : margin.val = marginN all) :
    pile.best_place t P bins «from» «to» start n here margin ⦃ (r : I64) =>
      |r.val - here.val| ≤ 6 ∧
      (r.val = here.val ∨ (OnLeash start.val n.val r.val ∧
        withKey P bins «from».val «to».val here.val < withKey P bins «from».val «to».val r.val)) ∧
      ∀ q : ℤ, |q - here.val| ≤ 6 → OnLeash start.val n.val q →
        withKey P bins «from».val «to».val q ≤ withKey P bins «from».val «to».val r.val + tiny all ⦄ := by
  unfold pile.best_place
  step with (gain_spec t P bins «from» «to» here all tab ht hi hr hh hall hsum) as ⟨g, g1, g2⟩
  rw [← withKey_eq] at g2
  apply best_place_loop_spec t P bins «from» «to» start n here margin here g (-6)#i64 all tab ht hi hr hall hsum hn hst hh hmar (by simp) g1 g2
    (by simp) (Or.inl rfl)
  intro q q1 q2
  have : ((-6)#i64 : I64).val = -6 := by simp
  omega

/-! ## The order of the visits -/

/-- The key a round visits at step i. -/
def visitN (order i : ℕ) : ℕ :=
  if order = 0 then (if i < 78 then (if i % 2 = 0 then 49 + i / 2 else 47 - i / 2) else 86 - i)
  else if order = 1 then (if i < 48 then i else i + 1) else if i < 39 then 87 - i else 86 - i

@[step]
theorem visits_spec (order i : Usize) (hi : i.val < 87) : pile.visits order i ⦃ (r : Usize) => r.val = visitN order.val i.val ⦄ := by
  have key : ∀ r : ℕ, (order.val = 0 → i.val < 78 → i.val % 2 = 0 → r = 49 + i.val / 2) → (order.val = 0 → i.val < 78 → i.val % 2 ≠ 0 → r = 47 - i.val / 2) →
      (order.val = 0 → ¬ i.val < 78 → r = 86 - i.val) → (order.val = 1 → i.val < 48 → r = i.val) → (order.val = 1 → ¬ i.val < 48 → r = i.val + 1) →
      (order.val ≠ 0 → order.val ≠ 1 → i.val < 39 → r = 87 - i.val) → (order.val ≠ 0 → order.val ≠ 1 → ¬ i.val < 39 → r = 86 - i.val) →
      r = visitN order.val i.val := by
    intro r a b c d e f g
    unfold visitN; split_ifs <;> simp_all
  have z : ∀ x : Usize, ∀ y : Usize, x = y ↔ x.val = y.val := fun x y => by constructor <;> intro h <;> scalar_tac
  unfold pile.visits
  split
  · rename_i c
    have c' : order.val = 0 := by rw [z] at c; simpa using c
    split
    · rename_i c1
      have c1' : i.val < 78 := by scalar_tac
      step as ⟨i1, h1⟩
      split
      · rename_i c2
        have c2' : i1.val = 0 := by rw [z] at c2; simpa using c2
        step as ⟨i2, h2⟩; step as ⟨r, hr⟩; (apply key <;> omega)
      · rename_i c2
        have c2' : i1.val ≠ 0 := by rw [z] at c2; simpa using c2
        step as ⟨i2, h2⟩; step as ⟨r, hr⟩; (apply key <;> omega)
    · rename_i c1
      have c1' : ¬ i.val < 78 := by scalar_tac
      step as ⟨r, hr⟩; (apply key <;> omega)
  · rename_i c
    have c' : order.val ≠ 0 := by rw [z] at c; simpa using c
    split
    · rename_i c1
      have c1' : order.val = 1 := by rw [z] at c1; simpa using c1
      split
      · rename_i c2
        have c2' : i.val < 48 := by scalar_tac
        simp only [WP.spec_ok]; (apply key <;> omega)
      · rename_i c2
        have c2' : ¬ i.val < 48 := by scalar_tac
        step as ⟨r, hr⟩; (apply key <;> omega)
    · rename_i c1
      have c1' : order.val ≠ 1 := by rw [z] at c1; simpa using c1
      split
      · rename_i c2
        have c2' : i.val < 39 := by scalar_tac
        step as ⟨r, hr⟩; (apply key <;> omega)
      · rename_i c2
        have c2' : ¬ i.val < 39 := by scalar_tac
        step as ⟨r, hr⟩; (apply key <;> omega)

theorem visitN_ok (order : ℕ) {i : ℕ} (hi : i < 87) : visitN order i < 88 ∧ visitN order i ≠ 48 := by
  unfold visitN; split_ifs <;> omega

/-- **Every order visits every key but A4 exactly once.** -/
theorem visits_perm (order : ℕ) {n : ℕ} (hn : n < 88) (h : n ≠ 48) : ∃! i, i < 87 ∧ visitN order i = n := by
  have inj : ∀ i j, i < 87 → j < 87 → visitN order i = visitN order j → i = j := by
    intro i j hi hj; unfold visitN; split_ifs <;> omega
  have ex : ∃ i, i < 87 ∧ visitN order i = n := by
    by_cases o0 : order = 0
    · by_cases c1 : n < 9
      · exact ⟨86 - n, by omega, by unfold visitN; split_ifs <;> omega⟩
      · by_cases c2 : n < 48
        · exact ⟨2 * (47 - n) + 1, by omega, by unfold visitN; split_ifs <;> omega⟩
        · exact ⟨2 * (n - 49), by omega, by unfold visitN; split_ifs <;> omega⟩
    · by_cases o1 : order = 1
      · by_cases c1 : n < 48
        · exact ⟨n, by omega, by unfold visitN; split_ifs; omega⟩
        · exact ⟨n - 1, by omega, by unfold visitN; split_ifs <;> omega⟩
      · by_cases c1 : n < 48
        · exact ⟨86 - n, by omega, by unfold visitN; split_ifs <;> omega⟩
        · exact ⟨87 - n, by omega, by unfold visitN; split_ifs <;> omega⟩
  obtain ⟨i, h1, h2⟩ := ex
  exact ⟨i, ⟨h1, h2⟩, fun j hj => inj j i hj.1 h1 (hj.2.trans h2.symm)⟩

/-! ## A round, and the search -/

/-- How tight the pile of the whole piano is, with key n moved p n cents. -/
def tightP (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) : ℝ := tightR (pileAt bins ends p)

theorem tightR_congr {S T : ℕ → ℕ} (h : ∀ j < 12800, S j = T j) : tightR S = tightR T := by
  unfold tightR
  exact Finset.sum_congr rfl (fun j hj => by rw [h j (Finset.mem_range.mp hj)])

theorem pileAt_congr {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {p q : ℕ → ℤ} (h : ∀ n < 88, p n = q n) :
    pileAt bins ends p = pileAt bins ends q := by
  funext j
  unfold pileAt
  exact Finset.sum_congr rfl (fun n hn => by rw [h n (Finset.mem_range.mp hn)])

theorem tightP_congr {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {p q : ℕ → ℤ} (h : ∀ n < 88, p n = q n) :
    tightP bins ends p = tightP bins ends q := by unfold tightP; rw [pileAt_congr h]

theorem tightP_eq (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) : tightP bins ends p = tightR (pileAt bins ends p) := rfl

attribute [irreducible] tightP

/-- Moving one key takes its bins off where they were and puts them where they go. -/
theorem pileAt_update (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) {n : ℕ} (hn : n < 88) (q : ℤ) (j : ℕ) :
    pileAt bins ends (Function.update p n q) j + part bins (eN ends n) (eN ends (n + 1)) (p n) j =
      pileAt bins ends p j + part bins (eN ends n) (eN ends (n + 1)) q j := by
  have hm : n ∈ Finset.range 88 := Finset.mem_range.mpr hn
  unfold pileAt
  rw [← Finset.add_sum_erase _ _ hm, ← Finset.add_sum_erase _ (fun m => part bins (eN ends m) (eN ends (m + 1)) (p m) j) hm]
  have : ∑ m ∈ (Finset.range 88).erase n, part bins (eN ends m) (eN ends (m + 1)) (Function.update p n q m) j =
      ∑ m ∈ (Finset.range 88).erase n, part bins (eN ends m) (eN ends (m + 1)) (p m) j := by
    apply Finset.sum_congr rfl
    intro m hm'
    rw [Function.update_of_ne (Finset.ne_of_mem_erase hm')]
  rw [this, Function.update_self]
  ring

/-- Every key on its leash, and the pile is that of the keys where they stand. -/
structure Held (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (start : ℕ → ℤ) (p : ℕ → ℤ) (P : Array U64 12800#usize) : Prop where
  leash : ∀ n < 88, OnLeash (start n) n (p n)
  pile : ∀ j < 12800, valN P j = pileAt bins ends p j

/-- No place on its leash within 6 cents would make the pile tighter by more than `tiny` if key n alone moved there. -/
def AtRest (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (all : ℕ) (start p : ℕ → ℤ) (n : ℕ) : Prop :=
  ∀ q : ℤ, |q - p n| ≤ 6 → OnLeash (start n) n q → tightP bins ends (Function.update p n q) ≤ tightP bins ends p + tiny all

theorem AtRest.congr {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} {start p p' : ℕ → ℤ} {n : ℕ} (hn : n < 88)
    (h : AtRest bins ends all start p n) (e : ∀ m < 88, p' m = p m) : AtRest bins ends all start p' n := by
  intro q h1 h2
  rw [e n hn] at h1
  rw [tightP_congr e, tightP_congr (q := Function.update p n q)]
  · exact h q h1 h2
  · intro m hm
    by_cases hmn : m = n
    · rw [hmn, Function.update_self, Function.update_self]
    · rw [Function.update_of_ne hmn, Function.update_of_ne hmn, e m hm]

@[step]
theorem ent_spec (x : Array I64 88#usize) (n : Usize) (h : n.val < 88) : Array.index_usize x n ⦃ (r : I64) => r.val = ent x n.val ⦄ := by
  have hl : x.val.length = 88 := by simp
  step as ⟨r, hr⟩
  rw [hr, ent_get]

@[step]
theorem ent_set_spec (x : Array I64 88#usize) (n : Usize) (v : I64) (h : n.val < 88) :
    Array.update x n v ⦃ (r : Array I64 88#usize) => ent r = Function.update (ent x) n.val v.val ⦄ := by
  have hl : x.val.length = 88 := by simp
  step as ⟨r, hr⟩
  funext m
  rw [set_ent' hr h m, Function.update_apply]

theorem round_loop_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize)
    (start x : Array I64 88#usize) (order : Usize) (margin : I128) (moved : Bool) (i : Usize) (all : ℕ)
    (tab : IsLogs t) (hg : Good bins ends all) (hst : ∀ n < 88, |ent start n| ≤ 600 * 2 ^ 32) (hmar : margin.val = marginN all)
    (hi : i.val ≤ 87) (hh : Held bins ends (ent start) (ent x) P) :
    pile.round_loop t P bins ends start x order margin moved i ⦃ (r : Bool × (Array U64 12800#usize) × (Array I64 88#usize)) =>
      Held bins ends (ent start) (ent r.2.2) r.2.1 ∧ ent r.2.2 48 = ent x 48 ∧
      tightP bins ends (ent x) ≤ tightP bins ends (ent r.2.2) ∧
      (r.1 = false → moved = false ∧ (∀ n < 88, ent r.2.2 n = ent x n) ∧
        ∀ k, i.val ≤ k → k < 87 → AtRest bins ends all (ent start) (ent r.2.2) (visitN order.val k)) ∧
      (r.1 = true → moved = true ∨ tightP bins ends (ent x) < tightP bins ends (ent r.2.2)) ⦄ := by
  unfold pile.round_loop
  split
  · rename_i hlt
    have hlt' : i.val < 87 := by scalar_tac
    obtain ⟨v1, v2⟩ := visitN_ok order.val hlt'
    step as ⟨n, hn⟩
    rw [← hn] at v1 v2
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    step as ⟨b, hb⟩
    rw [hn1'] at hb
    step as ⟨q0, hq0⟩
    have hrun : Run bins a.val b.val := by rw [ha, hb]; exact hg.run v1
    have hab : a.val ≤ b.val := by rw [ha, hb]; exact hg.mono n.val v1
    have hbl : b.val ≤ bins.val.length := by rw [hb]; exact (mono_le hg.mono (by omega) (le_refl _)).trans hg.len
    have hst' := hst n.val v1
    have hx700 : ∀ m < 88, |ent x m| ≤ 700 := fun m hm => ((hh.leash m hm).near hm (hst m hm)).trans (by norm_num)
    have hq7 : |q0.val| ≤ 700 := by rw [hq0]; exact hx700 n.val v1
    have hup := pileAt_update bins ends (ent x) v1
    rw [← ha, ← hb, ← hq0] at hup
    have hle : ∀ j < 12800, part bins a.val b.val q0.val j ≤ valN P j := by
      intro j hj
      rw [hh.pile j hj]
      unfold pileAt
      rw [ha, hb, hq0]
      exact Finset.single_le_sum (f := fun m => part bins (eN ends m) (eN ends (m + 1)) (ent x m) j) (fun _ _ => Nat.zero_le _) (Finset.mem_range.mpr v1)
    apply WP.spec_bind (take_loop_spec P bins b q0 a hbl hrun hq7 hle)
    intro P1 hP1
    -- the pile without the key, plus the key at q, is the pile with the key moved to q
    have hP1q : ∀ q : ℤ, ∀ j < 12800, valN P1 j + part bins a.val b.val q j = pileAt bins ends (Function.update (ent x) n.val q) j := by
      intro q j hj
      have a1 := hP1 j hj; have a2 := hup q j; rw [hh.pile j hj] at a1; omega
    have hwk : ∀ q : ℤ, withKey P1 bins a.val b.val q = tightP bins ends (Function.update (ent x) n.val q) := by
      intro q; rw [withKey_eq, tightP_eq]; exact tightR_congr (hP1q q)
    have hself : Function.update (ent x) n.val q0.val = ent x := by rw [hq0]; exact Function.update_eq_self _ _
    have hsum : ∑ j ∈ Finset.range 12800, valN P1 j + ∑ k ∈ Finset.Ico a.val b.val, enN bins k ≤ all := by
      rw [← hrun.sum_part hq7, ← Finset.sum_add_distrib, ← pileAt_sum hg hx700]
      apply le_of_eq
      apply Finset.sum_congr rfl
      intro j hj
      rw [hP1q _ j (Finset.mem_range.mp hj), hself]
    step as ⟨s0, hs0⟩
    apply WP.spec_bind (best_place_spec t P1 bins a b s0 n q0 margin all tab hbl hab hrun hg.most hsum v1 (by rw [hs0]; exact hst') hq7 hmar)
    rintro best ⟨c1, c2, c3⟩
    rw [hs0] at c2 c3
    simp only [hwk] at c2 c3
    rw [hself] at c2
    clear hsum
    have hbon : OnLeash (ent start n.val) n.val best.val := by
      rcases c2 with c2 | c2
      · rw [c2, hq0]; exact hh.leash n.val v1
      · exact c2.1
    have hleash : ∀ m < 88, OnLeash (ent start m) m (Function.update (ent x) n.val best.val m) := by
      intro m hm
      by_cases hmn : m = n.val
      · rw [hmn, Function.update_self]; exact hbon
      · rw [Function.update_of_ne hmn]; exact hh.leash m hm
    have hb7 : |best.val| ≤ 700 := (hbon.near v1 hst').trans (by norm_num)
    have hfit : ∀ j < 12800, valN P1 j + part bins a.val b.val best.val j < 2 ^ 64 := by
      intro j hj
      rw [hP1q _ j hj]
      have := pileAt_le hg (fun m hm => ((hleash m hm).near hm (hst m hm)).trans (by norm_num)) hj
      have := hg.most
      omega
    apply WP.spec_bind (put_loop_spec P1 bins b best a hbl hrun hb7 hfit)
    intro P2 hP2
    apply WP.spec_bind (Pₘ := fun (m1 : Bool) => (m1 = false → moved = false ∧ best.val = q0.val) ∧ (m1 = true → moved = true ∨ best.val ≠ q0.val))
    · split
      · rename_i hc
        simp only [WP.spec_ok]
        refine ⟨by simp, fun _ => Or.inr ?_⟩
        intro he
        have : best = q0 := by scalar_tac
        simp [this] at hc
      · rename_i hc
        have hc' : best.val = q0.val := by simpa using hc
        simp only [WP.spec_ok]
        exact ⟨fun h => ⟨h, hc'⟩, fun h => Or.inl h⟩
    rintro m1 ⟨d1, d2⟩
    step as ⟨y, hy⟩
    step as ⟨i1, hi1⟩
    have hi1' : i1.val = i.val + 1 := hi1
    have hheld : Held bins ends (ent start) (ent y) P2 := by
      rw [hy]; exact ⟨hleash, fun j hj => by rw [hP2 j hj, hP1q _ j hj]⟩
    have hxy : tightP bins ends (ent x) ≤ tightP bins ends (ent y) := by
      rw [hy]
      rcases c2 with c2 | c2
      · rw [c2, hself]
      · exact c2.2.le
    apply WP.spec_mono (round_loop_spec t P2 bins ends start y order margin m1 i1 all tab hg hst hmar (by omega) hheld)
    rintro ⟨rm, rP, rx⟩ ⟨e1, e2, e3, e4, e5⟩
    simp only at e1 e2 e3 e4 e5 ⊢
    refine ⟨e1, ?_, hxy.trans e3, ?_, ?_⟩
    · rw [e2, hy, Function.update_of_ne (Ne.symm v2)]
    · intro hrm
      obtain ⟨f1, f2, f3⟩ := e4 hrm
      obtain ⟨g1, g2⟩ := d1 f1
      have hyx : ent y = ent x := by rw [hy, g2, hself]
      refine ⟨g1, fun m hm => by rw [f2 m hm, hyx], ?_⟩
      intro k k1 k2
      by_cases hk : k = i.val
      · rw [hk, ← hn]
        have hr0 : AtRest bins ends all (ent start) (ent x) n.val := by
          intro q q1 q2
          rw [← hq0] at q1
          have := c3 q q1 q2
          rw [g2, hself] at this
          exact this
        exact hr0.congr v1 (fun m hm => by rw [f2 m hm, hyx])
      · exact f3 k (by omega) k2
    · intro hrm
      rcases e5 hrm with f | f
      · rcases d2 f with g | g
        · exact Or.inl g
        · right
          rcases c2 with c2 | c2
          · exact absurd c2 g
          · refine lt_of_lt_of_le ?_ e3
            rw [hy]; exact c2.2
      · exact Or.inr (lt_of_le_of_lt hxy f)
  · rename_i hge
    have hge' : i.val = 87 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨hh, trivial, le_refl _, fun h => ⟨h, fun _ _ => trivial, fun k k1 k2 => by omega⟩, fun h => Or.inl h⟩
termination_by 87 - i.val
decreasing_by omega

/-- **One round.** Every key stays on its leash, A4 stays put, and the pile never gets looser. If the round says no key moved, none did,
and every key but A4 is where no other place near it is tighter by more than `tiny`. If it says one moved, the pile is really tighter. -/
theorem round_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize)
    (start x : Array I64 88#usize) (order : Usize) (margin : I128) (all : ℕ)
    (tab : IsLogs t) (hg : Good bins ends all) (hst : ∀ n < 88, |ent start n| ≤ 600 * 2 ^ 32) (hmar : margin.val = marginN all)
    (hh : Held bins ends (ent start) (ent x) P) :
    pile.round t P bins ends start x order margin ⦃ (r : Bool × (Array U64 12800#usize) × (Array I64 88#usize)) =>
      Held bins ends (ent start) (ent r.2.2) r.2.1 ∧ ent r.2.2 48 = ent x 48 ∧
      tightP bins ends (ent x) ≤ tightP bins ends (ent r.2.2) ∧
      (r.1 = false → (∀ n < 88, ent r.2.2 n = ent x n) ∧ ∀ n < 88, n ≠ 48 → AtRest bins ends all (ent start) (ent r.2.2) n) ∧
      (r.1 = true → tightP bins ends (ent x) < tightP bins ends (ent r.2.2)) ⦄ := by
  unfold pile.round
  apply WP.spec_mono (round_loop_spec t P bins ends start x order margin false 0#usize all tab hg hst hmar (by simp) hh)
  rintro ⟨rm, rP, rx⟩ ⟨e1, e2, e3, e4, e5⟩
  simp only at e1 e2 e3 e4 e5 ⊢
  refine ⟨e1, e2, e3, ?_, ?_⟩
  · intro h
    obtain ⟨_, f2, f3⟩ := e4 h
    refine ⟨f2, fun n hn h48 => ?_⟩
    obtain ⟨i, ⟨i1, i2⟩, _⟩ := visits_perm order.val hn h48
    rw [← i2]; exact f3 i (by simp) i1
  · intro h
    rcases e5 h with f | f
    · cases f
    · exact f

theorem ROUNDS_val : pile.ROUNDS.val = 25 := by simp [global_simps]

theorem search_loop_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize)
    (start x : Array I64 88#usize) (order : Usize) (margin : I128) (i : Usize) (all : ℕ)
    (tab : IsLogs t) (hg : Good bins ends all) (hst : ∀ n < 88, |ent start n| ≤ 600 * 2 ^ 32) (hmar : margin.val = marginN all)
    (hh : Held bins ends (ent start) (ent x) P) :
    pile.search_loop t P bins ends start x order margin i ⦃ (r : Bool × (Array U64 12800#usize) × (Array I64 88#usize)) =>
      Held bins ends (ent start) (ent r.2.2) r.2.1 ∧ ent r.2.2 48 = ent x 48 ∧
      ((∀ n < 88, ent r.2.2 n = ent x n) ∨ tightP bins ends (ent x) < tightP bins ends (ent r.2.2)) ∧
      (r.1 = true → ∀ n < 88, n ≠ 48 → AtRest bins ends all (ent start) (ent r.2.2) n) ⦄ := by
  have hR := ROUNDS_val
  unfold pile.search_loop
  split
  · rename_i hlt
    have hlt' : i.val < 25 := by scalar_tac
    apply WP.spec_bind (round_spec t P bins ends start x order margin all tab hg hst hmar hh)
    rintro ⟨rm, rP, rx⟩ ⟨e1, e2, e3, e4, e5⟩
    simp only at e1 e2 e3 e4 e5
    cases hb : rm
    swap
    · show (do
        let i1 ← i + 1#usize
        pile.search_loop t rP bins ends start rx order margin i1) ⦃ _ ⦄
      step as ⟨i1, hi1⟩
      have hi1' : i1.val = i.val + 1 := hi1
      apply WP.spec_mono (search_loop_spec t rP bins ends start rx order margin i1 all tab hg hst hmar e1)
      rintro ⟨sm, sP, sx⟩ ⟨f1, f2, f3, f4⟩
      simp only at f1 f2 f3 f4 ⊢
      refine ⟨f1, f2.trans e2, Or.inr ?_, f4⟩
      rcases f3 with f3 | f3
      · rw [tightP_congr f3]; exact e5 hb
      · exact (e5 hb).trans f3
    · show (ok (true, rP, rx) : Result _) ⦃ _ ⦄
      simp only [WP.spec_ok]
      exact ⟨e1, e2, Or.inl (e4 hb).1, fun _ => (e4 hb).2⟩
  · simp only [WP.spec_ok]
    exact ⟨hh, trivial, Or.inl (fun _ _ => trivial), by simp⟩
termination_by 25 - i.val
decreasing_by omega

/-- **The search always ends**, after at most 25 rounds, with every key on its leash and A4 where it was. If any key ended elsewhere, the
pile is really tighter than it was. If the search says it came to rest, no key but A4 could move alone to a place near it that is
tighter by more than `tiny`. -/
theorem search_spec (t : Array U64 1024#usize) (P : Array U64 12800#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize)
    (start x : Array I64 88#usize) (order : Usize) (margin : I128) (all : ℕ)
    (tab : IsLogs t) (hg : Good bins ends all) (hst : ∀ n < 88, |ent start n| ≤ 600 * 2 ^ 32) (hmar : margin.val = marginN all)
    (hh : Held bins ends (ent start) (ent x) P) :
    pile.search t P bins ends start x order margin ⦃ (r : Bool × (Array U64 12800#usize) × (Array I64 88#usize)) =>
      Held bins ends (ent start) (ent r.2.2) r.2.1 ∧ ent r.2.2 48 = ent x 48 ∧
      ((∀ n < 88, ent r.2.2 n = ent x n) ∨ tightP bins ends (ent x) < tightP bins ends (ent r.2.2)) ∧
      (r.1 = true → ∀ n < 88, n ≠ 48 → AtRest bins ends all (ent start) (ent r.2.2) n) ⦄ := by
  unfold pile.search
  exact search_loop_spec t P bins ends start x order margin 0#usize all tab hg hst hmar hh

/-! ## Where one search starts and ends -/

/-- The nearest whole cent, halves up. -/
def nearest (x : ℤ) : ℤ := (x + 2 ^ 31) / 2 ^ 32

theorem nearest_close (x : ℤ) : |nearest x * 2 ^ 32 - x| ≤ 2 ^ 31 := by unfold nearest; rw [abs_le]; omega

/-- The rounded start is on every key's leash: half a cent is less than the shortest leash, 5 cents. -/
theorem nearest_leash (x : ℤ) {n : ℕ} (hn : n < 88) : OnLeash x n (nearest x) := by
  have h1 := nearest_close x
  have h2 := (leashN_range hn).1
  unfold OnLeash
  linarith

@[step]
theorem whole_spec (x : I64) (h : |x.val| ≤ 600 * 2 ^ 32) : pile.whole x ⦃ (r : I64) => r.val = nearest x.val ⦄ := by
  have hC := CENT_val
  rw [abs_le] at h
  have e1 : (1000#i64 : I64).val * CENT.val = 1000 * 2 ^ 32 := by rw [hC]; rfl
  unfold pile.whole
  step as ⟨i, hi⟩
  rw [hC] at hi
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  have hi2' : i2.val = 2 ^ 31 := by rw [hi2, hC]; rfl
  step as ⟨i3, hi3⟩
  step as ⟨i4, hi4⟩
  have hi4' : i4.val = (i3.val) / 2 ^ 32 := by
    rw [hi4, hC]; exact Int.tdiv_eq_ediv_of_nonneg (by omega)
  step as ⟨r, hr⟩
  unfold nearest
  omega

theorem wholes_loop_spec (s o : Array I64 88#usize) (n : Usize) (hn : n.val ≤ 88) (hs : ∀ n < 88, |ent s n| ≤ 600 * 2 ^ 32)
    (h : ∀ m < n.val, ent o m = nearest (ent s m)) :
    pile.wholes_loop s o n ⦃ (r : Array I64 88#usize) => ∀ m < 88, ent r m = nearest (ent s m) ⦄ := by
  have hK := KEYS_val
  unfold pile.wholes_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    have := hs n.val hlt'
    rw [← hi] at this
    step as ⟨i1, hi1⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    apply wholes_loop_spec s a n1 (by omega) hs
    intro m hm
    rw [ha]
    by_cases hmn : m = n.val
    · rw [hmn, Function.update_self, hi1, hi]
    · rw [Function.update_of_ne hmn]; exact h m (by omega)
  · rename_i hge
    have hn' : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    rw [hn'] at h; exact h
termination_by 88 - n.val
decreasing_by omega

@[step]
theorem wholes_spec (s : Array I64 88#usize) (hs : ∀ n < 88, |ent s n| ≤ 600 * 2 ^ 32) :
    pile.wholes s ⦃ (r : Array I64 88#usize) => ∀ m < 88, ent r m = nearest (ent s m) ⦄ := by
  unfold pile.wholes
  exact wholes_loop_spec s _ 0#usize (by simp) hs (by simp)

theorem all_near_loop_spec (s : Array I64 88#usize) (n : Usize) (hn : n.val ≤ 88) (h : ∀ m < n.val, |ent s m| ≤ 600 * 2 ^ 32) :
    pile.near_loop s n ⦃ (r : Bool) => r = true ↔ ∀ n < 88, |ent s n| ≤ 600 * 2 ^ 32 ⦄ := by
  have hK := KEYS_val
  have hC := CENT_val
  have e1 : (600#i64 : I64).val * CENT.val = 600 * 2 ^ 32 := by rw [hC]; rfl
  have e2 : ((-600)#i64 : I64).val * CENT.val = -(600 * 2 ^ 32) := by rw [hC]; rfl
  unfold pile.near_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    rw [hC] at hi1
    split
    · rename_i c
      have c' : i1.val < i.val := by scalar_tac
      simp only [WP.spec_ok]
      constructor
      · intro hc; cases hc
      · intro hc; have := abs_le.mp (hc n.val hlt'); omega
    rename_i c
    have c' : i.val ≤ i1.val := by scalar_tac
    step as ⟨i2, hi2⟩
    rw [hC] at hi2
    split
    · rename_i d
      have d' : i.val < i2.val := by scalar_tac
      simp only [WP.spec_ok]
      constructor
      · intro hc; cases hc
      · intro hc; have := abs_le.mp (hc n.val hlt'); omega
    rename_i d
    have d' : i2.val ≤ i.val := by scalar_tac
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    apply all_near_loop_spec s n1 (by omega)
    intro m hm
    by_cases hmn : m = n.val
    · rw [hmn, abs_le]; omega
    · exact h m (by omega)
  · rename_i hge
    have hn' : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    rw [hn'] at h
    exact ⟨fun _ => h, fun _ => trivial⟩
termination_by 88 - n.val
decreasing_by omega

/-- `near` says yes exactly when every key's start is within 600 cents of equal temperament. -/
@[step]
theorem all_near_spec (s : Array I64 88#usize) : pile.near s ⦃ (r : Bool) => r = true ↔ ∀ n < 88, |ent s n| ≤ 600 * 2 ^ 32 ⦄ := by
  unfold pile.near
  exact all_near_loop_spec s 0#usize (by simp) (by simp)

/-- The pile of the first n keys. -/
def pileTo (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) (n j : ℕ) : ℕ :=
  ∑ m ∈ Finset.range n, part bins (eN ends m) (eN ends (m + 1)) (p m) j

theorem pileTo_le (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (p : ℕ → ℤ) {n : ℕ} (hn : n ≤ 88) (j : ℕ) :
    pileTo bins ends p n j ≤ pileAt bins ends p j := by
  unfold pileTo pileAt
  apply Finset.sum_le_sum_of_subset
  exact Finset.range_mono hn

theorem pile_up_loop_spec (P : Array U64 12800#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (x : Array I64 88#usize)
    (n : Usize) (all : ℕ) (hg : Good bins ends all) (hx : ∀ n < 88, |ent x n| ≤ 700) (hn : n.val ≤ 88)
    (h : ∀ j < 12800, valN P j = pileTo bins ends (ent x) n.val j) :
    pile.pile_up_loop P bins ends x n ⦃ (R : Array U64 12800#usize) => ∀ j < 12800, valN R j = pileAt bins ends (ent x) j ⦄ := by
  have hK := KEYS_val
  unfold pile.pile_up_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    step as ⟨b, hb⟩
    rw [hn1'] at hb
    step as ⟨q, hq⟩
    have hrun : Run bins a.val b.val := by rw [ha, hb]; exact hg.run hlt'
    have hbl : b.val ≤ bins.val.length := by rw [hb]; exact (mono_le hg.mono (by omega) (le_refl _)).trans hg.len
    have hs : ∀ j < 12800, valN P j + part bins a.val b.val q.val j = pileTo bins ends (ent x) n1.val j := by
      intro j hj
      rw [h j hj, hn1', ha, hb, hq]
      unfold pileTo
      rw [Finset.sum_range_succ]
    have hfit : ∀ j < 12800, valN P j + part bins a.val b.val q.val j < 2 ^ 64 := by
      intro j hj
      rw [hs j hj]
      have a1 := pileTo_le bins ends (ent x) (n := n1.val) (by omega) j
      have a2 := pileAt_le hg hx hj
      have a3 := hg.most
      omega
    apply WP.spec_bind (put_loop_spec P bins b q a hbl hrun (by rw [hq]; exact hx n.val hlt') hfit)
    intro P1 hP1
    apply pile_up_loop_spec P1 bins ends x n1 all hg hx (by omega)
    intro j hj
    rw [hP1 j hj, hs j hj]
  · rename_i hge
    have hn' : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro j hj
    rw [h j hj, hn']; rfl
termination_by 88 - n.val
decreasing_by omega

theorem replicate_zero (k j : ℕ) : ((List.replicate k 0#u64)[j]!).val = 0 := by
  by_cases h : j < k
  · rw [get_eq (by simpa using h), List.getElem_replicate]; rfl
  · rw [getElem!_neg _ _ (by simpa using h)]; rfl

theorem repeat_zero (n : Usize) (j : ℕ) : (((Array.repeat n 0#u64 : Array U64 n)).val[j]!).val = 0 := by
  rw [Array.repeat_val]; exact replicate_zero n.val j

theorem valN_zero (j : ℕ) : valN (Array.repeat 12800#usize 0#u64) j = 0 := by unfold valN; exact repeat_zero _ j

/-- Where one search leaves the keys, against its rounded start: every key on the leash of its own start, A4 on its rounded start, and
either every key stands where it started or the pile is really tighter. -/
structure Searched (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (start p : ℕ → ℤ) : Prop where
  leash : ∀ n < 88, OnLeash (start n) n (p n)
  a4 : p 48 = nearest (start 48)
  tighter : (∀ n < 88, p n = nearest (start n)) ∨ tightP bins ends (fun n => nearest (start n)) < tightP bins ends p

/-- **One search, from start to end.** It never fails, and ends as `Searched` says. If it says it came to rest, then for every key but
A4 no place on its leash within 6 cents would make the pile tighter by more than `tiny`. -/
theorem settled_spec (t : Array U64 1024#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (start : Array I64 88#usize)
    (order : Usize) (margin : I128) (all : ℕ) (tab : IsLogs t) (hg : Good bins ends all) (hst : ∀ n < 88, |ent start n| ≤ 600 * 2 ^ 32)
    (hmar : margin.val = marginN all) :
    pile.settled t bins ends start order margin ⦃ (r : (Array I64 88#usize) × Bool) =>
      Searched bins ends (ent start) (ent r.1) ∧
      (r.2 = true → ∀ n < 88, n ≠ 48 → AtRest bins ends all (ent start) (ent r.1) n) ⦄ := by
  unfold pile.settled
  step as ⟨x, hx⟩
  have hl : ∀ n < 88, OnLeash (ent start n) n (ent x n) := fun n hn => by rw [hx n hn]; exact nearest_leash _ hn
  have hx7 : ∀ n < 88, |ent x n| ≤ 700 := fun n hn => ((hl n hn).near hn (hst n hn)).trans (by norm_num)
  apply WP.spec_bind (pile_up_loop_spec _ bins ends x 0#usize all hg hx7 (by simp) (fun j _ => by rw [valN_zero]; simp [pileTo]))
  intro P hP
  apply WP.spec_bind (search_spec t P bins ends start x order margin all tab hg hst hmar ⟨hl, hP⟩)
  rintro ⟨rm, rP, rx⟩ ⟨e1, e2, e3, e4⟩
  simp only at e1 e2 e3 e4
  show (ok (rx, rm) : Result _) ⦃ _ ⦄
  simp only [WP.spec_ok]
  refine ⟨⟨e1.leash, by rw [e2, hx 48 (by norm_num)], ?_⟩, e4⟩
  rcases e3 with e3 | e3
  · exact Or.inl (fun n hn => by rw [e3 n hn, hx n hn])
  · right
    rw [tightP_congr (q := ent x) (fun n hn => (hx n hn).symm)]
    exact e3

/-! ## In terms of entropy -/

/-- The entropy of the pile, in bits, when `all` is its energy: how evenly the energy is spread over the cents. -/
def entropy (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (all : ℕ) (p : ℕ → ℤ) : ℝ :=
  -∑ j ∈ Finset.range 12800, (pileAt bins ends p j / all : ℝ) * Real.logb 2 (pileAt bins ends p j / all)

/-- **Tighter is a lower entropy**: moving keys never changes the energy, so the entropy is log2 of it, less how tight the pile is
per unit of energy. -/
theorem entropy_eq {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} (hg : Good bins ends all) (h0 : 0 < all) {p : ℕ → ℤ}
    (hp : ∀ n < 88, |p n| ≤ 700) : entropy bins ends all p = Real.logb 2 all - tightP bins ends p / all := by
  have ha : (0 : ℝ) < all := by exact_mod_cast h0
  have hs : ((∑ j ∈ Finset.range 12800, pileAt bins ends p j : ℕ) : ℝ) = all := by rw [pileAt_sum hg hp]
  rw [Nat.cast_sum] at hs
  have term : ∀ j, (pileAt bins ends p j / all : ℝ) * Real.logb 2 (pileAt bins ends p j / all) =
      xlog (pileAt bins ends p j) / all - (pileAt bins ends p j : ℝ) * (Real.logb 2 all / all) := by
    intro j
    unfold xlog
    by_cases h : pileAt bins ends p j = 0
    · rw [h]; simp
    · have : ((pileAt bins ends p j : ℕ) : ℝ) ≠ 0 := by exact_mod_cast h
      rw [Real.logb_div this ha.ne']; ring
  unfold entropy
  rw [Finset.sum_congr rfl (fun j _ => term j), Finset.sum_sub_distrib, ← Finset.sum_div, ← Finset.sum_mul, hs, tightP_eq]
  unfold tightR
  field_simp
  ring

attribute [irreducible] entropy

/-- **What one search achieves, in entropy.** It never ends higher than its rounded start, and lower if any key moved. When it came to
rest, moving any one key but A4 to any place on its leash within 6 cents lowers the entropy by at most 1 / 2^27 + 131,072 / `all` bits. -/
theorem settled_entropy {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {all : ℕ} (hg : Good bins ends all) (h0 : 0 < all)
    {start p : ℕ → ℤ} (hst : ∀ n < 88, |start n| ≤ 600 * 2 ^ 32) (h : Searched bins ends start p) :
    entropy bins ends all p ≤ entropy bins ends all (fun n => nearest (start n)) ∧
    ((∃ n < 88, p n ≠ nearest (start n)) → entropy bins ends all p < entropy bins ends all (fun n => nearest (start n))) ∧
    ∀ n < 88, AtRest bins ends all start p n → ∀ q : ℤ, |q - p n| ≤ 6 → OnLeash (start n) n q →
      entropy bins ends all p - (1 / 2 ^ 27 + 2 ^ 17 / all) ≤ entropy bins ends all (Function.update p n q) := by
  have ha : (0 : ℝ) < all := by exact_mod_cast h0
  have n1 : ∀ n < 88, |p n| ≤ 700 := fun n hn => ((h.leash n hn).near hn (hst n hn)).trans (by norm_num)
  have n2 : ∀ n < 88, |nearest (start n)| ≤ 700 := fun n hn => ((nearest_leash _ hn).near hn (hst n hn)).trans (by norm_num)
  have e1 := entropy_eq hg h0 n1
  have e2 := entropy_eq hg h0 (p := fun n => nearest (start n)) n2
  have lo : ∀ {a b : ℝ}, a < b → Real.logb 2 all - b / all < Real.logb 2 all - a / all := by
    intro a b hab; have := div_lt_div_of_pos_right hab ha; linarith
  refine ⟨?_, ?_, ?_⟩
  · rcases h.tighter with c | c
    · rw [e1, e2, tightP_congr c]
    · rw [e1, e2]; exact (lo c).le
  · rintro ⟨n, hn, hne⟩
    rcases h.tighter with c | c
    · exact absurd (c n hn) hne
    · rw [e1, e2]; exact lo c
  · intro n hn hr q q1 q2
    have n3 : ∀ m < 88, |Function.update p n q m| ≤ 700 := by
      intro m hm
      by_cases hmn : m = n
      · rw [hmn, Function.update_self]; exact (q2.near hn (hst n hn)).trans (by norm_num)
      · rw [Function.update_of_ne hmn]; exact n1 m hm
    rw [e1, entropy_eq hg h0 n3]
    have h1 := div_le_div_of_nonneg_right (hr q q1 q2) ha.le
    have h2 : tiny all / all = 1 / 2 ^ 27 + 2 ^ 17 / all := by unfold tiny; field_simp
    rw [add_div, h2] at h1
    linarith

end

end Tuning
