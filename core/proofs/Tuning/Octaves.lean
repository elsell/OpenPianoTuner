import Tuning.Width

/-! # A curve from octave widths
"Least roughness" decides by a model of hearing how wide each octave should be. That decision is not proven. What is proven is what
happens next: the widths are steadied by medians and averages, and the curve has exactly those octaves. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-! ## Medians -/

/-- r is the middle one of an odd list: one of its numbers, with more than half of them at or below it and more than half at or above. -/
def Middle (l : List ℤ) (r : ℤ) : Prop := r ∈ l ∧ l.length < 2 * l.countP (· ≤ r) ∧ l.length < 2 * l.countP (r ≤ ·)

def mid3 (a b c : ℤ) : ℤ := max (min a b) (min (max a b) c)
def mid5 (a b c d e : ℤ) : ℤ := mid3 (max (min a b) (min c d)) (min (max a b) (max c d)) e

theorem count3 {a b c : ℤ} (p : ℤ → Bool) (h1 : p a ∨ p b) (h2 : p a ∨ p c) (h3 : p b ∨ p c) : 3 < 2 * [a, b, c].countP p := by
  cases ha : p a <;> cases hb : p b <;> cases hc : p c <;> simp_all

theorem count5 {a b c d e : ℤ} (p : ℤ → Bool) (h1 : p a ∨ p b ∨ p c) (h2 : p a ∨ p b ∨ p d) (h3 : p a ∨ p b ∨ p e) (h4 : p a ∨ p c ∨ p d)
    (h5 : p a ∨ p c ∨ p e) (h6 : p a ∨ p d ∨ p e) (h7 : p b ∨ p c ∨ p d) (h8 : p b ∨ p c ∨ p e) (h9 : p b ∨ p d ∨ p e) (h10 : p c ∨ p d ∨ p e) :
    5 < 2 * [a, b, c, d, e].countP p := by
  cases ha : p a <;> cases hb : p b <;> cases hc : p c <;> cases hd : p d <;> cases he : p e <;> simp_all

theorem mid3_middle (a b c : ℤ) : Middle [a, b, c] (mid3 a b c) := by
  refine ⟨?_, ?_, ?_⟩
  · simp only [List.mem_cons, List.not_mem_nil, or_false]; unfold mid3; omega
  · apply count3 <;> simp only [decide_eq_true_eq] <;> unfold mid3 <;> omega
  · apply count3 <;> simp only [decide_eq_true_eq] <;> unfold mid3 <;> omega

theorem mid5_middle (a b c d e : ℤ) : Middle [a, b, c, d, e] (mid5 a b c d e) := by
  refine ⟨?_, ?_, ?_⟩
  · simp only [List.mem_cons, List.not_mem_nil, or_false]; unfold mid5 mid3; omega
  · apply count5 <;> simp only [decide_eq_true_eq] <;> unfold mid5 mid3 <;> omega
  · apply count5 <;> simp only [decide_eq_true_eq] <;> unfold mid5 mid3 <;> omega

@[local step] theorem min_spec (a b : I64) : octaves.min a b ⦃ (r : I64) => r.val = min a.val b.val ⦄ := by
  unfold octaves.min
  split
  · rename_i h; have : a.val < b.val := by scalar_tac
    simp only [WP.spec_ok]; omega
  · rename_i h; have : b.val ≤ a.val := by scalar_tac
    simp only [WP.spec_ok]; omega

@[local step] theorem max_spec (a b : I64) : octaves.max a b ⦃ (r : I64) => r.val = max a.val b.val ⦄ := by
  unfold octaves.max
  split
  · rename_i h; have : a.val < b.val := by scalar_tac
    simp only [WP.spec_ok]; omega
  · rename_i h; have : b.val ≤ a.val := by scalar_tac
    simp only [WP.spec_ok]; omega

/-- `middle3` is the median of three. -/
@[local step] theorem middle3_spec (a b c : I64) :
    octaves.middle3 a b c ⦃ (r : I64) => r.val = mid3 a.val b.val c.val ∧ Middle [a.val, b.val, c.val] r.val ⦄ := by
  unfold octaves.middle3
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨r, hr⟩
  have e : r.val = mid3 a.val b.val c.val := by rw [hr, h2, hi, h1]; rfl
  exact ⟨e, e ▸ mid3_middle _ _ _⟩

/-- `middle5` is the median of five. -/
@[local step] theorem middle5_spec (a b c d e : I64) :
    octaves.middle5 a b c d e ⦃ (r : I64) => r.val = mid5 a.val b.val c.val d.val e.val ∧ Middle [a.val, b.val, c.val, d.val, e.val] r.val ⦄ := by
  unfold octaves.middle5
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  step as ⟨r, hr, _⟩
  have k : r.val = mid5 a.val b.val c.val d.val e.val := by rw [hr, h2, h5, hi, h1, h3, h4]; rfl
  exact ⟨k, k ▸ mid5_middle _ _ _ _ _⟩

/-! ## Steadied widths -/

/-- The proposed width of the octave above key n. -/
def wid (w : Array I64 76#usize) (n : ℕ) : ℤ := (w.val[n]!).val

/-- The proposed widths around key n: two each side, fewer at the ends. -/
def nearby (w : Array I64 76#usize) (n : ℕ) : List ℤ :=
  if n = 0 ∨ n = 75 then [wid w n] else if n = 1 ∨ n = 74 then [wid w (n - 1), wid w n, wid w (n + 1)]
  else [wid w (n - 2), wid w (n - 1), wid w n, wid w (n + 1), wid w (n + 2)]

/-- Their median. -/
def medW (w : Array I64 76#usize) (n : ℕ) : ℤ :=
  if n = 0 ∨ n = 75 then wid w n else if n = 1 ∨ n = 74 then mid3 (wid w (n - 1)) (wid w n) (wid w (n + 1))
  else mid5 (wid w (n - 2)) (wid w (n - 1)) (wid w n) (wid w (n + 1)) (wid w (n + 2))

theorem medW_middle (w : Array I64 76#usize) (n : ℕ) : Middle (nearby w n) (medW w n) := by
  unfold nearby medW
  split
  · simp [Middle]
  · split
    · exact mid3_middle _ _ _
    · exact mid5_middle _ _ _ _ _

/-- The steadied width: medians averaged with their neighbours', the nearest counting most, and cut to a whole unit. -/
def steadyZ (w : Array I64 76#usize) (n : ℕ) : ℤ :=
  if n = 0 ∨ n = 75 then medW w n
  else if n = 1 ∨ n = 74 then (2 * medW w (n - 1) + 3 * medW w n + 2 * medW w (n + 1)).tdiv 7
  else (medW w (n - 2) + 2 * medW w (n - 1) + 3 * medW w n + 2 * medW w (n + 1) + medW w (n + 2)).tdiv 9

theorem tdiv_between {a d lo hi : ℤ} (hd : 0 < d) (h1 : lo * d ≤ a) (h2 : a ≤ hi * d) : lo ≤ a.tdiv d ∧ a.tdiv d ≤ hi := by
  rcases le_total 0 a with h | h
  · rw [Int.tdiv_eq_ediv_of_nonneg h]
    exact ⟨Int.le_ediv_of_mul_le hd h1, Int.ediv_le_of_le_mul hd h2⟩
  · have e : a.tdiv d = -((-a) / d) := by rw [← Int.tdiv_eq_ediv_of_nonneg (by omega), Int.neg_tdiv]; ring
    have k1 : (-a) / d ≤ -lo := Int.ediv_le_of_le_mul hd (by nlinarith)
    have k2 : -hi ≤ (-a) / d := Int.le_ediv_of_mul_le hd (by nlinarith)
    rw [e]; constructor <;> omega

theorem medW_between {w : Array I64 76#usize} {n : ℕ} {lo hi : ℤ} (hn : n < 76) (h : ∀ k < 76, n ≤ k + 2 → k ≤ n + 2 → lo ≤ wid w k ∧ wid w k ≤ hi) :
    lo ≤ medW w n ∧ medW w n ≤ hi := by
  have hm := (medW_middle w n).1
  unfold nearby at hm
  split at hm
  · rw [List.mem_singleton] at hm; rw [hm]; exact h n hn (by omega) (by omega)
  · split at hm
    · simp only [List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with hm | hm | hm <;> rw [hm] <;> exact h _ (by omega) (by omega) (by omega)
    · simp only [List.mem_cons, List.not_mem_nil, or_false] at hm
      rcases hm with hm | hm | hm | hm | hm <;> rw [hm] <;> exact h _ (by omega) (by omega) (by omega)

/-- A steadied width is never wider than the widest, nor narrower than the narrowest, of the widths proposed up to four keys away. -/
theorem steady_between {w : Array I64 76#usize} {n : ℕ} {lo hi : ℤ} (hn : n < 76)
    (h : ∀ k < 76, n ≤ k + 4 → k ≤ n + 4 → lo ≤ wid w k ∧ wid w k ≤ hi) : lo ≤ steadyZ w n ∧ steadyZ w n ≤ hi := by
  have m : ∀ k < 76, n ≤ k + 2 → k ≤ n + 2 → lo ≤ medW w k ∧ medW w k ≤ hi := fun k hk h1 h2 =>
    medW_between hk fun j hj h3 h4 => h j hj (by omega) (by omega)
  unfold steadyZ
  split
  · exact m n hn (by omega) (by omega)
  · split
    · have a := m (n - 1) (by omega) (by omega) (by omega); have b := m n hn (by omega) (by omega); have c := m (n + 1) (by omega) (by omega) (by omega)
      apply tdiv_between (by norm_num) <;> omega
    · have a := m (n - 1) (by omega) (by omega) (by omega); have b := m n hn (by omega) (by omega); have c := m (n + 1) (by omega) (by omega) (by omega)
      have d := m (n - 2) (by omega) (by omega) (by omega); have e := m (n + 2) (by omega) (by omega) (by omega)
      apply tdiv_between (by norm_num) <;> omega

/-- Widths the code accepts: each octave at most 100 cents off a pure one. -/
def Sensible (w : Array I64 76#usize) : Prop := ∀ n < 76, |wid w n| ≤ 100 * 2 ^ 32

theorem wid_get (w : Array I64 76#usize) (n : ℕ) (h : n < w.val.length) : (w.val[n]).val = wid w n := by unfold wid; rw [get_eq h]

theorem median_spec (w : Array I64 76#usize) (n : Usize) (hn : n.val < 76) : octaves.median w n ⦃ (r : I64) => r.val = medW w n.val ⦄ := by
  unfold octaves.median
  have hl : w.val.length = 76 := by simp
  split
  · rename_i h; have h' : n.val = 0 := by rw [h]; rfl
    step as ⟨r, hr⟩
    unfold medW; rw [ite_eq_left (Or.inl h'), hr, wid_get]
  · rename_i h; have h' : n.val ≠ 0 := by scalar_tac
    split
    · rename_i h2; have h2' : n.val = 75 := by rw [h2]; rfl
      step as ⟨r, hr⟩
      unfold medW; rw [ite_eq_left (Or.inr h2'), hr, wid_get]
    · rename_i h2; have h2' : n.val ≠ 75 := by scalar_tac
      split
      · rename_i h3; have h3' : n.val = 1 := by rw [h3]; rfl
        step as ⟨i, e0⟩
        step as ⟨i1, e1⟩
        step as ⟨i2, e2⟩
        step as ⟨i3, e3⟩
        step as ⟨i4, e4⟩
        step as ⟨r, hr, _⟩
        have q0 : i.val = n.val - 1 := by omega
        have q3 : i3.val = n.val + 1 := e3
        unfold medW; rw [ite_eq_right (by omega), ite_eq_left (Or.inl h3'), hr, e1, e2, e4, wid_get, wid_get, wid_get, q0, q3]
      · rename_i h3; have h3' : n.val ≠ 1 := by scalar_tac
        split
        · rename_i h4; have h4' : n.val = 74 := by rw [h4]; rfl
          step as ⟨i, e0⟩
          step as ⟨i1, e1⟩
          step as ⟨i2, e2⟩
          step as ⟨i3, e3⟩
          step as ⟨i4, e4⟩
          step as ⟨r, hr, _⟩
          have q0 : i.val = n.val - 1 := by omega
          have q3 : i3.val = n.val + 1 := e3
          unfold medW; rw [ite_eq_right (by omega), ite_eq_left (Or.inr h4'), hr, e1, e2, e4, wid_get, wid_get, wid_get, q0, q3]
        · rename_i h4; have h4' : n.val ≠ 74 := by scalar_tac
          step as ⟨i, e0⟩
          step as ⟨i1, e1⟩
          step as ⟨i2, e2⟩
          step as ⟨i3, e3⟩
          step as ⟨i4, e4⟩
          step as ⟨i5, e5⟩
          step as ⟨i6, e6⟩
          step as ⟨i7, e7⟩
          step as ⟨i8, e8⟩
          step as ⟨r, hr, _⟩
          have q0 : i.val = n.val - 2 := by omega
          have q2 : i2.val = n.val - 1 := by omega
          have q5 : i5.val = n.val + 1 := e5
          have q7 : i7.val = n.val + 2 := e7
          unfold medW; rw [ite_eq_right (by omega), ite_eq_right (by omega), hr, e1, e3, e4, e6, e8, wid_get, wid_get, wid_get, wid_get, wid_get, q0, q2, q5, q7]

theorem medW_small {w : Array I64 76#usize} (hw : Sensible w) {n : ℕ} (hn : n < 76) : -(2 ^ 39) ≤ medW w n ∧ medW w n ≤ 2 ^ 39 :=
  medW_between hn fun k hk _ _ => by have := abs_le.mp (hw k hk); constructor <;> omega

theorem steadyZ_small {w : Array I64 76#usize} (hw : Sensible w) {n : ℕ} (hn : n < 76) : -(2 ^ 39) ≤ steadyZ w n ∧ steadyZ w n ≤ 2 ^ 39 :=
  steady_between hn fun k hk _ _ => by have := abs_le.mp (hw k hk); constructor <;> omega

/-- `steady` is exactly the average described above. -/
theorem steady_spec (w : Array I64 76#usize) (n : Usize) (hw : Sensible w) (hn : n.val < 76) :
    octaves.steady w n ⦃ (r : I64) => r.val = steadyZ w n.val ⦄ := by
  unfold octaves.steady
  have hl : w.val.length = 76 := by simp
  split
  · rename_i h; have h' : n.val = 0 := by rw [h]; rfl
    unfold steadyZ; rw [ite_eq_left (Or.inl h')]; exact median_spec w n hn
  · rename_i h; have h' : n.val ≠ 0 := by scalar_tac
    split
    · rename_i h2; have h2' : n.val = 75 := by rw [h2]; rfl
      unfold steadyZ; rw [ite_eq_left (Or.inr h2')]; exact median_spec w n hn
    · rename_i h2; have h2' : n.val ≠ 75 := by scalar_tac
      have mb := medW_small hw hn
      have ma := medW_small hw (n := n.val - 1) (by omega)
      have mc := medW_small hw (n := n.val + 1) (by omega)
      have three : (n.val = 1 ∨ n.val = 74) → (do
          let i ← n - 1#usize
          let i1 ← octaves.median w i
          let i2 ← 2#i64 * i1
          let i3 ← octaves.median w n
          let i4 ← 3#i64 * i3
          let i5 ← i2 + i4
          let i6 ← n + 1#usize
          let i7 ← octaves.median w i6
          let i8 ← 2#i64 * i7
          let i9 ← i5 + i8
          i9 / 7#i64) ⦃ (r : I64) => r.val = (2 * medW w (n.val - 1) + 3 * medW w n.val + 2 * medW w (n.val + 1)).tdiv 7 ⦄ := by
        intro _
        step as ⟨i, e0⟩
        have q0 : i.val = n.val - 1 := by omega
        step with median_spec as ⟨i1, e1⟩
        rw [q0] at e1
        step as ⟨i2, e2⟩
        step with median_spec as ⟨i3, e3⟩
        step as ⟨i4, e4⟩
        step as ⟨i5, e5⟩
        step as ⟨i6, e6⟩
        have q6 : i6.val = n.val + 1 := e6
        step with median_spec as ⟨i7, e7⟩
        rw [q6] at e7
        step as ⟨i8, e8⟩
        step as ⟨i9, e9⟩
        step as ⟨r, hr⟩
        have hr' : r.val = (i9.val).tdiv 7 := by simpa using hr
        rw [hr', e9, e5, e2, e4, e8, e1, e3, e7]
      split
      · rename_i h3; have h3' : n.val = 1 := by rw [h3]; rfl
        unfold steadyZ; rw [ite_eq_right (by omega), ite_eq_left (Or.inl h3')]; exact three (Or.inl h3')
      · rename_i h3; have h3' : n.val ≠ 1 := by scalar_tac
        split
        · rename_i h4; have h4' : n.val = 74 := by rw [h4]; rfl
          unfold steadyZ; rw [ite_eq_right (by omega), ite_eq_left (Or.inr h4')]; exact three (Or.inr h4')
        · rename_i h4; have h4' : n.val ≠ 74 := by scalar_tac
          clear three
          have md := medW_small hw (n := n.val - 2) (by omega)
          have me := medW_small hw (n := n.val + 2) (by omega)
          step as ⟨i, e0⟩
          have q0 : i.val = n.val - 2 := by omega
          step with median_spec as ⟨i1, e1⟩
          rw [q0] at e1
          step as ⟨i2, e2⟩
          have q2 : i2.val = n.val - 1 := by omega
          step with median_spec as ⟨i3, e3⟩
          rw [q2] at e3
          step as ⟨i4, e4⟩
          step as ⟨i5, e5⟩
          step with median_spec as ⟨i6, e6⟩
          step as ⟨i7, e7⟩
          step as ⟨i8, e8⟩
          step as ⟨i9, e9⟩
          have q9 : i9.val = n.val + 1 := e9
          step with median_spec as ⟨i10, e10⟩
          rw [q9] at e10
          step as ⟨i11, e11⟩
          step as ⟨i12, e12⟩
          step as ⟨i13, e13⟩
          have q13 : i13.val = n.val + 2 := e13
          step with median_spec as ⟨i14, e14⟩
          rw [q13] at e14
          step as ⟨i15, e15⟩
          step as ⟨r, hr⟩
          have hr' : r.val = (i15.val).tdiv 9 := by simpa using hr
          unfold steadyZ; rw [ite_eq_right (by omega), ite_eq_right (by omega), hr', e15, e12, e8, e5, e4, e7, e11, e1, e3, e6, e10, e14]

/-! ## The chain -/

theorem sensible_loop_spec (w : Array I64 76#usize) (n : Usize) (hn : n.val ≤ 76) (h : ∀ m < n.val, |wid w m| ≤ 100 * 2 ^ 32) :
    octaves.sensible_loop w n ⦃ (r : Bool) => r = true ↔ Sensible w ⦄ := by
  unfold octaves.sensible_loop
  have hl : w.val.length = 76 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 76 := by scalar_tac
    step as ⟨v, hv⟩
    have hv' : v.val = wid w n.val := by rw [hv, wid_get]
    split
    · rename_i hgt
      have : 100 * 2 ^ 32 < v.val := by scalar_tac
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hf
      have := hf n.val hlt'
      rw [← hv', abs_le] at this; omega
    · rename_i hle
      have hle' : v.val ≤ 100 * 2 ^ 32 := by scalar_tac
      split
      · rename_i hgt
        have : v.val < -(100 * 2 ^ 32) := by scalar_tac
        simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
        intro hf
        have := hf n.val hlt'
        rw [← hv', abs_le] at this; omega
      · rename_i hge
        have hge' : -(100 * 2 ^ 32) ≤ v.val := by scalar_tac
        step as ⟨n1, h1⟩
        have h1' : n1.val = n.val + 1 := h1
        apply sensible_loop_spec w n1 (by omega)
        intro m hm
        by_cases h2 : m < n.val
        · exact h m h2
        · have : m = n.val := by omega
          rw [this, ← hv', abs_le]; exact ⟨hge', hle'⟩
  · rename_i hge
    have : n.val = 76 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    intro m hm; exact h m (by omega)
termination_by 76 - n.val
decreasing_by omega

theorem middle_loop_spec (s : Array I64 88#usize) (low : I64) (n : Usize) (hl : |low.val| ≤ 2 ^ 39) (hn : 36 ≤ n.val ∧ n.val ≤ 48) :
    octaves.middle_loop s low n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val ∨ 48 ≤ m → ent y m = ent s m) ∧ (∀ m, n.val ≤ m → m < 48 → ent y m = (low.val * (48 - (m : ℤ))).tdiv 12) ⦄ := by
  unfold octaves.middle_loop
  split
  · rename_i hlt
    have hlt' : n.val < 48 := by scalar_tac
    have hl' := abs_le.mp hl
    step as ⟨i, hi⟩
    step as ⟨i1, h1⟩
    have h1' : i1.val = 48 - (n.val : ℤ) := by rw [h1, hi]
    have hp : |low.val * i1.val| ≤ 2 ^ 39 * 12 := by
      rw [abs_mul]; exact mul_le_mul hl (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
    have hp' := abs_le.mp hp
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    have h3' : i3.val = (low.val * (48 - (n.val : ℤ))).tdiv 12 := by rw [← h1', ← h2]; simpa using h3
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent' ha (by omega)
    apply WP.spec_mono (middle_loop_spec a low n1 hl (by omega))
    intro y ⟨g1, g2⟩
    refine ⟨fun m hm => ?_, fun m m1 m2 => ?_⟩
    · rw [g1 m (by omega), hs, ite_eq_right (by omega)]
    · by_cases h : m = n.val
      · rw [h, g1 _ (by omega), hs, ite_eq_left rfl, h3']
      · exact g2 m (by omega) m2
  · rename_i hge
    have : n.val = 48 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 h2 => by omega⟩
termination_by 48 - n.val
decreasing_by omega

theorem chain_up_loop_spec (w : Array I64 76#usize) (s : Array I64 88#usize) (n : Usize) (hw : Sensible w)
    (hn : 49 ≤ n.val ∧ n.val ≤ 88) (hs : ∀ m, 36 ≤ m → m < n.val → |ent s m| ≤ (m : ℤ) * 2 ^ 40) :
    octaves.chain_up_loop w s n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val → ent y m = ent s m) ∧ (∀ m, 36 ≤ m → m < 88 → |ent y m| ≤ (m : ℤ) * 2 ^ 40) ∧
      (∀ m, n.val ≤ m → m < 88 → ent y m = ent y (m - 12) + steadyZ w (m - 12)) ⦄ := by
  unfold octaves.chain_up_loop
  have hK := KEYS_val
  have hl : s.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    have hi' : i.val = n.val - 12 := by omega
    step as ⟨i1, h1⟩
    have h1' : i1.val = ent s (n.val - 12) := by rw [h1, ent_get, hi']
    step with steady_spec as ⟨i2, h2⟩
    rw [hi'] at h2
    have b1 := abs_le.mp (hs (n.val - 12) (by omega) (by omega))
    have b2 := steadyZ_small hw (n := n.val - 12) (by omega)
    rw [← h1'] at b1; rw [← h2] at b2
    rw [Nat.cast_sub (by omega)] at b1; push_cast at b1
    step as ⟨i3, h3⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have he := set_ent' ha (by omega)
    apply WP.spec_mono (chain_up_loop_spec w a n1 hw (by omega) (by
      intro m m1 m2
      rw [he]
      by_cases h : m = n.val
      · rw [ite_eq_left h, abs_le, h]; constructor <;> omega
      · rw [ite_eq_right h]; exact hs m m1 (by omega)))
    intro y ⟨g1, g2, g3⟩
    refine ⟨fun m hm => ?_, g2, fun m m1 m2 => ?_⟩
    · rw [g1 m (by omega), he, ite_eq_right (by omega)]
    · by_cases h : m = n.val
      · rw [h, g1 _ (by omega), g1 _ (by omega), he, he, ite_eq_left rfl, ite_eq_right (by omega), h3, h1', h2]
      · exact g3 m (by omega) m2
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 h2 => hs m h1 (by omega), fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

theorem chain_down_loop_spec (w : Array I64 76#usize) (s : Array I64 88#usize) (n : Usize) (hw : Sensible w)
    (hn : n.val ≤ 36) (hs : ∀ m, n.val ≤ m → m < 48 → |ent s m| ≤ (200 - (m : ℤ)) * 2 ^ 40) :
    octaves.chain_down_loop w s n ⦃ (y : Array I64 88#usize) =>
      (∀ m, n.val ≤ m → ent y m = ent s m) ∧ (∀ m, m < 48 → |ent y m| ≤ (200 - (m : ℤ)) * 2 ^ 40) ∧
      (∀ m, m < n.val → ent y (m + 12) = ent y m + steadyZ w m) ⦄ := by
  unfold octaves.chain_down_loop
  have hl : s.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : 0 < n.val := by scalar_tac
    step as ⟨n1, hn1, hn1x⟩
    have hn1' : n1.val = n.val - 1 := by omega
    step as ⟨i, hi⟩
    have hi' : i.val = n1.val + 12 := hi
    step as ⟨i1, h1⟩
    have h1' : i1.val = ent s (n1.val + 12) := by rw [h1, ent_get, hi']
    step with steady_spec as ⟨i2, h2⟩
    have b1 := abs_le.mp (hs (n1.val + 12) (by omega) (by omega))
    have b2 := steadyZ_small hw (n := n1.val) (by omega)
    rw [← h1'] at b1; rw [← h2] at b2
    push_cast at b1
    step as ⟨i3, h3⟩
    step as ⟨a, ha⟩
    have he := set_ent' ha (by omega)
    apply WP.spec_mono (chain_down_loop_spec w a n1 hw (by omega) (by
      intro m m1 m2
      rw [he]
      by_cases h : m = n1.val
      · rw [ite_eq_left h, abs_le, h]; constructor <;> omega
      · rw [ite_eq_right h]; exact hs m (by omega) m2))
    intro y ⟨g1, g2, g3⟩
    refine ⟨fun m hm => ?_, g2, fun m m1 => ?_⟩
    · rw [g1 m (by omega), he, ite_eq_right (by omega)]
    · by_cases h : m = n1.val
      · rw [h, g1 _ (by omega), g1 _ (by omega), he, he, ite_eq_left rfl, ite_eq_right (by omega), h3, h1', h2]; ring
      · exact g3 m (by omega)
  · rename_i hge
    have : n.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 => hs m (by omega) h1, fun m h1 => by omega⟩
termination_by n.val
decreasing_by omega

/-- First partial of key n in cents from equal temperament: what the ear lines octaves up by here. -/
def firstR (b : Array U64 88#usize) (x : ℕ → ℝ) (n : ℕ) : ℝ := x n + pOff (bA b n) 1

theorem fundamentals_loop_spec (b : Array U64 88#usize) (s x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hs : ∀ m < 88, |ent s m| ≤ 2 ^ 50) (hn : n.val ≤ 88) :
    octaves.fundamentals_loop b s x n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val → ent y m = ent x m) ∧ (∀ m, n.val ≤ m → m < 88 → |(ent s m : ℝ) - firstR b (cen y) m * 2 ^ 32| < 1.2) ⦄ := by
  unfold octaves.fundamentals_loop
  have hK := KEYS_val
  have hl : s.val.length = 88 := by simp
  have hlb : b.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    have hi' : i.val = ent s n.val := by rw [hi, ent_get]
    step as ⟨i1, h1⟩
    have h1' : i1 = b.val[n.val]! := by rw [h1, get_eq]
    have hb1 : i1.val ≤ 2 ^ 48 := by rw [h1']; exact hb _ hlt'
    step as ⟨i2, a1, a2⟩
    have a1' := abs_lt.mp a1
    have b1 := abs_le.mp (hs n.val hlt')
    rw [← hi'] at b1
    step as ⟨i3, h3⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have he := set_ent' ha (by omega)
    apply WP.spec_mono (fundamentals_loop_spec b s a n1 hb hs (by omega))
    intro y ⟨g1, g2⟩
    refine ⟨fun m hm => ?_, fun m m1 m2 => ?_⟩
    · rw [g1 m (by omega), he, ite_eq_right (by omega)]
    · by_cases h : m = n.val
      · have e : ent y m = i.val - i2.val := by rw [h, g1 _ (by omega), he, ite_eq_left rfl, h3]
        have e1 : (((1 : ℕ) : ℝ)) ^ 2 = 1 := by norm_num
        rw [e1] at a2
        unfold firstR cen bA
        rw [e, h, ← h1', ← hi']; push_cast
        have : (i.val : ℝ) - (((i.val : ℝ) - i2.val) / 2 ^ 32 + pOff (bR i1) 1) * 2 ^ 32 = i2.val - pOff (bR i1) 1 * 2 ^ 32 := by
          field_simp; ring
        rw [this]; exact a2
      · exact g2 m (by omega) m2
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

/-- What makes a curve the one with octave widths w, to within a billionth of a cent. -/
structure IsOctaves (b : Array U64 88#usize) (w : Array I64 76#usize) (x : Array I64 88#usize) : Prop where
  /-- A4's first partial is on the reference pitch. -/
  pitch : |firstR b (cen x) 48| < 1 / 10 ^ 9
  /-- The first partials from A3 to A4 are evenly spaced. -/
  even : ∀ n, 36 ≤ n → n ≤ 48 → |firstR b (cen x) n - firstR b (cen x) 36 * ((48 - (n : ℝ)) / 12)| < 1 / 10 ^ 9
  /-- Every octave is as wide, first partial to first partial, as the steadied width says. -/
  octave : ∀ n < 76, |firstR b (cen x) (n + 12) - firstR b (cen x) n - (steadyZ w n : ℝ) / 2 ^ 32| < 1 / 10 ^ 9

/-- `from_octaves`: the curve with exactly the steadied octave widths. It refuses only strings or widths out of bounds, or a curve that would
leave a key more than 1200 cents from equal temperament. -/
theorem from_octaves_spec (b : Array U64 88#usize) (w : Array I64 76#usize) :
    octaves.from_octaves b w ⦃ r => (∀ x, r = some x → Fine b ∧ Sensible w ∧ InRange x ∧ IsOctaves b w x) ∧
      (r = none → Fine b → Sensible w → ∃ x, IsOctaves b w x ∧ ¬ InRange x) ⦄ := by
  unfold octaves.from_octaves
  step as ⟨b1, h1⟩
  split
  · rename_i hb1
    have hb := h1.mp hb1
    unfold octaves.sensible
    apply WP.spec_bind (sensible_loop_spec w 0#usize (by simp) (by simp))
    intro b2 h2
    split
    · rename_i hb2
      have hw := h2.mp hb2
      step with steady_spec as ⟨i, hi⟩
      have hi' : i.val = steadyZ w 36 := by simpa using hi
      have b36 := steadyZ_small hw (n := 36) (by norm_num)
      rw [← hi'] at b36
      step as ⟨low, hlow⟩
      unfold octaves.middle
      have hlb : |low.val| ≤ 2 ^ 39 := by rw [abs_le]; constructor <;> omega
      apply WP.spec_bind (middle_loop_spec (Array.repeat 88#usize 0#i64) low 36#usize hlb (by simp))
      intro s1 ⟨m1, m2⟩
      have z : ∀ m < 88, ent (Array.repeat 88#usize 0#i64) m = 0 := by
        intro m hm
        have e : (Array.repeat 88#usize 0#i64).val = List.replicate 88 0#i64 := rfl
        unfold ent; rw [e, getElem!_pos _ _ (by simpa using hm), List.getElem_replicate]; rfl
      have k48 : ent s1 48 = 0 := by rw [m1 48 (by simp)]; exact z 48 (by norm_num)
      have k36 : ent s1 36 = low.val := by rw [m2 36 (by simp) (by norm_num)]; norm_num
      have kb : ∀ m, 36 ≤ m → m < 49 → |ent s1 m| ≤ 2 ^ 40 := by
        intro m h3 h4
        by_cases h5 : m = 48
        · rw [h5, k48]; norm_num
        · rw [m2 m (by simpa using h3) (by omega)]
          apply le_of_lt
          apply tdiv_abs_lt (by norm_num)
          rw [abs_mul]
          calc _ ≤ (2 : ℤ) ^ 39 * 12 := mul_le_mul hlb (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
            _ ≤ _ := by norm_num
      unfold octaves.chain_up
      apply WP.spec_bind (chain_up_loop_spec w s1 49#usize hw (by simp) (by
        intro m h3 h4
        have := kb m h3 (by simpa using h4)
        refine this.trans ?_; norm_num; omega))
      intro s2 ⟨u1, u2, u3⟩
      have u1' : ∀ m, m < 49 → ent s2 m = ent s1 m := fun m hm => u1 m (by simpa using hm)
      unfold octaves.chain_down
      apply WP.spec_bind (chain_down_loop_spec w s2 36#usize hw (by simp) (by
        intro m h3 h4
        rw [u1' m (by omega)]
        refine (kb m (by simpa using h3) (by omega)).trans ?_; norm_num; omega))
      intro s3 ⟨d1, d2, d3⟩
      have d1' : ∀ m, 36 ≤ m → ent s3 m = ent s2 m := fun m hm => d1 m (by simpa using hm)
      have sb : ∀ m < 88, |ent s3 m| ≤ 2 ^ 50 := by
        intro m hm
        by_cases h : m < 48
        · refine (d2 m h).trans ?_; norm_num; omega
        · rw [d1' m (by omega)]; refine (u2 m (by omega) hm).trans ?_; norm_num; omega
      have e48 : ent s3 48 = 0 := by rw [d1' 48 (by norm_num), u1' 48 (by norm_num), k48]
      have e36 : ent s3 36 = low.val := by rw [d1' 36 (by norm_num), u1' 36 (by norm_num), k36]
      have eo : ∀ n < 76, ent s3 (n + 12) = ent s3 n + steadyZ w n := by
        intro n hn
        rcases (by omega : n < 36 ∨ n = 36 ∨ 37 ≤ n) with h | h | h
        · exact d3 n (by simpa using h)
        · rw [h, e48, e36, hlow, hi']; ring
        · rw [d1' _ (by omega), d1' _ (by omega)]
          have := u3 (n + 12) (by simp; omega) (by omega)
          simpa using this
      have ee : ∀ n, 36 ≤ n → n ≤ 48 → |(ent s3 n : ℝ) - ent s3 36 * ((48 - (n : ℝ)) / 12)| < 1 := by
        intro n h3 h4
        rw [e36]
        by_cases h : n = 48
        · rw [h, e48]; norm_num
        · rw [d1' n h3, u1' n (by omega), m2 n (by simpa using h3) (by omega)]
          have t := tdiv_real (low.val * (48 - (n : ℤ))) (d := 12) (by norm_num)
          push_cast at t ⊢
          rw [← mul_div_assoc]; exact t
      unfold octaves.fundamentals
      apply WP.spec_bind (fundamentals_loop_spec b s3 _ 0#usize hb sb (by simp))
      intro x ⟨_, f2⟩
      have f2' : ∀ m < 88, |(ent s3 m : ℝ) - firstR b (cen x) m * 2 ^ 32| < 1.2 := fun m hm => f2 m (by simp) hm
      have small : ∀ v : ℝ, |v * 2 ^ 32| < 3.5 → |v| < 1 / 10 ^ 9 := by
        intro v hv
        rw [abs_mul, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)] at hv
        norm_num at hv ⊢; linarith
      have hchain : IsOctaves b w x := by
        refine ⟨?_, ?_, ?_⟩
        · apply small
          have := f2' 48 (by norm_num)
          rw [e48] at this
          rw [abs_lt] at this ⊢; push_cast at this
          constructor <;> linarith [this.1, this.2]
        · intro n h3 h4
          apply small
          have g1 := f2' n (by omega); have g2 := f2' 36 (by norm_num); have g3 := ee n h3 h4
          have nR : (36 : ℝ) ≤ n ∧ (n : ℝ) ≤ 48 := ⟨by exact_mod_cast h3, by exact_mod_cast h4⟩
          have q0 : 0 ≤ (48 - (n : ℝ)) / 12 := by apply div_nonneg <;> linarith [nR.2]
          have q1 : (48 - (n : ℝ)) / 12 ≤ 1 := by rw [div_le_one (by norm_num)]; linarith [nR.1]
          have g4 : |((ent s3 36 : ℝ) - firstR b (cen x) 36 * 2 ^ 32) * ((48 - (n : ℝ)) / 12)| ≤ 1.2 := by
            rw [abs_mul, abs_of_nonneg q0]; nlinarith [abs_nonneg ((ent s3 36 : ℝ) - firstR b (cen x) 36 * 2 ^ 32)]
          have e : (firstR b (cen x) n - firstR b (cen x) 36 * ((48 - (n : ℝ)) / 12)) * 2 ^ 32 =
            -((ent s3 n : ℝ) - firstR b (cen x) n * 2 ^ 32) + ((ent s3 n : ℝ) - ent s3 36 * ((48 - (n : ℝ)) / 12))
              + ((ent s3 36 : ℝ) - firstR b (cen x) 36 * 2 ^ 32) * ((48 - (n : ℝ)) / 12) := by ring
          rw [e]; rw [abs_lt] at g1 g3 ⊢; rw [abs_le] at g4
          constructor <;> linarith [g1.1, g1.2, g3.1, g3.2, g4.1, g4.2]
        · intro n hn
          apply small
          have g1 := f2' (n + 12) (by omega); have g2 := f2' n (by omega)
          have g3 : (ent s3 (n + 12) : ℝ) = ent s3 n + steadyZ w n := by exact_mod_cast eo n hn
          have e : (firstR b (cen x) (n + 12) - firstR b (cen x) n - (steadyZ w n : ℝ) / 2 ^ 32) * 2 ^ 32 =
            -((ent s3 (n + 12) : ℝ) - firstR b (cen x) (n + 12) * 2 ^ 32) + ((ent s3 n : ℝ) - firstR b (cen x) n * 2 ^ 32) := by
            rw [g3]; field_simp; ring
          rw [e]; rw [abs_lt] at g1 g2 ⊢
          constructor <;> linarith [g1.1, g1.2, g2.1, g2.2]
      step as ⟨b3, h3⟩
      split
      · rename_i hb3
        simp only [WP.spec_ok]
        refine ⟨fun y hy => ?_, fun h => absurd h (by simp)⟩
        rw [Option.some.injEq] at hy; rw [← hy]
        exact ⟨hb, hw, h3.mp hb3, hchain⟩
      · rename_i hb3
        simp only [WP.spec_ok]
        exact ⟨by simp, fun _ _ _ => ⟨x, hchain, fun h => hb3 (h3.mpr h)⟩⟩
    · rename_i hb2
      simp only [WP.spec_ok]
      exact ⟨by simp, fun _ _ h => absurd (h2.mpr h) hb2⟩
  · rename_i hb1
    simp only [WP.spec_ok]
    exact ⟨by simp, fun _ h => absurd (h1.mpr h) hb1⟩

end

end Tuning
