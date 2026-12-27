import Tuning.Width

/-! # Spans cut into steps
Several curves set some keys first and lay the ones between along steps that grow by the same factor each time. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

@[step] theorem cast_ii {s : IScalarTy} (t : IScalarTy) (x : IScalar s) (h : IScalar.min t ≤ x.val ∧ x.val ≤ IScalar.max t) :
    lift (IScalar.cast t x) ⦃ y => y.val = x.val ⦄ := IScalar.cast_inBounds_spec t x h

/-- Where `along` puts a point: t / total of the way along the span, cut to a whole unit. -/
def alongZ (o span t total : ℤ) : ℤ := o + (span * t).tdiv total

/-- `along`: the point t / total of the way from `from`, to one unit; and inside the span when t is between 0 and the total. -/
@[step]
theorem along_spec (o span t total : I64) (ho : |o.val| ≤ 2 ^ 46) (hs : |span.val| ≤ 2 ^ 46) (ht : 0 ≤ t.val) (hT : 0 < total.val)
    (htT : t.val ≤ 2 * total.val) :
    mix.along o span t total ⦃ (r : I64) => r.val = alongZ o.val span.val t.val total.val ∧ |r.val| ≤ 2 ^ 48 ∧
      |(r.val : ℝ) - (o.val + span.val * ((t.val : ℝ) / total.val))| < 1 ∧
      (t.val ≤ total.val → (0 ≤ span.val → o.val ≤ r.val ∧ r.val ≤ o.val + span.val) ∧
        (span.val ≤ 0 → o.val + span.val ≤ r.val ∧ r.val ≤ o.val)) ⦄ := by
  unfold mix.along
  have hs' := abs_le.mp hs
  have ho' := abs_le.mp ho
  have ht63 : t.val < 2 ^ 63 := by scalar_tac
  have hp : |span.val * t.val| ≤ 2 ^ 46 * 2 ^ 63 := by
    rw [abs_mul, abs_of_nonneg ht]; exact mul_le_mul hs ht63.le ht (by norm_num)
  have hp' := abs_le.mp hp
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  have h2' : i2.val = span.val * t.val := by rw [h2, hi, h1]
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  have h4' : i4.val = (span.val * t.val).tdiv total.val := by
    have : i4.val = i2.val.tdiv i3.val := by simpa using h4
    rw [this, h2', h3]
  have hb : |i4.val| < 2 ^ 47 + 1 := by
    rw [h4']; apply tdiv_abs_lt hT
    rw [abs_mul, abs_of_nonneg ht]
    calc |span.val| * t.val ≤ 2 ^ 46 * (2 * total.val) := mul_le_mul hs htT ht (by norm_num)
      _ = total.val * (2 ^ 47 + 1 - 1) := by ring
  have hb' := abs_lt.mp hb
  clear hp hp'
  step as ⟨i5, h5⟩
  step as ⟨r, hr⟩
  have hrv : r.val = alongZ o.val span.val t.val total.val := by unfold alongZ; rw [hr, h5, h4']
  refine ⟨hrv, by rw [abs_le]; constructor <;> omega, ?_, ?_⟩
  · have h := tdiv_real (span.val * t.val) hT
    rw [hrv]; unfold alongZ; push_cast at h ⊢
    rw [show (span.val : ℝ) * ((t.val : ℝ) / total.val) = (span.val : ℝ) * t.val / total.val by ring]
    rw [abs_lt] at h ⊢; constructor <;> linarith [h.1, h.2]
  · intro hle
    rw [hrv]; unfold alongZ
    constructor
    · intro h0
      have a1 := Int.tdiv_nonneg (mul_nonneg h0 ht) hT.le
      have a2 : (span.val * t.val).tdiv total.val ≤ span.val := by
        rw [Int.tdiv_eq_ediv_of_nonneg (mul_nonneg h0 ht)]
        exact Int.ediv_le_of_le_mul hT (mul_le_mul_of_nonneg_left hle h0)
      constructor <;> omega
    · intro h0
      have e : (span.val * t.val).tdiv total.val = -((-span.val * t.val).tdiv total.val) := by
        rw [neg_mul, Int.neg_tdiv, neg_neg]
      have h0' : 0 ≤ -span.val := by omega
      have a1 := Int.tdiv_nonneg (mul_nonneg h0' ht) hT.le
      have a2 : (-span.val * t.val).tdiv total.val ≤ -span.val := by
        rw [Int.tdiv_eq_ediv_of_nonneg (mul_nonneg h0' ht)]
        exact Int.ediv_le_of_le_mul hT (mul_le_mul_of_nonneg_left hle h0')
      constructor <;> omega

/-! ## Steps that grow by one factor -/

/-- Entry n of a table of shares. -/
def sh (t : Array I64 16#usize) (n : ℕ) : ℤ := (t.val[n]!).val

theorem sh_get (t : Array I64 16#usize) (n : ℕ) (h : n < t.val.length) : (t.val[n]).val = sh t n := by
  unfold sh; rw [get_eq h]

theorem set_sh {t a : Array I64 16#usize} {i : Usize} {v : I64} (h : a = t.set i v) (hi : i.val < 16) (n : ℕ) :
    sh a n = if n = i.val then v.val else sh t n := by
  have hlen : t.val.length = 16 := by simp
  subst h; unfold sh
  by_cases h : n = i.val
  · subst h; simp [hlen, hi]
  · simp [h, List.getElem!_eq_getElem?_getD, Ne.symm h]

/-- The factor from one step to the next: a twelfth of c (in units of 2^-32 cent), as a ratio of sizes. -/
def factor (c : ℤ) : ℝ := (2 : ℝ) ^ ((c : ℝ) / 2 ^ 32 / 1200 / 12)

theorem factor_pos (c : ℤ) : 0 < factor c := Real.rpow_pos_of_pos (by norm_num) _

/-- The exact share of the span below step i, of twelve steps each `factor c` times the one before. -/
def shareR (c : ℤ) (i : ℕ) : ℝ := (∑ j ∈ Finset.range i, factor c ^ j) / ∑ j ∈ Finset.range 12, factor c ^ j

/-- h is step j's size, with 46 fractional bits. -/
def Near (c : ℤ) (j : ℕ) (h : ℤ) : Prop :=
  0 < h ∧ h < 2 ^ 58 ∧ (h : ℝ) ≤ 2 ^ 46 * factor c ^ j * (1 + 1 / 2 ^ 41) ∧ 2 ^ 46 * factor c ^ j * (1 - 1 / 2 ^ 41) - 1 ≤ h

theorem two_rpow_le {x : ℝ} (h0 : 0 ≤ x) (h1 : x ≤ 1) : (2 : ℝ) ^ x ≤ 1 + x := by
  have := rpow_one_add_le_one_add_mul_self (s := 1) (by norm_num) h0 h1
  norm_num at this; exact this

theorem near_of {c : ℤ} {j : ℕ} {h : ℤ} (hc : |c| ≤ 51000000000000) (hj : j < 12) (h58 : h < 2 ^ 58)
    (h1 : (h : ℝ) ≤ shiftR (2 ^ 46) (((c * j).tdiv 12 : ℤ) / 2 ^ 32))
    (h2 : shiftR (2 ^ 46) (((c * j).tdiv 12 : ℤ) / 2 ^ 32) * (1 - 1 / 2 ^ 43) - 1 < h) : Near c j h := by
  have d := tdiv_real (c * j) (d := 12) (by norm_num)
  set q : ℝ := (((c * j).tdiv 12 : ℤ) : ℝ) with hq
  have eF : factor c ^ j = (2 : ℝ) ^ ((c : ℝ) / 2 ^ 32 / 1200 / 12 * j) := by
    unfold factor; rw [← Real.rpow_natCast, ← Real.rpow_mul (by norm_num)]
  set e0 : ℝ := (c : ℝ) / 2 ^ 32 / 1200 / 12 * j with he0
  set e1 : ℝ := q / 2 ^ 32 / 1200 with he1
  have hd : |e1 - e0| ≤ 1 / 2 ^ 42 := by
    have : e1 - e0 = (q - ((c * j : ℤ) : ℝ) / 12) / (2 ^ 32 * 1200) := by rw [he0, he1]; push_cast; field_simp
    rw [this, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32 * 1200), div_le_iff₀ (by positivity)]
    push_cast at d ⊢; norm_num at d ⊢; linarith
  rw [abs_le] at hd
  have P0 := two_rpow_pos e0
  have u : (2 : ℝ) ^ e1 ≤ 2 ^ e0 * (1 + 1 / 2 ^ 42) := by
    calc (2 : ℝ) ^ e1 ≤ 2 ^ (e0 + 1 / 2 ^ 42) := by apply Real.rpow_le_rpow_of_exponent_le (by norm_num); linarith [hd.2]
      _ = 2 ^ e0 * 2 ^ (1 / 2 ^ 42 : ℝ) := Real.rpow_add (by norm_num) _ _
      _ ≤ _ := by apply mul_le_mul_of_nonneg_left _ P0.le; exact two_rpow_le (by positivity) (by norm_num)
  have l : (2 : ℝ) ^ e0 * (1 - 1 / 2 ^ 42) ≤ 2 ^ e1 := by
    calc _ ≤ (2 : ℝ) ^ e0 * 2 ^ (-(1 / 2 ^ 42) : ℝ) := by
          apply mul_le_mul_of_nonneg_left _ P0.le; exact two_rpow_neg_ge (by positivity)
      _ = 2 ^ (e0 + -(1 / 2 ^ 42)) := (Real.rpow_add (by norm_num) _ _).symm
      _ ≤ _ := by apply Real.rpow_le_rpow_of_exponent_le (by norm_num); linarith [hd.1]
  unfold shiftR at h1 h2
  rw [← he1] at h1 h2
  have big : (1 : ℝ) / 2 ^ 10 ≤ 2 ^ e0 := by
    have hc1 : -(51000000000000 : ℝ) ≤ c := by exact_mod_cast (abs_le.mp hc).1
    have hj1 : (j : ℝ) ≤ 11 := by exact_mod_cast Nat.le_of_lt_succ hj
    have hj0 : (0 : ℝ) ≤ j := Nat.cast_nonneg _
    have : (-10 : ℝ) ≤ e0 := by
      have k : (-10 / 11 : ℝ) ≤ (c : ℝ) / 2 ^ 32 / 1200 / 12 := by
        rw [le_div_iff₀ (by norm_num), le_div_iff₀ (by norm_num), le_div_iff₀ (by norm_num)]; norm_num; linarith
      rw [he0]; nlinarith
    calc (1 : ℝ) / 2 ^ 10 = 2 ^ (-10 : ℝ) := by rw [Real.rpow_neg (by norm_num)]; norm_num
      _ ≤ _ := Real.rpow_le_rpow_of_exponent_le (by norm_num) this
  have lo : (2 : ℝ) ^ 46 * 2 ^ e0 * (1 - 1 / 2 ^ 41) - 1 ≤ h := by
    have : (2 : ℝ) ^ 46 * 2 ^ e0 * (1 - 1 / 2 ^ 41) ≤ 2 ^ 46 * (2 ^ e0 * (1 - 1 / 2 ^ 42)) * (1 - 1 / 2 ^ 43) := by
      have k : (1 - 1 / 2 ^ 41 : ℝ) ≤ (1 - 1 / 2 ^ 42) * (1 - 1 / 2 ^ 43) := by norm_num
      calc _ ≤ (2 : ℝ) ^ 46 * 2 ^ e0 * ((1 - 1 / 2 ^ 42) * (1 - 1 / 2 ^ 43)) := by gcongr
        _ = _ := by ring
    have k2 : (2 : ℝ) ^ 46 * (2 ^ e0 * (1 - 1 / 2 ^ 42)) * (1 - 1 / 2 ^ 43) ≤ 2 ^ 46 * 2 ^ e1 * (1 - 1 / 2 ^ 43) := by
      apply mul_le_mul_of_nonneg_right _ (by norm_num); gcongr
    linarith
  refine ⟨?_, h58, ?_, ?_⟩
  · have : (0 : ℝ) < h := by
      have : (2 : ℝ) ^ 46 * (1 / 2 ^ 10) * (1 - 1 / 2 ^ 41) ≤ 2 ^ 46 * 2 ^ e0 * (1 - 1 / 2 ^ 41) := by
        apply mul_le_mul_of_nonneg_right _ (by norm_num); gcongr
      norm_num at this lo; linarith
    exact_mod_cast this
  · rw [eF]
    calc (h : ℝ) ≤ 2 ^ 46 * 2 ^ e1 := h1
      _ ≤ 2 ^ 46 * (2 ^ e0 * (1 + 1 / 2 ^ 42)) := by gcongr
      _ ≤ 2 ^ 46 * 2 ^ e0 * (1 + 1 / 2 ^ 41) := by
        rw [← mul_assoc]; apply mul_le_mul_of_nonneg_left _ (by positivity); norm_num
  · rw [eF]; exact lo

/-- The table is the running sum of twelve step sizes. -/
def Summed (c : ℤ) (t : Array I64 16#usize) : Prop :=
  ∃ h : ℕ → ℤ, (∀ j < 12, Near c j (h j)) ∧ ∀ m ≤ 12, sh t m = ∑ j ∈ Finset.range m, h j

theorem sum_small {c : ℤ} {h : ℕ → ℤ} {i : ℕ} (hh : ∀ j < i, Near c j (h j)) : 0 ≤ ∑ j ∈ Finset.range i, h j ∧ ∑ j ∈ Finset.range i, h j ≤ i * 2 ^ 58 := by
  constructor
  · exact Finset.sum_nonneg fun j hj => (hh j (Finset.mem_range.mp hj)).1.le
  · calc _ ≤ ∑ _j ∈ Finset.range i, (2 : ℤ) ^ 58 := Finset.sum_le_sum fun j hj => (hh j (Finset.mem_range.mp hj)).2.1.le
      _ = _ := by simp

theorem steps_loop_spec (c : I64) (t : Array I64 16#usize) (s : I64) (i : Usize) (hc : |c.val| ≤ 51000000000000) (hi : i.val ≤ 12)
    (h : ℕ → ℤ) (hh : ∀ j < i.val, Near c.val j (h j)) (ht : ∀ m < i.val, sh t m = ∑ j ∈ Finset.range m, h j)
    (hs : s.val = ∑ j ∈ Finset.range i.val, h j) :
    mix.steps_loop c t s i ⦃ r => ∃ t', r = some t' ∧ Summed c.val t' ⦄ := by
  unfold mix.steps_loop
  have hlen : t.val.length = 16 := by simp
  obtain ⟨s0, s1⟩ := sum_small hh
  rw [← hs] at s0 s1
  have s2 : s.val ≤ 12 * 2 ^ 58 := by
    have : (i.val : ℤ) ≤ 12 := by exact_mod_cast hi
    nlinarith
  split
  · rename_i hlt
    have hlt' : i.val < 12 := by scalar_tac
    have hc' := abs_le.mp hc
    step as ⟨v, back, hv, hback⟩
    step as ⟨i1, h1⟩
    have hm : |c.val * i1.val| ≤ 51000000000000 * 12 := by
      rw [abs_mul, h1]; exact mul_le_mul hc (by rw [abs_of_nonneg (by positivity)]; exact_mod_cast hi) (abs_nonneg _) (by norm_num)
    have hm' := abs_le.mp hm
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    have h3' : i3.val = (c.val * i.val).tdiv 12 := by
      have : i3.val = i2.val.tdiv 12 := by simpa using h3
      rw [this, h2, h1]
    have h3b : |i3.val| < 12000 * 2 ^ 32 := by
      rw [h3', ← h1]; apply tdiv_abs_lt (by norm_num); refine hm.trans (by norm_num)
    step as ⟨o, g, hg, g58, g1, g2⟩
    subst hg
    simp only
    split
    · rename_i hgt; exfalso; scalar_tac
    · step as ⟨i4, h4⟩
      step as ⟨s', hs'⟩
      step as ⟨i5, h5⟩
      have h5' : i5.val = i.val + 1 := h5
      have hN : Near c.val i.val g.val := by
        apply near_of hc hlt' (by exact_mod_cast g58)
        · rw [h3'] at g1; norm_num at g1 ⊢; exact g1
        · rw [h3'] at g2; norm_num at g2 ⊢; exact g2
      set h' : ℕ → ℤ := fun j => if j = i.val then (g.val : ℤ) else h j with hh'
      have hsame : ∀ m ≤ i.val, ∑ j ∈ Finset.range m, h' j = ∑ j ∈ Finset.range m, h j := fun m hm =>
        Finset.sum_congr rfl fun j hj => by
          have := Finset.mem_range.mp hj
          rw [hh']; simp only; rw [ite_eq_right (by omega)]
      apply steps_loop_spec c _ s' i5 hc (by omega) h'
      · intro j hj
        by_cases e : j = i.val
        · rw [hh']; simp only [e, ite_true]; exact hN
        · rw [hh']; simp only [e, ite_false]; exact hh j (by omega)
      · intro m hm
        have hset : back s = t.set i s := by simpa using congrFun hback s
        rw [set_sh hset (by omega)]
        by_cases e : m = i.val
        · rw [ite_eq_left e, e, hsame _ le_rfl, hs]
        · rw [ite_eq_right e, hsame _ (by omega)]; exact ht m (by omega)
      · rw [h5', Finset.sum_range_succ, hsame _ le_rfl, hs', hs, h4, hh']; simp
  · rename_i hge
    have e12 : i.val = 12 := by scalar_tac
    step as ⟨t1, ht1⟩
    refine ⟨t1, rfl, h, fun j hj => hh j (by omega), fun m hm => ?_⟩
    rw [set_sh ht1 (by simp)]
    by_cases e : m = 12
    · rw [ite_eq_left (by simpa using e), hs, e12, e]
    · rw [ite_eq_right (by simpa using e)]; exact ht m (by omega)
termination_by 12 - i.val
decreasing_by omega

/-- What `steps` gives: twelve steps whose running sums are, to one part in 2^38 of the whole, those of a steady factor. -/
structure IsSteps (c : ℤ) (t : Array I64 16#usize) : Prop where
  zero : sh t 0 = 0
  up : ∀ i j, i < j → j ≤ 12 → sh t i < sh t j
  size : 2 ^ 45 ≤ sh t 12 ∧ sh t 12 ≤ 2 ^ 62
  share : ∀ i ≤ 12, |(sh t i : ℝ) / sh t 12 - shareR c i| ≤ 1 / 2 ^ 38

theorem IsSteps.of_summed {c : ℤ} {t : Array I64 16#usize} (H : Summed c t) : IsSteps c t := by
  obtain ⟨h, hh, ht⟩ := H
  have F := factor_pos c
  set P : ℕ → ℝ := fun i => ∑ j ∈ Finset.range i, factor c ^ j with hP
  have P0 : ∀ i, 0 ≤ P i := fun i => Finset.sum_nonneg fun j _ => (pow_pos F j).le
  have Pm : ∀ i ≤ 12, P i ≤ P 12 := fun i hi =>
    Finset.sum_le_sum_of_subset_of_nonneg (Finset.range_mono hi) fun j _ _ => (pow_pos F j).le
  have P1 : 1 ≤ P 12 := by
    have : P 1 ≤ P 12 := Pm 1 (by norm_num)
    have e : P 1 = 1 := by simp [hP]
    linarith
  have near : ∀ i ≤ 12, |(sh t i : ℝ) - 2 ^ 46 * P i| ≤ 1 / 2 ^ 40 * (2 ^ 46 * P 12) := by
    intro i hi
    have e : (sh t i : ℝ) - 2 ^ 46 * P i = ∑ j ∈ Finset.range i, ((h j : ℝ) - 2 ^ 46 * factor c ^ j) := by
      rw [ht i hi, hP, Finset.sum_sub_distrib, ← Finset.mul_sum]; push_cast; rfl
    rw [e]
    calc _ ≤ ∑ j ∈ Finset.range i, |(h j : ℝ) - 2 ^ 46 * factor c ^ j| := Finset.abs_sum_le_sum_abs _ _
      _ ≤ ∑ j ∈ Finset.range i, (2 ^ 46 * factor c ^ j * (1 / 2 ^ 41) + 1) := by
        apply Finset.sum_le_sum; intro j hj
        obtain ⟨_, _, a, b⟩ := hh j (by have := Finset.mem_range.mp hj; omega)
        rw [abs_le]; constructor <;> linarith
      _ = 2 ^ 46 * (1 / 2 ^ 41) * P i + i := by
        rw [Finset.sum_add_distrib, ← Finset.sum_mul, ← Finset.mul_sum]; simp [hP]; ring
      _ ≤ _ := by
        have : (i : ℝ) ≤ 12 := by exact_mod_cast hi
        have := Pm i hi
        norm_num; linarith
  have up1 : ∀ i j, i < j → j ≤ 12 → sh t i < sh t j := by
    intro i j hij hj
    rw [ht i (by omega), ht j hj]
    apply Finset.sum_lt_sum_of_subset (Finset.range_mono hij.le) (Finset.mem_range.mpr hij) (by simp)
      (hh i (by omega)).1 fun k hk _ => (hh k (by have := Finset.mem_range.mp hk; omega)).1.le
  refine ⟨by rw [ht 0 (by norm_num)]; simp, up1, ⟨?_, ?_⟩, ?_⟩
  · have := near 12 le_rfl
    rw [abs_le] at this
    have : (2 : ℝ) ^ 45 ≤ sh t 12 := by norm_num at this ⊢; linarith [this.1]
    exact_mod_cast this
  · rw [ht 12 le_rfl]; exact (sum_small hh).2.trans (by norm_num)
  · intro i hi
    have a := abs_le.mp (near i hi)
    have b := abs_le.mp (near 12 le_rfl)
    have S0 : (0 : ℝ) < sh t 12 := by have b1 := b.1; norm_num at b1; linarith
    have T0 : (0 : ℝ) < P 12 := by linarith
    have e : shareR c i = P i / P 12 := rfl
    rw [e, div_sub_div _ _ S0.ne' T0.ne', abs_div, abs_of_pos (mul_pos S0 T0), div_le_iff₀ (mul_pos S0 T0)]
    have q1 : |(sh t i : ℝ) * P 12 - sh t 12 * P i| ≤ 1 / 2 ^ 40 * (2 ^ 46 * P 12) * P 12 * 2 := by
      have e2 : (sh t i : ℝ) * P 12 - sh t 12 * P i = (sh t i - 2 ^ 46 * P i) * P 12 - (sh t 12 - 2 ^ 46 * P 12) * P i := by ring
      rw [e2]
      calc _ ≤ |(sh t i - 2 ^ 46 * P i) * P 12| + |(sh t 12 - 2 ^ 46 * P 12) * P i| := abs_sub _ _
        _ ≤ 1 / 2 ^ 40 * (2 ^ 46 * P 12) * P 12 + 1 / 2 ^ 40 * (2 ^ 46 * P 12) * P 12 := by
          rw [abs_mul, abs_mul, abs_of_pos T0, abs_of_nonneg (P0 i)]
          exact add_le_add (mul_le_mul_of_nonneg_right (near i hi) T0.le)
            (mul_le_mul (near 12 le_rfl) (Pm i hi) (P0 i) (by positivity))
        _ = _ := by ring
    refine q1.trans ?_
    have q2 : 2 ^ 46 * P 12 * (1 / 2) ≤ sh t 12 := by norm_num at b ⊢; linarith [b.1]
    calc 1 / 2 ^ 40 * (2 ^ 46 * P 12) * P 12 * 2 = 1 / 2 ^ 38 * ((2 ^ 46 * P 12 * (1 / 2)) * P 12) := by ring
      _ ≤ _ := by gcongr

/-- `steps`: refuses only factors past about 11,874 cents (ten octaves); otherwise twelve steps of a steady factor. -/
@[step]
theorem steps_spec (c : I64) :
    mix.steps c ⦃ r => (|c.val| ≤ 51000000000000 → ∃ t, r = some t ∧ IsSteps c.val t) ∧ (51000000000000 < |c.val| → r = none) ⦄ := by
  unfold mix.steps
  split
  · rename_i h
    have : 51000000000000 < c.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun h2 => by have := (abs_le.mp h2).2; omega, fun _ => trivial⟩
  · rename_i h
    split
    · rename_i h1
      have : c.val < -51000000000000 := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨fun h2 => by have := (abs_le.mp h2).1; omega, fun _ => trivial⟩
    · rename_i h1
      have hc : |c.val| ≤ 51000000000000 := by rw [abs_le]; constructor <;> scalar_tac
      apply WP.spec_mono (steps_loop_spec c _ 0#i64 0#usize hc (by simp) (fun _ => 0) (by simp) (by simp) (by simp))
      rintro r ⟨t, rfl, ht⟩
      exact ⟨fun _ => ⟨t, rfl, .of_summed ht⟩, fun h2 => by omega⟩

/-! ## Laying keys along a span -/

theorem span_up_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (key count : Usize) (k : U64) (o span : I64)
    (t : Array I64 16#usize) (total : I64) (i : Usize) (hb : Fine b) (hk : k.val ≤ 64) (hc : key.val + count.val ≤ 88)
    (hc16 : count.val ≤ 16) (ho : |o.val| ≤ 2 ^ 46) (hs : |span.val| ≤ 2 ^ 46) (hT : 0 < total.val)
    (ht : ∀ i < count.val, 0 ≤ sh t i ∧ sh t i ≤ 2 * total.val) (hi : 1 ≤ i.val) :
    mix.span_up_loop b x key count k o span t total i ⦃ (y : Array I64 88#usize) =>
      (∀ n, n < key.val + i.val ∨ key.val + count.val ≤ n → ent y n = ent x n) ∧
      (∀ j, i.val ≤ j → j < count.val → |ent y (key.val + j)| ≤ 2 ^ 49 ∧
        |(ent y (key.val + j) : ℝ) + pOff (bA b (key.val + j)) (k.val ^ 2) * 2 ^ 32 - alongZ o.val span.val (sh t j) total.val| < 1.2) ⦄ := by
  unfold mix.span_up_loop
  have hlt16 : t.val.length = 16 := by simp
  have hlb : b.val.length = 88 := by simp
  have hlx : x.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < count.val := by scalar_tac
    step as ⟨i1, h1⟩
    have h1' : i1.val = sh t i.val := by rw [h1, sh_get]
    have hti := ht i.val hlt'
    step as ⟨i2, a1, a2, _, _⟩
    have a2' := abs_le.mp a2
    step as ⟨i3, h3⟩
    have h3' : i3.val = key.val + i.val := h3
    step as ⟨i4, h4⟩
    have h4' : i4 = b.val[key.val + i.val]! := by rw [h4, get_eq (by omega)]; simp only [h3']
    have hb4 : i4.val ≤ 2 ^ 48 := by rw [h4']; exact hb _ (by omega)
    step as ⟨i5, o1, o2⟩
    have o1' := abs_lt.mp o1
    step as ⟨i6, h6⟩
    step as ⟨a, ha⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = i.val + 1 := h7
    have hsn := set_ent' ha (by omega)
    apply WP.spec_mono (span_up_loop_spec b a key count k o span t total i7 hb hk hc hc16 ho hs hT ht (by omega))
    intro y ⟨g1, g2⟩
    constructor
    · intro n hn; rw [g1 n (by omega), hsn, ite_eq_right (by omega)]
    · intro j hj1 hj2
      by_cases e : j = i.val
      · subst e
        have ey : ent y (key.val + i.val) = i6.val := by rw [g1 _ (by omega), hsn, ite_eq_left h3'.symm]
        rw [ey, h6]
        constructor
        · rw [abs_le]; constructor <;> omega
        · rw [← h1', ← a1]; unfold bA; rw [← h4']; push_cast
          rw [abs_lt] at o2 ⊢; constructor <;> linarith [o2.1, o2.2]
      · exact g2 j (by omega) hj2
  · rename_i hge
    have : count.val ≤ i.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => trivial, fun j h1 h2 => by omega⟩
termination_by count.val - i.val
decreasing_by omega

/-- `span_up`: partial k of keys key + 1 to key + count - 1 lies along the span by the table's shares; no other key changes. -/
@[step]
theorem span_up_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (key count : Usize) (k : U64) (o span : I64)
    (t : Array I64 16#usize) (total : I64) (hb : Fine b) (hk : k.val ≤ 64) (hc : key.val + count.val ≤ 88)
    (hc16 : count.val ≤ 16) (ho : |o.val| ≤ 2 ^ 46) (hs : |span.val| ≤ 2 ^ 46) (hT : 0 < total.val)
    (ht : ∀ i < count.val, 0 ≤ sh t i ∧ sh t i ≤ 2 * total.val) :
    mix.span_up b x key count k o span t total ⦃ (y : Array I64 88#usize) =>
      (∀ n, n ≤ key.val ∨ key.val + count.val ≤ n → ent y n = ent x n) ∧
      (∀ j, 1 ≤ j → j < count.val → |ent y (key.val + j)| ≤ 2 ^ 49 ∧
        |(ent y (key.val + j) : ℝ) + pOff (bA b (key.val + j)) (k.val ^ 2) * 2 ^ 32 - alongZ o.val span.val (sh t j) total.val| < 1.2) ⦄ := by
  unfold mix.span_up
  apply WP.spec_mono (span_up_loop_spec b x key count k o span t total 1#usize hb hk hc hc16 ho hs hT ht (by simp))
  intro y ⟨g1, g2⟩
  refine ⟨fun n hn => g1 n ?_, fun j h1 h2 => g2 j (by simpa using h1) h2⟩
  simp; omega

end

end Tuning
