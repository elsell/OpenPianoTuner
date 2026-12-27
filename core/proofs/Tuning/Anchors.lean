import Tuning.Width
import Tuning.Span

/-! # Six A's
The A's are set by the patent's rules from their own partials as heard; the keys between lie along steps from one A to the next. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000
set_option linter.unusedSimpArgs false

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-! ## What was heard -/

/-- How far partial k of the a-th A (0 is A0, 6 is A6) was heard above k times its first partial, in 2^-32 cents. -/
def lad (l : Array (Array I64 9#usize) 7#usize) (a k : ℕ) : ℤ := (((l.val[a]!).val)[k]!).val

/-- What the code accepts: nothing heard more than 1200 cents away. -/
def SmallLadders (l : Array (Array I64 9#usize) 7#usize) : Prop := ∀ a < 7, ∀ k < 9, |lad l a k| ≤ 1200 * 2 ^ 32

theorem lad_get (l : Array (Array I64 9#usize) 7#usize) (a k : ℕ) (ha : a < l.val.length) (hk : k < ((l.val[a]).val).length) :
    (((l.val[a]).val)[k]).val = lad l a k := by unfold lad; rw [get_eq ha, get_eq hk]

theorem tdiv_near (a : ℤ) {d : ℤ} (hd : 0 < d) : a - d < d * a.tdiv d ∧ d * a.tdiv d < a + d := by
  have h := tdiv_real a hd
  have hdR : (0 : ℝ) < d := by exact_mod_cast hd
  rw [abs_lt] at h
  have h1 : (a : ℝ) - d < d * a.tdiv d := by
    have := mul_lt_mul_of_pos_left h.1 hdR
    have e : (d : ℝ) * ((a.tdiv d : ℤ) - (a : ℝ) / d) = d * a.tdiv d - a := by field_simp
    rw [e] at this; linarith
  have h2 : (d : ℝ) * a.tdiv d < a + d := by
    have := mul_lt_mul_of_pos_left h.2 hdR
    have e : (d : ℝ) * ((a.tdiv d : ℤ) - (a : ℝ) / d) = d * a.tdiv d - a := by field_simp
    rw [e] at this; linarith
  exact ⟨by exact_mod_cast h1, by exact_mod_cast h2⟩

theorem small_row_loop_spec (r : Array I64 9#usize) (k : Usize) (hk : k.val ≤ 9) (h : ∀ m < k.val, |(r.val[m]!).val| ≤ 1200 * 2 ^ 32) :
    anchors.small_row_loop r k ⦃ (z : Bool) => z = true ↔ ∀ m < 9, |(r.val[m]!).val| ≤ 1200 * 2 ^ 32 ⦄ := by
  unfold anchors.small_row_loop
  have hM := MAX_OFF_val
  have hl : r.val.length = 9 := by simp
  split
  · rename_i hlt
    have hlt' : k.val < 9 := by scalar_tac
    step as ⟨v, hv⟩
    have hv' : v.val = (r.val[k.val]!).val := by rw [hv, get_eq]
    split
    · rename_i hgt
      have : 1200 * 2 ^ 32 < v.val := by scalar_tac
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hf
      have := hf k.val hlt'
      rw [← hv', abs_le] at this; omega
    · rename_i hle
      have hle' : v.val ≤ 1200 * 2 ^ 32 := by scalar_tac
      step as ⟨m, hm⟩
      split
      · rename_i hgt
        have : v.val < -(1200 * 2 ^ 32) := by scalar_tac
        simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
        intro hf
        have := hf k.val hlt'
        rw [← hv', abs_le] at this; omega
      · rename_i hge
        have hge' : -(1200 * 2 ^ 32) ≤ v.val := by scalar_tac
        step as ⟨k1, h1⟩
        have h1' : k1.val = k.val + 1 := h1
        apply small_row_loop_spec r k1 (by omega)
        intro m hm
        by_cases h2 : m < k.val
        · exact h m h2
        · have : m = k.val := by omega
          rw [this, ← hv', abs_le]; exact ⟨hge', hle'⟩
  · rename_i hge
    have : k.val = 9 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    intro m hm; exact h m (by omega)
termination_by 9 - k.val
decreasing_by omega

theorem small_loop_spec (l : Array (Array I64 9#usize) 7#usize) (a : Usize) (ha : a.val ≤ 7) (h : ∀ m < a.val, ∀ k < 9, |lad l m k| ≤ 1200 * 2 ^ 32) :
    anchors.small_loop l a ⦃ (z : Bool) => z = true ↔ SmallLadders l ⦄ := by
  unfold anchors.small_loop
  have hl : l.val.length = 7 := by simp
  split
  · rename_i hlt
    have hlt' : a.val < 7 := by scalar_tac
    step as ⟨r, hr⟩
    have hr' : r = l.val[a.val]! := by rw [hr, get_eq]
    unfold anchors.small_row
    apply WP.spec_bind (small_row_loop_spec r 0#usize (by simp) (by simp))
    intro z hz
    split
    · rename_i hz1
      have q := hz.mp hz1
      step as ⟨a2, h2⟩
      have h2' : a2.val = a.val + 1 := h2
      apply small_loop_spec l a2 (by omega)
      intro m hm k hk
      by_cases h3 : m < a.val
      · exact h m h3 k hk
      · have : m = a.val := by omega
        rw [this]; unfold lad; rw [← hr']; exact q k hk
    · rename_i hz1
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hf; apply hz1; apply hz.mpr
      intro k hk
      have := hf a.val hlt' k hk
      unfold lad at this; rw [← hr'] at this; exact this
  · rename_i hge
    have : a.val = 7 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    intro m hm; exact h m (by omega)
termination_by 7 - a.val
decreasing_by omega

/-! ## The A's -/

/-- First partial of the a-th A, in 2^-32 cents from equal temperament. -/
def anc (k : anchors.Anchors) (a : ℕ) : ℤ := (k.s.val[a]!).val

theorem over_spec (p : I64) : (if p > 0#i64 then ok p else ok 0#i64) ⦃ (r : I64) => (0 < p.val ∧ r.val = p.val) ∨ (p.val ≤ 0 ∧ r.val = 0) ⦄ := by
  split
  · rename_i h; have : 0 < p.val := by scalar_tac
    simp only [WP.spec_ok]; exact Or.inl ⟨this, by trivial⟩
  · rename_i h; have : p.val ≤ 0 := by scalar_tac
    simp only [WP.spec_ok]; exact Or.inr ⟨this, by simp⟩

/-- Set aside: a fact the arithmetic checks need not look at. -/
def Kept (p : Prop) : Prop := p

/-- The rules in whole units; `IsAnchors` below says them in cents. -/
structure AnchorsZ (l : Array (Array I64 9#usize) 7#usize) (k : anchors.Anchors) (o : ℤ) : Prop where
  s4 : anc k 4 = 0
  o0 : 0 ≤ o
  s3 : 3 * (lad l 4 2 - 2834678415 - lad l 3 4) + o - 3 ≤ 3 * anc k 3 ∧ 3 * anc k 3 ≤ 3 * (lad l 4 2 - 2834678415 - lad l 3 4) + o + 3
  s2 : anc k 2 = lad l 4 2 - 2834678415 - lad l 3 4 + lad l 3 3 - 2 ^ 32 - lad l 2 6 + o
  slow : -(anc k 2 + lad l 2 4) ≤ 4 * 2 ^ 32
  o1 : o = 0 ∨ -(anc k 2 + lad l 2 4) = 4 * 2 ^ 32
  a2 : k.a2.val = anc k 2 + lad l 2 4
  up23 : k.up23.val = anc k 3 + lad l 3 4 - k.a2.val
  up34 : k.up34.val = lad l 4 4 - (anc k 3 + lad l 3 4)
  s5 : |3 * anc k 5 - (lad l 4 4 - lad l 5 2 + (lad l 4 2 + (lad l 4 2 - anc k 3 - lad l 3 4)) + (anc k 3 + lad l 3 4 + 1288490188))| ≤ 3
  s6 : |2 * anc k 6 - (anc k 5 + lad l 5 2 + (lad l 4 2 - anc k 3 - lad l 3 4) + lad l 4 4)| ≤ 2
  a1 : |3 * k.a1.val - (anc k 2 + lad l 2 3 - 3 * (anc k 3 + lad l 3 3 - anc k 2 - lad l 2 6) + (anc k 2 + lad l 2 4 - (lad l 1 8 - lad l 1 6))
    + (anc k 3 + lad l 1 6 - lad l 1 4) + (anc k 2 + lad l 2 4))| ≤ 3
  s1 : anc k 1 = k.a1.val - lad l 1 6
  up12 : k.up12.val = anc k 2 + lad l 2 6 - k.a1.val
  a0 : |3 * (anc k 0 + lad l 0 8) - (anc k 1 + lad l 1 4 - (anc k 3 + lad l 3 3 - anc k 2 - lad l 2 6) + (anc k 2 + lad l 2 2 + (anc k 2 + lad l 2 4))
    + (anc k 3 + (anc k 2 + lad l 2 4)))| ≤ 3
  a1e : k.a1e.val = anc k 1 + lad l 1 8
  down10 : k.down10.val = anc k 0 + lad l 0 8 - k.a1e.val
  size : ∀ a < 7, |anc k a| ≤ 2 ^ 46
  sizes : |k.a2.val| ≤ 2 ^ 46 ∧ |k.up23.val| ≤ 2 ^ 46 ∧ |k.up34.val| ≤ 2 ^ 46 ∧ |k.a2.val + k.up23.val| ≤ 2 ^ 46 ∧ |k.a1.val| ≤ 2 ^ 46 ∧
    |k.up12.val| ≤ 2 ^ 46 ∧ |k.a1e.val| ≤ 2 ^ 46 ∧ |k.down10.val| ≤ 2 ^ 46 ∧ |anc k 5 + lad l 5 2 - lad l 4 2| ≤ 2 ^ 46 ∧
    |anc k 6 - anc k 5| ≤ 2 ^ 46 ∧ |anc k 5 + lad l 5 4 - anc k 6| ≤ 2 ^ 46

set_option maxHeartbeats 1000000 in
theorem anchors_exact (l : Array (Array I64 9#usize) 7#usize) (hl : SmallLadders l) :
    anchors.anchors l ⦃ k => ∃ o, AnchorsZ l k o ⦄ := by
  unfold anchors.anchors
  have hC := CENT_val
  have b42 := abs_le.mp (hl 4 (by norm_num) 2 (by norm_num))
  have b34 := abs_le.mp (hl 3 (by norm_num) 4 (by norm_num))
  have b33 := abs_le.mp (hl 3 (by norm_num) 3 (by norm_num))
  have b26 := abs_le.mp (hl 2 (by norm_num) 6 (by norm_num))
  have b24 := abs_le.mp (hl 2 (by norm_num) 4 (by norm_num))
  have b44 := abs_le.mp (hl 4 (by norm_num) 4 (by norm_num))
  have b52 := abs_le.mp (hl 5 (by norm_num) 2 (by norm_num))
  have b54 := abs_le.mp (hl 5 (by norm_num) 4 (by norm_num))
  have b23 := abs_le.mp (hl 2 (by norm_num) 3 (by norm_num))
  have b18 := abs_le.mp (hl 1 (by norm_num) 8 (by norm_num))
  have b16 := abs_le.mp (hl 1 (by norm_num) 6 (by norm_num))
  have b14 := abs_le.mp (hl 1 (by norm_num) 4 (by norm_num))
  have b22 := abs_le.mp (hl 2 (by norm_num) 2 (by norm_num))
  have b08 := abs_le.mp (hl 0 (by norm_num) 8 (by norm_num))
  clear hl
  step as ⟨i, x_i⟩
  have e_i : i.val = 283467841536 := by rw [x_i, hC]; try ring
  clear x_i
  step as ⟨t, x_t⟩
  have e_t : t.val = 2834678415 := by
    rw [(by simpa using x_t : t.val = (i.val).tdiv 100), e_i]; rfl
  clear x_t
  clear e_i
  step as ⟨a, r_a⟩
  step as ⟨i1, x_i1⟩
  have e_i1 : i1.val = lad l 4 2 := by rw [x_i1, r_a]; exact lad_get l 4 2 (by simp) (by simp)
  clear x_i1
  step as ⟨i2, x_i2⟩
  have e_i2 : i2.val = lad l 4 2 - 2834678415 := by rw [x_i2, e_i1, e_t]; try ring
  clear x_i2
  clear e_t e_i1
  step as ⟨a1, r_a1⟩
  step as ⟨i3, x_i3⟩
  have e_i3 : i3.val = lad l 3 4 := by rw [x_i3, r_a1]; exact lad_get l 3 4 (by simp) (by simp)
  clear x_i3
  step as ⟨s3, x_s3⟩
  have e_s3 : s3.val = lad l 4 2 - 2834678415 - lad l 3 4 := by rw [x_s3, e_i2, e_i3]; try ring
  clear x_s3
  clear e_i2 e_i3
  step as ⟨i4, x_i4⟩
  have e_i4 : i4.val = lad l 3 3 := by rw [x_i4, r_a1]; exact lad_get l 3 3 (by simp) (by simp)
  clear x_i4
  step as ⟨i5, x_i5⟩
  have e_i5 : i5.val = lad l 4 2 - 2834678415 - lad l 3 4 + lad l 3 3 := by rw [x_i5, e_s3, e_i4]; try ring
  clear x_i5
  clear e_i4
  step as ⟨i6, x_i6⟩
  have e_i6 : i6.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 := by rw [x_i6, e_i5, hC]; try ring
  clear x_i6
  clear e_i5
  step as ⟨a2, r_a2⟩
  step as ⟨i7, x_i7⟩
  have e_i7 : i7.val = lad l 2 6 := by rw [x_i7, r_a2]; exact lad_get l 2 6 (by simp) (by simp)
  clear x_i7
  step as ⟨s2, x_s2⟩
  have e_s2 : s2.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 := by rw [x_s2, e_i6, e_i7]; try ring
  clear x_s2
  clear e_i6 e_i7
  step as ⟨i8, x_i8⟩
  have e_i8 : i8.val = lad l 2 4 := by rw [x_i8, r_a2]; exact lad_get l 2 4 (by simp) (by simp)
  clear x_i8
  step as ⟨i9, x_i9⟩
  have e_i9 : i9.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + lad l 2 4 := by rw [x_i9, e_s2, e_i8]; try ring
  clear x_i9
  clear e_i8
  step as ⟨i10, x_i10⟩
  have e_i10 : i10.val = -lad l 4 2 + 7129645711 + lad l 3 4 - lad l 3 3 + lad l 2 6 - lad l 2 4 := by rw [x_i10, e_i9]; try ring
  clear x_i10
  clear e_i9
  step as ⟨i11, x_i11⟩
  have e_i11 : i11.val = 17179869184 := by rw [x_i11, hC]; try ring
  clear x_i11
  step as ⟨past, x_past⟩
  have e_past : past.val = -lad l 4 2 - 10050223473 + lad l 3 4 - lad l 3 3 + lad l 2 6 - lad l 2 4 := by rw [x_past, e_i10, e_i11]; try ring
  clear x_past
  clear e_i10 e_i11
  apply WP.spec_bind (over_spec past)
  intro ov q
  have D : Kept ((ov.val = 0 ∧ -lad l 4 2 - 10050223473 + lad l 3 4 - lad l 3 3 + lad l 2 6 - lad l 2 4 ≤ 0) ∨ ov.val = -lad l 4 2 - 10050223473 + lad l 3 4 - lad l 3 3 + lad l 2 6 - lad l 2 4) := by rw [Kept]; rw [e_past] at q; omega
  have b_ov : 0 ≤ ov.val ∧ ov.val ≤ 2 ^ 45 := by rw [e_past] at q; omega
  clear q
  have e_ov : ov.val = ov.val := rfl
  clear e_past
  step as ⟨s21, x_s21⟩
  have e_s21 : s21.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val := by rw [x_s21, e_s2]; try ring
  clear x_s21
  clear e_s2
  step as ⟨i12, x_i12⟩
  have q := tdiv_near (ov.val) (d := 3) (by norm_num)
  rw [← (by simpa using x_i12 : i12.val = (ov.val).tdiv 3), e_ov] at q
  clear x_i12
  have b_i12 : 0 ≤ i12.val ∧ i12.val ≤ 2 ^ 45 := by omega
  have F12 : Kept (ov.val - 3 < 3 * i12.val ∧ 3 * i12.val < ov.val + 3) := by rw [Kept]; exact q
  clear q
  have e_i12 : i12.val = i12.val := rfl
  clear e_ov
  step as ⟨s31, x_s31⟩
  have e_s31 : s31.val = lad l 4 2 - 2834678415 - lad l 3 4 + i12.val := by rw [x_s31, e_s3]; try ring
  clear x_s31
  clear e_s3 e_i12
  step as ⟨i13, x_i13⟩
  have e_i13 : i13.val = lad l 4 2 := by rw [x_i13, r_a]; exact lad_get l 4 2 (by simp) (by simp)
  clear x_i13
  step as ⟨i14, x_i14⟩
  have e_i14 : i14.val = lad l 3 4 := by rw [x_i14, r_a1]; exact lad_get l 3 4 (by simp) (by simp)
  clear x_i14
  step as ⟨i15, x_i15⟩
  have e_i15 : i15.val = lad l 4 2 - 2834678415 + i12.val := by rw [x_i15, e_s31, e_i14]; try ring
  clear x_i15
  clear e_i14
  step as ⟨ta, x_ta⟩
  have e_ta : ta.val = 2834678415 - i12.val := by rw [x_ta, e_i13, e_i15]; try ring
  clear x_ta
  clear e_i13 e_i15
  step as ⟨i16, x_i16⟩
  have e_i16 : i16.val = lad l 3 3 := by rw [x_i16, r_a1]; exact lad_get l 3 3 (by simp) (by simp)
  clear x_i16
  step as ⟨i17, x_i17⟩
  have e_i17 : i17.val = lad l 4 2 - 2834678415 - lad l 3 4 + i12.val + lad l 3 3 := by rw [x_i17, e_s31, e_i16]; try ring
  clear x_i17
  clear e_i16
  step as ⟨i18, x_i18⟩
  have e_i18 : i18.val = lad l 2 6 := by rw [x_i18, r_a2]; exact lad_get l 2 6 (by simp) (by simp)
  clear x_i18
  step as ⟨i19, x_i19⟩
  have e_i19 : i19.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 + ov.val := by rw [x_i19, e_s21, e_i18]; try ring
  clear x_i19
  clear e_i18
  step as ⟨ba, x_ba⟩
  have e_ba : ba.val = 4294967296 + i12.val - ov.val := by rw [x_ba, e_i17, e_i19]; try ring
  clear x_ba
  clear e_i17 e_i19
  step as ⟨i20, x_i20⟩
  have e_i20 : i20.val = lad l 2 4 := by rw [x_i20, r_a2]; exact lad_get l 2 4 (by simp) (by simp)
  clear x_i20
  step as ⟨i21, x_i21⟩
  have e_i21 : i21.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 := by rw [x_i21, e_s21, e_i20]; try ring
  clear x_i21
  clear e_i20
  step as ⟨da, x_da⟩
  have e_da : da.val = -lad l 4 2 + 7129645711 + lad l 3 4 - lad l 3 3 + lad l 2 6 - ov.val - lad l 2 4 := by rw [x_da, e_i21]; try ring
  clear x_da
  clear e_i21
  step as ⟨i22, x_i22⟩
  have e_i22 : i22.val = lad l 2 4 := by rw [x_i22, r_a2]; exact lad_get l 2 4 (by simp) (by simp)
  clear x_i22
  step as ⟨a21, x_a21⟩
  have e_a21 : a21.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 := by rw [x_a21, e_s21, e_i22]; try ring
  clear x_a21
  clear e_i22
  step as ⟨i23, x_i23⟩
  have e_i23 : i23.val = lad l 3 4 := by rw [x_i23, r_a1]; exact lad_get l 3 4 (by simp) (by simp)
  clear x_i23
  step as ⟨i24, x_i24⟩
  have e_i24 : i24.val = lad l 4 2 - 2834678415 + i12.val := by rw [x_i24, e_s31, e_i23]; try ring
  clear x_i24
  clear e_i23
  step as ⟨up23, x_up23⟩
  have e_up23 : up23.val = 4294967296 + lad l 3 4 + i12.val - lad l 3 3 + lad l 2 6 - ov.val - lad l 2 4 := by rw [x_up23, e_i24, e_a21]; try ring
  clear x_up23
  clear e_i24
  step as ⟨i25, x_i25⟩
  have e_i25 : i25.val = lad l 4 4 := by rw [x_i25, r_a]; exact lad_get l 4 4 (by simp) (by simp)
  clear x_i25
  step as ⟨i26, x_i26⟩
  have e_i26 : i26.val = lad l 3 4 := by rw [x_i26, r_a1]; exact lad_get l 3 4 (by simp) (by simp)
  clear x_i26
  step as ⟨i27, x_i27⟩
  have e_i27 : i27.val = lad l 4 2 - 2834678415 + i12.val := by rw [x_i27, e_s31, e_i26]; try ring
  clear x_i27
  clear e_i26
  step as ⟨up34, x_up34⟩
  have e_up34 : up34.val = lad l 4 4 - lad l 4 2 + 2834678415 - i12.val := by rw [x_up34, e_i25, e_i27]; try ring
  clear x_up34
  clear e_i25 e_i27
  step as ⟨i28, x_i28⟩
  have e_i28 : i28.val = lad l 4 4 := by rw [x_i28, r_a]; exact lad_get l 4 4 (by simp) (by simp)
  clear x_i28
  step as ⟨a3, r_a3⟩
  step as ⟨i29, x_i29⟩
  have e_i29 : i29.val = lad l 5 2 := by rw [x_i29, r_a3]; exact lad_get l 5 2 (by simp) (by simp)
  clear x_i29
  step as ⟨i30, x_i30⟩
  have e_i30 : i30.val = lad l 4 4 - lad l 5 2 := by rw [x_i30, e_i28, e_i29]; try ring
  clear x_i30
  clear e_i28 e_i29
  step as ⟨i31, x_i31⟩
  have e_i31 : i31.val = lad l 4 2 := by rw [x_i31, r_a]; exact lad_get l 4 2 (by simp) (by simp)
  clear x_i31
  step as ⟨i32, x_i32⟩
  have e_i32 : i32.val = lad l 4 2 + 2834678415 - i12.val := by rw [x_i32, e_i31, e_ta]; try ring
  clear x_i32
  clear e_i31
  step as ⟨i33, x_i33⟩
  have e_i33 : i33.val = lad l 4 4 - lad l 5 2 + lad l 4 2 + 2834678415 - i12.val := by rw [x_i33, e_i30, e_i32]; try ring
  clear x_i33
  clear e_i30 e_i32
  step as ⟨i34, x_i34⟩
  have e_i34 : i34.val = lad l 3 4 := by rw [x_i34, r_a1]; exact lad_get l 3 4 (by simp) (by simp)
  clear x_i34
  step as ⟨i35, x_i35⟩
  have e_i35 : i35.val = lad l 4 2 - 2834678415 + i12.val := by rw [x_i35, e_s31, e_i34]; try ring
  clear x_i35
  clear e_i34
  step as ⟨i36, x_i36⟩
  have e_i36 : i36.val = 12884901888 := by rw [x_i36, hC]; try ring
  clear x_i36
  step as ⟨i37, x_i37⟩
  have e_i37 : i37.val = 1288490188 := by
    rw [(by simpa using x_i37 : i37.val = (i36.val).tdiv 10), e_i36]; rfl
  clear x_i37
  clear e_i36
  step as ⟨i38, x_i38⟩
  have e_i38 : i38.val = lad l 4 2 - 1546188227 + i12.val := by rw [x_i38, e_i35, e_i37]; try ring
  clear x_i38
  clear e_i35 e_i37
  step as ⟨i39, x_i39⟩
  have e_i39 : i39.val = lad l 4 4 - lad l 5 2 + 2 * lad l 4 2 + 1288490188 := by rw [x_i39, e_i33, e_i38]; try ring
  clear x_i39
  clear e_i33 e_i38
  step as ⟨s5, x_s5⟩
  have q := tdiv_near (i39.val) (d := 3) (by norm_num)
  rw [← (by simpa using x_s5 : s5.val = (i39.val).tdiv 3), e_i39] at q
  clear x_s5
  have b_s5 : -(2 ^ 46) ≤ s5.val ∧ s5.val ≤ 2 ^ 46 := by omega
  have G5 : Kept (lad l 4 4 - lad l 5 2 + 2 * lad l 4 2 + 1288490188 - 3 < 3 * s5.val ∧ 3 * s5.val < lad l 4 4 - lad l 5 2 + 2 * lad l 4 2 + 1288490188 + 3) := by rw [Kept]; exact q
  clear q
  have e_s5 : s5.val = s5.val := rfl
  clear e_i39
  step as ⟨i40, x_i40⟩
  have e_i40 : i40.val = lad l 5 2 := by rw [x_i40, r_a3]; exact lad_get l 5 2 (by simp) (by simp)
  clear x_i40
  step as ⟨i41, x_i41⟩
  have e_i41 : i41.val = s5.val + lad l 5 2 := by rw [x_i41, e_i40]; try ring
  clear x_i41
  clear e_i40
  step as ⟨i42, x_i42⟩
  have e_i42 : i42.val = s5.val + lad l 5 2 + 2834678415 - i12.val := by rw [x_i42, e_i41, e_ta]; try ring
  clear x_i42
  clear e_ta e_i41
  step as ⟨i43, x_i43⟩
  have e_i43 : i43.val = lad l 4 4 := by rw [x_i43, r_a]; exact lad_get l 4 4 (by simp) (by simp)
  clear x_i43
  step as ⟨i44, x_i44⟩
  have e_i44 : i44.val = s5.val + lad l 5 2 + 2834678415 - i12.val + lad l 4 4 := by rw [x_i44, e_i42, e_i43]; try ring
  clear x_i44
  clear e_i42 e_i43
  step as ⟨s6, x_s6⟩
  have q := tdiv_near (i44.val) (d := 2) (by norm_num)
  rw [← (by simpa using x_s6 : s6.val = (i44.val).tdiv 2), e_i44] at q
  clear x_s6
  have b_s6 : -(2 ^ 46) ≤ s6.val ∧ s6.val ≤ 2 ^ 46 := by omega
  have G6 : Kept (s5.val + lad l 5 2 + 2834678415 - i12.val + lad l 4 4 - 2 < 2 * s6.val ∧ 2 * s6.val < s5.val + lad l 5 2 + 2834678415 - i12.val + lad l 4 4 + 2) := by rw [Kept]; exact q
  clear q
  have e_s6 : s6.val = s6.val := rfl
  clear e_i44
  step as ⟨i45, x_i45⟩
  have e_i45 : i45.val = lad l 2 3 := by rw [x_i45, r_a2]; exact lad_get l 2 3 (by simp) (by simp)
  clear x_i45
  step as ⟨i46, x_i46⟩
  have e_i46 : i46.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 3 := by rw [x_i46, e_s21, e_i45]; try ring
  clear x_i46
  clear e_i45
  step as ⟨i47, x_i47⟩
  have e_i47 : i47.val = 12884901888 + 3 * i12.val - 3 * ov.val := by rw [x_i47, e_ba]; try ring
  clear x_i47
  step as ⟨i48, x_i48⟩
  have e_i48 : i48.val = lad l 4 2 - 20014547599 - lad l 3 4 + lad l 3 3 - lad l 2 6 + 4 * ov.val + lad l 2 3 - 3 * i12.val := by rw [x_i48, e_i46, e_i47]; try ring
  clear x_i48
  clear e_i46 e_i47
  step as ⟨i49, x_i49⟩
  have e_i49 : i49.val = lad l 2 4 := by rw [x_i49, r_a2]; exact lad_get l 2 4 (by simp) (by simp)
  clear x_i49
  step as ⟨i50, x_i50⟩
  have e_i50 : i50.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 := by rw [x_i50, e_s21, e_i49]; try ring
  clear x_i50
  clear e_i49
  step as ⟨a4, r_a4⟩
  step as ⟨i51, x_i51⟩
  have e_i51 : i51.val = lad l 1 8 := by rw [x_i51, r_a4]; exact lad_get l 1 8 (by simp) (by simp)
  clear x_i51
  step as ⟨i52, x_i52⟩
  have e_i52 : i52.val = lad l 1 6 := by rw [x_i52, r_a4]; exact lad_get l 1 6 (by simp) (by simp)
  clear x_i52
  step as ⟨i53, x_i53⟩
  have e_i53 : i53.val = lad l 1 8 - lad l 1 6 := by rw [x_i53, e_i51, e_i52]; try ring
  clear x_i53
  clear e_i51 e_i52
  step as ⟨i54, x_i54⟩
  have e_i54 : i54.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 - lad l 1 8 + lad l 1 6 := by rw [x_i54, e_i50, e_i53]; try ring
  clear x_i54
  clear e_i50 e_i53
  step as ⟨i55, x_i55⟩
  have e_i55 : i55.val = 2 * lad l 4 2 - 27144193310 - 2 * lad l 3 4 + 2 * lad l 3 3 - 2 * lad l 2 6 + 5 * ov.val + lad l 2 3 - 3 * i12.val + lad l 2 4 - lad l 1 8 + lad l 1 6 := by rw [x_i55, e_i48, e_i54]; try ring
  clear x_i55
  clear e_i48 e_i54
  step as ⟨i56, x_i56⟩
  have e_i56 : i56.val = lad l 1 6 := by rw [x_i56, r_a4]; exact lad_get l 1 6 (by simp) (by simp)
  clear x_i56
  step as ⟨i57, x_i57⟩
  have e_i57 : i57.val = lad l 4 2 - 2834678415 - lad l 3 4 + i12.val + lad l 1 6 := by rw [x_i57, e_s31, e_i56]; try ring
  clear x_i57
  clear e_i56
  step as ⟨i58, x_i58⟩
  have e_i58 : i58.val = lad l 1 4 := by rw [x_i58, r_a4]; exact lad_get l 1 4 (by simp) (by simp)
  clear x_i58
  step as ⟨i59, x_i59⟩
  have e_i59 : i59.val = lad l 4 2 - 2834678415 - lad l 3 4 + i12.val + lad l 1 6 - lad l 1 4 := by rw [x_i59, e_i57, e_i58]; try ring
  clear x_i59
  clear e_i57 e_i58
  step as ⟨i60, x_i60⟩
  have e_i60 : i60.val = 3 * lad l 4 2 - 29978871725 - 3 * lad l 3 4 + 2 * lad l 3 3 - 2 * lad l 2 6 + 5 * ov.val + lad l 2 3 - 2 * i12.val + lad l 2 4 - lad l 1 8 + 2 * lad l 1 6 - lad l 1 4 := by rw [x_i60, e_i55, e_i59]; try ring
  clear x_i60
  clear e_i55 e_i59
  step as ⟨i61, x_i61⟩
  have e_i61 : i61.val = 4 * lad l 4 2 - 37108517436 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 6 * ov.val + lad l 2 3 - 2 * i12.val + 2 * lad l 2 4 - lad l 1 8 + 2 * lad l 1 6 - lad l 1 4 := by rw [x_i61, e_i60, e_da]; try ring
  clear x_i61
  clear e_i60
  step as ⟨a11, x_a11⟩
  have q := tdiv_near (i61.val) (d := 3) (by norm_num)
  rw [← (by simpa using x_a11 : a11.val = (i61.val).tdiv 3), e_i61] at q
  clear x_a11
  have b_a11 : -(2 ^ 46) ≤ a11.val ∧ a11.val ≤ 2 ^ 46 := by rw [Kept] at D F12; omega
  have G11 : Kept (4 * lad l 4 2 - 37108517436 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 6 * ov.val + lad l 2 3 - 2 * i12.val + 2 * lad l 2 4 - lad l 1 8 + 2 * lad l 1 6 - lad l 1 4 - 3 < 3 * a11.val ∧ 3 * a11.val < 4 * lad l 4 2 - 37108517436 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 6 * ov.val + lad l 2 3 - 2 * i12.val + 2 * lad l 2 4 - lad l 1 8 + 2 * lad l 1 6 - lad l 1 4 + 3) := by rw [Kept]; exact q
  clear q
  have e_a11 : a11.val = a11.val := rfl
  clear e_i61
  step as ⟨i62, x_i62⟩
  have e_i62 : i62.val = lad l 1 6 := by rw [x_i62, r_a4]; exact lad_get l 1 6 (by simp) (by simp)
  clear x_i62
  step as ⟨s1, x_s1⟩
  have e_s1 : s1.val = a11.val - lad l 1 6 := by rw [x_s1, e_i62]; try ring
  clear x_s1
  clear e_i62
  step as ⟨i63, x_i63⟩
  have e_i63 : i63.val = lad l 2 6 := by rw [x_i63, r_a2]; exact lad_get l 2 6 (by simp) (by simp)
  clear x_i63
  step as ⟨i64, x_i64⟩
  have e_i64 : i64.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 + ov.val := by rw [x_i64, e_s21, e_i63]; try ring
  clear x_i64
  clear e_i63
  step as ⟨up12, x_up12⟩
  have e_up12 : up12.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 + ov.val - a11.val := by rw [x_up12, e_i64]; try ring
  clear x_up12
  step as ⟨i65, x_i65⟩
  have e_i65 : i65.val = lad l 1 4 := by rw [x_i65, r_a4]; exact lad_get l 1 4 (by simp) (by simp)
  clear x_i65
  step as ⟨i66, x_i66⟩
  have e_i66 : i66.val = a11.val - lad l 1 6 + lad l 1 4 := by rw [x_i66, e_s1, e_i65]; try ring
  clear x_i66
  clear e_i65
  step as ⟨i67, x_i67⟩
  have e_i67 : i67.val = a11.val - lad l 1 6 + lad l 1 4 - 4294967296 - i12.val + ov.val := by rw [x_i67, e_i66, e_ba]; try ring
  clear x_i67
  clear e_ba e_i66
  step as ⟨i68, x_i68⟩
  have e_i68 : i68.val = lad l 2 2 := by rw [x_i68, r_a2]; exact lad_get l 2 2 (by simp) (by simp)
  clear x_i68
  step as ⟨i69, x_i69⟩
  have e_i69 : i69.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 2 := by rw [x_i69, e_s21, e_i68]; try ring
  clear x_i69
  clear e_i68
  step as ⟨i70, x_i70⟩
  have e_i70 : i70.val = 2 * lad l 4 2 - 14259291422 - 2 * lad l 3 4 + 2 * lad l 3 3 - 2 * lad l 2 6 + 2 * ov.val + lad l 2 2 + lad l 2 4 := by rw [x_i70, e_i69, e_da]; try ring
  clear x_i70
  clear e_i69
  step as ⟨i71, x_i71⟩
  have e_i71 : i71.val = a11.val - lad l 1 6 + lad l 1 4 + 2 * lad l 4 2 - 18554258718 - 2 * lad l 3 4 - i12.val + 2 * lad l 3 3 - 2 * lad l 2 6 + 3 * ov.val + lad l 2 2 + lad l 2 4 := by rw [x_i71, e_i67, e_i70]; try ring
  clear x_i71
  clear e_i67 e_i70
  step as ⟨i72, x_i72⟩
  have e_i72 : i72.val = 2 * lad l 4 2 - 9964324126 - 2 * lad l 3 4 + i12.val + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 := by rw [x_i72, e_s31, e_da]; try ring
  clear x_i72
  clear e_da
  step as ⟨i73, x_i73⟩
  have e_i73 : i73.val = a11.val - lad l 1 6 + lad l 1 4 + 4 * lad l 4 2 - 28518582844 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 4 * ov.val + lad l 2 2 + 2 * lad l 2 4 := by rw [x_i73, e_i71, e_i72]; try ring
  clear x_i73
  clear e_i71 e_i72
  step as ⟨a0, x_a0⟩
  have q := tdiv_near (i73.val) (d := 3) (by norm_num)
  rw [← (by simpa using x_a0 : a0.val = (i73.val).tdiv 3), e_i73] at q
  clear x_a0
  have b_a0 : -(2 ^ 46) ≤ a0.val ∧ a0.val ≤ 2 ^ 46 := by rw [Kept] at D F12 G11; omega
  have G0 : Kept (a11.val - lad l 1 6 + lad l 1 4 + 4 * lad l 4 2 - 28518582844 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 4 * ov.val + lad l 2 2 + 2 * lad l 2 4 - 3 < 3 * a0.val ∧ 3 * a0.val < a11.val - lad l 1 6 + lad l 1 4 + 4 * lad l 4 2 - 28518582844 - 4 * lad l 3 4 + 3 * lad l 3 3 - 3 * lad l 2 6 + 4 * ov.val + lad l 2 2 + 2 * lad l 2 4 + 3) := by rw [Kept]; exact q
  clear q
  have e_a0 : a0.val = a0.val := rfl
  clear e_i64 e_i73
  step as ⟨i74, x_i74⟩
  have e_i74 : i74.val = lad l 1 8 := by rw [x_i74, r_a4]; exact lad_get l 1 8 (by simp) (by simp)
  clear x_i74
  step as ⟨a1e, x_a1e⟩
  have e_a1e : a1e.val = a11.val - lad l 1 6 + lad l 1 8 := by rw [x_a1e, e_s1, e_i74]; try ring
  clear x_a1e
  clear e_i74
  step as ⟨a5, r_a5⟩
  step as ⟨i75, x_i75⟩
  have e_i75 : i75.val = lad l 0 8 := by rw [x_i75, r_a5]; exact lad_get l 0 8 (by simp) (by simp)
  clear x_i75
  step as ⟨i76, x_i76⟩
  have e_i76 : i76.val = a0.val - lad l 0 8 := by rw [x_i76, e_i75]; try ring
  clear x_i76
  clear e_i75
  step as ⟨i77, x_i77⟩
  have e_i77 : i77.val = a0.val - a11.val + lad l 1 6 - lad l 1 8 := by rw [x_i77, e_a1e]; try ring
  clear x_i77
  clear e_a0
  obtain ⟨K, hK⟩ : ∃ K : anchors.Anchors, K = { s := Array.make 7#usize [i76, s1, s21, s31, 0#i64, s5, s6], a2 := a21, up23, up34, a1 := a11, up12, a1e, down10 := i77 } := ⟨_, rfl⟩
  rw [← hK]
  have A0 : anc K 0 = a0.val - lad l 0 8 := by rw [hK]; exact e_i76
  have A1 : anc K 1 = a11.val - lad l 1 6 := by rw [hK]; exact e_s1
  have A2 : anc K 2 = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val := by rw [hK]; exact e_s21
  have A3 : anc K 3 = lad l 4 2 - 2834678415 - lad l 3 4 + i12.val := by rw [hK]; exact e_s31
  have A4 : anc K 4 = 0 := by rw [hK]; exact rfl
  have A5 : anc K 5 = s5.val := by rw [hK]; exact e_s5
  have A6 : anc K 6 = s6.val := by rw [hK]; exact e_s6
  have Ba2 : K.a2.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 - lad l 2 6 + ov.val + lad l 2 4 := by rw [hK]; exact e_a21
  have Bup23 : K.up23.val = 4294967296 + lad l 3 4 + i12.val - lad l 3 3 + lad l 2 6 - ov.val - lad l 2 4 := by rw [hK]; exact e_up23
  have Bup34 : K.up34.val = lad l 4 4 - lad l 4 2 + 2834678415 - i12.val := by rw [hK]; exact e_up34
  have Ba1 : K.a1.val = a11.val := by rw [hK]
  have Bup12 : K.up12.val = lad l 4 2 - 7129645711 - lad l 3 4 + lad l 3 3 + ov.val - a11.val := by rw [hK]; exact e_up12
  have Ba1e : K.a1e.val = a11.val - lad l 1 6 + lad l 1 8 := by rw [hK]; exact e_a1e
  have Bdown10 : K.down10.val = a0.val - a11.val + lad l 1 6 - lad l 1 8 := by rw [hK]; exact e_i77
  clear hK e_s21 e_s31 e_a21 e_up23 e_up34 e_s5 e_s6 e_a11 e_s1 e_up12 e_a1e e_i76 e_i77
  refine ⟨ov.val, ?_⟩
  constructor
  case size =>
    clear G5 G6
    rw [Kept] at D F12 G11 G0
    intro a ha; interval_cases a <;> simp only [A0, A1, A2, A3, A4, A5, A6, Ba2, Bup23, Bup34, Ba1, Bup12, Ba1e, Bdown10, abs_le]
    · omega
    · clear G0; omega
    all_goals (clear G11 G0; omega)
  case sizes =>
    simp only [A0, A1, A2, A3, A4, A5, A6, Ba2, Bup23, Bup34, Ba1, Bup12, Ba1e, Bdown10, abs_le]
    refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
    · clear D F12 G5 G6 G11 G0; omega
    · clear D F12 G5 G6 G11 G0; omega
    · clear D F12 G5 G6 G11 G0; omega
    · clear D F12 G5 G6 G11 G0; omega
    · clear D F12 G5 G6 G11 G0; omega
    · clear G5 G6 G0; rw [Kept] at D F12 G11; omega
    · clear G5 G6 G0; rw [Kept] at D F12 G11; omega
    · clear G5 G6; rw [Kept] at D F12 G11 G0; omega
    · clear G6 G11 G0; rw [Kept] at D F12 G5; omega
    · clear G11 G0; rw [Kept] at D F12 G5 G6; omega
    · clear G11 G0; rw [Kept] at D F12 G5 G6; omega
  all_goals try simp only [A0, A1, A2, A3, A4, A5, A6, Ba2, Bup23, Bup34, Ba1, Bup12, Ba1e, Bdown10, abs_le]
  case s5 => clear D F12 G6 G11 G0; rw [Kept] at G5; omega
  case s6 => clear D F12 G5 G11 G0; rw [Kept] at G6; omega
  case a1 => clear D F12 G5 G6 G0; rw [Kept] at G11; omega
  case a0 => clear D F12 G5 G6 G11; rw [Kept] at G0; omega
  all_goals (clear G5 G6 G11 G0; rw [Kept] at D F12; omega)

/-- Partial j of the a-th A in cents from equal temperament's harmonic: its first partial plus what was heard above it. -/
def ladR (l : Array (Array I64 9#usize) 7#usize) (a j : ℕ) : ℝ := (lad l a j : ℝ) / 2 ^ 32
def ancR (k : anchors.Anchors) (a : ℕ) : ℝ := (anc k a : ℝ) / 2 ^ 32
def partA (l : Array (Array I64 9#usize) 7#usize) (k : anchors.Anchors) (a j : ℕ) : ℝ := ancR k a + ladR l a j

/-- Equal to a billionth of a cent. -/
def Same (x y : ℝ) : Prop := |x - y| < 1 / 10 ^ 9

/-- The patent's rules for the A's, in cents. `ta`, `ba` and `da` are the widths, from beatless, that the 4:2 octave A3 to A4, the 6:3
octave A2 to A3 and the 4:1 double octave A2 to A4 come out with. -/
structure IsAnchors (l : Array (Array I64 9#usize) 7#usize) (k : anchors.Anchors) (ta ba da : ℝ) : Prop where
  a4 : ancR k 4 = 0
  ta_is : Same ta (partA l k 4 2 - partA l k 3 4)
  ba_is : Same ba (partA l k 3 3 - partA l k 2 6)
  da_is : Same da (-partA l k 2 4)
  /-- A3 and A2: octaves 0.66 and 1 cent wide. Only if the double octave would then be more than 4 cents wide do both move up, A2 by `o` and
  A3 by a third of it, so that it is exactly 4. -/
  low : ∃ o : ℝ, 0 ≤ o ∧ Same ta (0.66 - o / 3) ∧ Same ba (1 - 2 * o / 3) ∧ da ≤ 4 + 1 / 10 ^ 9 ∧ (o = 0 ∨ Same da 4)
  /-- A5: the mean of a pure 4:2 octave, a 2:1 octave as wide as A3 to A4, and a 4:1 double octave 0.3 cents wide. -/
  a5 : Same (ancR k 5) (((partA l k 4 4 - ladR l 5 2) + (partA l k 4 2 + ta) + (partA l k 3 4 + 0.3)) / 3)
  /-- A6: the mean of a 2:1 octave that wide and a pure 4:1 double octave. -/
  a6 : Same (ancR k 6) ((partA l k 5 2 + ta + partA l k 4 4) / 2)
  /-- A1, on its 6th partial: the mean of three intervals up to A2 and A3. -/
  a1 : Same (partA l k 1 6) (((partA l k 2 3 - 3 * ba) + (partA l k 2 4 - (ladR l 1 8 - ladR l 1 6)) + (ancR k 3 + ladR l 1 6 - ladR l 1 4 - da)) / 3)
  /-- A0, on its 8th partial: the mean of three intervals up to A1, A2 and A3. -/
  a0 : Same (partA l k 0 8) (((partA l k 1 4 - ba) + (partA l k 2 2 - da) + (ancR k 3 - da)) / 3)

theorem AnchorsZ.real {l : Array (Array I64 9#usize) 7#usize} {k : anchors.Anchors} {o : ℤ} (h : AnchorsZ l k o) :
    ∃ ta ba da, IsAnchors l k ta ba da := by
  obtain ⟨s4, o0, s3, s2, slow, o1, -, -, -, s5, s6, a1, s1, -, a0, -, -, -, -⟩ := h
  rw [abs_le] at s5 s6 a1 a0
  have s4R : (anc k 4 : ℝ) = 0 := by exact_mod_cast s4
  have o0R : (0 : ℝ) ≤ o := by exact_mod_cast o0
  have s2R : (anc k 2 : ℝ) = lad l 4 2 - 2834678415 - lad l 3 4 + lad l 3 3 - 2 ^ 32 - lad l 2 6 + o := by exact_mod_cast s2
  have slowR : -((anc k 2 : ℝ) + lad l 2 4) ≤ 4 * 2 ^ 32 := by exact_mod_cast slow
  have s1R : (anc k 1 : ℝ) = k.a1.val - lad l 1 6 := by exact_mod_cast s1
  have s3a : (3 : ℝ) * (lad l 4 2 - 2834678415 - lad l 3 4) + o - 3 ≤ 3 * anc k 3 := by exact_mod_cast s3.1
  have s3b : (3 : ℝ) * anc k 3 ≤ 3 * (lad l 4 2 - 2834678415 - lad l 3 4) + o + 3 := by exact_mod_cast s3.2
  have c : ∀ {x : ℤ} {y : ℤ}, x ≤ y → (x : ℝ) ≤ y := fun h => by exact_mod_cast h
  have s5a := c s5.1; have s5b := c s5.2; have s6a := c s6.1; have s6b := c s6.2
  have a1a := c a1.1; have a1b := c a1.2; have a0a := c a0.1; have a0b := c a0.2
  push_cast at s5a s5b s6a s6b a1a a1b a0a a0b
  norm_num at s2R slowR s3a s3b s5a s5b s6a s6b a1a a1b a0a a0b
  refine ⟨partA l k 4 2 - partA l k 3 4, partA l k 3 3 - partA l k 2 6, -partA l k 2 4, ?_, ?_, ?_, ?_, ⟨(o : ℝ) / 2 ^ 32, by positivity, ?_, ?_, ?_, ?_⟩, ?_, ?_, ?_, ?_⟩
  · unfold ancR; rw [s4R]; simp
  · simp [Same]
  · simp [Same]
  · simp [Same]
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold partA ancR ladR; norm_num; linarith
  · rcases o1 with h | h
    · left; rw [h]; simp
    · right
      have hR : -((anc k 2 : ℝ) + lad l 2 4) = 4 * 2 ^ 32 := by exact_mod_cast h
      norm_num at hR
      unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith
  · unfold Same partA ancR ladR; rw [abs_lt]; norm_num; constructor <;> linarith

/-- `anchors`: the A's follow the patent's rules, to a billionth of a cent. -/
theorem anchors_spec (l : Array (Array I64 9#usize) 7#usize) (hl : SmallLadders l) :
    anchors.anchors l ⦃ k => ∃ ta ba da, IsAnchors l k ta ba da ⦄ :=
  WP.spec_mono (anchors_exact l hl) fun _ ⟨_, h⟩ => h.real

/-! ## The factor from step to step -/

/-- The step factor between two spans, as cents of a ratio (2^-32 cents): that of the upper over the lower, or 0, meaning even steps,
when either is under a twentieth of a cent. -/
def IsGrowth (up down c : ℤ) : Prop :=
  if 214748364 < up ∧ 214748364 < down then |(c : ℝ) - centsR up down * 2 ^ 32| < 1.3 else c = 0

theorem growth_spec (up down : I64) : anchors.growth up down ⦃ (r : I64) => IsGrowth up.val down.val r.val ⦄ := by
  unfold anchors.growth
  have hC := CENT_val
  step as ⟨i, hi⟩
  have hi' : i.val = 214748364 := by rw [(by simpa using hi : i.val = (CENT.val).tdiv 20), hC]; rfl
  unfold IsGrowth
  split
  · rename_i h1; have h1' : 214748364 < up.val := by scalar_tac
    split
    · rename_i h2; have h2' : 214748364 < down.val := by scalar_tac
      step as ⟨i1, e1⟩
      step as ⟨i2, e2⟩
      step as ⟨r, r1, r2⟩
      rw [ite_eq_left ⟨h1', h2'⟩]
      have k1 : ((i1.val : ℕ) : ℝ) = (up.val : ℝ) := by exact_mod_cast e1
      have k2 : ((i2.val : ℕ) : ℝ) = (down.val : ℝ) := by exact_mod_cast e2
      rw [k1, k2] at r2; exact r2
    · rename_i h2; have h2' : down.val ≤ 214748364 := by scalar_tac
      simp only [WP.spec_ok]; rw [ite_eq_right (by omega)]; rfl
  · rename_i h1; have h1' : up.val ≤ 214748364 := by scalar_tac
    simp only [WP.spec_ok]; rw [ite_eq_right (by omega)]; rfl

/-- The same for the bottom octave: twice the ratio of the two spans above it in cents (so its square), held within a factor of 20. A unit is
added to each span so that none is ever 0. -/
def IsBassGrowth (up down c : ℤ) : Prop :=
  (up = 0 ∧ down = 0 ∧ c = 0) ∨ |(c : ℝ) - max (-22273819545600) (min 22273819545600 (2 * centsR (|up| + 1) (|down| + 1) * 2 ^ 32))| < 2.6

theorem abs_step (a : I64) (h : |a.val| ≤ 2 ^ 46) : (if a < 0#i64 then -. a else ok a) ⦃ (r : I64) => r.val = |a.val| ⦄ := by
  have h' := abs_le.mp h
  split
  · rename_i h1; have : a.val < 0 := by scalar_tac
    step as ⟨r, hr⟩
    rw [hr, abs_of_neg this]
  · rename_i h1; have : 0 ≤ a.val := by scalar_tac
    simp only [WP.spec_ok]; rw [abs_of_nonneg this]

theorem clamp_near {c m v : ℝ} (h : |c - v| < 2.6) : |max (-m) (min m c) - max (-m) (min m v)| < 2.6 := by
  have h1 := abs_max_sub_max_le_max (-m) (min m c) (-m) (min m v)
  have h2 := abs_min_sub_min_le_max m c m v
  rw [sub_self, abs_zero, max_eq_right (abs_nonneg (min m c - min m v))] at h1
  rw [sub_self, abs_zero, max_eq_right (abs_nonneg (c - v))] at h2
  exact lt_of_le_of_lt (h1.trans h2) h

theorem bass_growth_spec (up down : I64) (hu : |up.val| ≤ 2 ^ 46) (hd : |down.val| ≤ 2 ^ 46) :
    anchors.bass_growth up down ⦃ (r : I64) => IsBassGrowth up.val down.val r.val ⦄ := by
  unfold anchors.bass_growth
  apply WP.spec_bind (abs_step up hu)
  intro p hp
  apply WP.spec_bind (abs_step down hd)
  intro q hq
  have p0 : 0 ≤ p.val ∧ p.val ≤ 2 ^ 46 := by rw [hp]; exact ⟨abs_nonneg _, hu⟩
  have q0 : 0 ≤ q.val ∧ q.val ≤ 2 ^ 46 := by rw [hq]; exact ⟨abs_nonneg _, hd⟩
  have main : (do
      let i ← lift (IScalar.hcast .U64 p)
      let i1 ← i + 1#u64
      let i2 ← lift (IScalar.hcast .U64 q)
      let i3 ← i2 + 1#u64
      let i4 ← logs.cents_between i1 i3
      let c ← 2#i64 * i4
      if c > 22273819545600#i64
      then ok 22273819545600#i64
      else let i5 ← -. 22273819545600#i64
           if c < i5
           then ok i5
           else ok c) ⦃ (r : I64) => IsBassGrowth up.val down.val r.val ⦄ := by
    step as ⟨i, e0⟩
    step as ⟨i1, e1⟩
    step as ⟨i2, e2⟩
    step as ⟨i3, e3⟩
    step as ⟨i4, r1, r2⟩
    have r1' := abs_lt.mp r1
    step as ⟨c, hc⟩
    have k1 : ((i1.val : ℕ) : ℝ) = |(up.val : ℝ)| + 1 := by
      have : ((i1.val : ℕ) : ℤ) = |up.val| + 1 := by rw [e1]; push_cast; rw [e0, hp]
      exact_mod_cast this
    have k3 : ((i3.val : ℕ) : ℝ) = |(down.val : ℝ)| + 1 := by
      have : ((i3.val : ℕ) : ℤ) = |down.val| + 1 := by rw [e3]; push_cast; rw [e2, hq]
      exact_mod_cast this
    rw [k1, k3] at r2
    have near : |(c.val : ℝ) - 2 * centsR (|(up.val : ℝ)| + 1) (|(down.val : ℝ)| + 1) * 2 ^ 32| < 2.6 := by
      rw [hc]; push_cast
      rw [abs_lt] at r2 ⊢; constructor <;> linarith [r2.1, r2.2]
    have fin : ∀ r : I64, (r.val : ℝ) = max (-22273819545600) (min 22273819545600 (c.val : ℝ)) → IsBassGrowth up.val down.val r.val := by
      intro r hr
      right; rw [hr]; push_cast
      exact clamp_near near
    split
    · rename_i h; have h' : (22273819545600 : ℤ) < c.val := by scalar_tac
      have hR : (22273819545600 : ℝ) < c.val := by exact_mod_cast h'
      simp only [WP.spec_ok]
      apply fin; rw [min_eq_left hR.le, max_eq_right (by norm_num)]; norm_num
    · rename_i h; have h' : c.val ≤ (22273819545600 : ℤ) := by scalar_tac
      have hR : (c.val : ℝ) ≤ 22273819545600 := by exact_mod_cast h'
      step as ⟨i5, h5⟩
      split
      · rename_i h2; have h2' : c.val < (-22273819545600 : ℤ) := by scalar_tac
        have hR2 : (c.val : ℝ) < -22273819545600 := by exact_mod_cast h2'
        simp only [WP.spec_ok]
        apply fin; rw [min_eq_right hR, max_eq_left hR2.le, h5]; norm_num
      · rename_i h2; have h2' : (-22273819545600 : ℤ) ≤ c.val := by scalar_tac
        have hR2 : -22273819545600 ≤ (c.val : ℝ) := by exact_mod_cast h2'
        simp only [WP.spec_ok]
        apply fin; rw [min_eq_right hR, max_eq_right hR2]
  split
  · rename_i h1
    split
    · rename_i h2
      simp only [WP.spec_ok]
      left
      have e1 : p.val = 0 := by rw [h1]; rfl
      have e2 : q.val = 0 := by rw [h2]; rfl
      rw [hp, abs_eq_zero] at e1; rw [hq, abs_eq_zero] at e2
      exact ⟨e1, e2, rfl⟩
    · exact main
  · exact main

/-! ## The fixed steps -/

/-- An entry T of a table is the share r of a span if r is the 12th root wanted, less one, over m. -/
theorem root_near {T p i m : ℕ} {q : ℝ} (hm : 0 < m) (hq0 : 0 ≤ q) (hq : q ^ 12 = (p : ℝ) ^ i) (h1 : p ^ i * 2 ^ 480 ≤ (2 ^ 40 + m * T + m) ^ 12)
    (h2 : (2 ^ 40 + m * T - m) ^ 12 ≤ p ^ i * 2 ^ 480) : |(T : ℝ) / 2 ^ 40 - (q - 1) / m| ≤ 1 / 2 ^ 40 := by
  have hmR : (0 : ℝ) < m := by exact_mod_cast hm
  have e : (q * 2 ^ 40) ^ 12 = (p : ℝ) ^ i * 2 ^ 480 := by rw [mul_pow, hq, ← pow_mul]
  have u : q * 2 ^ 40 ≤ 2 ^ 40 + m * T + m := by
    apply le_of_pow_le_pow_left₀ (n := 12) (by norm_num) (by positivity)
    rw [e]; exact_mod_cast h1
  have hmT : m ≤ 2 ^ 40 + m * T ∨ 2 ^ 40 + m * T < m := le_or_gt _ _
  have l : (2 : ℝ) ^ 40 + m * T - m ≤ q * 2 ^ 40 := by
    rcases hmT with h | h
    · apply le_of_pow_le_pow_left₀ (n := 12) (by norm_num) (by positivity)
      rw [e]
      have : (((2 ^ 40 + m * T - m : ℕ) : ℕ) : ℝ) = 2 ^ 40 + m * T - m := by rw [Nat.cast_sub h]; push_cast; ring
      rw [← this]; exact_mod_cast h2
    · have : ((2 ^ 40 + m * T : ℕ) : ℝ) < m := by exact_mod_cast h
      push_cast at this
      have : 0 ≤ q * 2 ^ 40 := by positivity
      linarith
  have e2 : (T : ℝ) / 2 ^ 40 - (q - 1) / m = (2 ^ 40 + m * T - q * 2 ^ 40) / (m * 2 ^ 40) := by field_simp; ring
  rw [e2, abs_div, abs_of_pos (by positivity : (0 : ℝ) < m * 2 ^ 40), div_le_iff₀ (by positivity), abs_le]
  have : 1 / (2 : ℝ) ^ 40 * (m * 2 ^ 40) = m := by field_simp
  rw [this]; constructor <;> linarith

theorem root_table : ∀ i < 16, 2 ^ i * 2 ^ 480 ≤ (2 ^ 40 + 1 * (sh tables.TWELFTH_ROOT i).toNat + 1) ^ 12 ∧
    (2 ^ 40 + 1 * (sh tables.TWELFTH_ROOT i).toNat - 1) ^ 12 ≤ 2 ^ i * 2 ^ 480 ∧ 0 ≤ sh tables.TWELFTH_ROOT i := by
  unfold sh; simp only [global_simps]; decide +kernel
theorem treble_table : ∀ i < 16, 3 ^ i * 2 ^ 480 ≤ (2 ^ 40 + 2 * (sh tables.TREBLE i).toNat + 2) ^ 12 ∧
    (2 ^ 40 + 2 * (sh tables.TREBLE i).toNat - 2) ^ 12 ≤ 3 ^ i * 2 ^ 480 ∧ 0 ≤ sh tables.TREBLE i := by
  unfold sh; simp only [global_simps]; decide +kernel
theorem line_table : ∀ i < 16, |12 * sh tables.LINE i - i * 2 ^ 40| ≤ 12 ∧ 0 ≤ sh tables.LINE i := by
  unfold sh; simp only [global_simps]; decide
theorem fixed_rise : ∀ j < 16, ∀ i < j, sh tables.LINE i ≤ sh tables.LINE j ∧ sh tables.TWELFTH_ROOT i ≤ sh tables.TWELFTH_ROOT j ∧
    sh tables.TREBLE i ≤ sh tables.TREBLE j := by unfold sh; simp only [global_simps]; decide
theorem fixed_size : ∀ i < 16, sh tables.LINE i ≤ 2 * 2 ^ 40 ∧ sh tables.TWELFTH_ROOT i ≤ 2 * 2 ^ 40 ∧ sh tables.TREBLE i ≤ 2 * 2 ^ 40 := by
  unfold sh; simp only [global_simps]; decide

theorem twelfth_pow {p : ℝ} (hp : 0 ≤ p) (i : ℕ) : (p ^ ((i : ℝ) / 12)) ^ 12 = p ^ i := by
  rw [← Real.rpow_natCast, ← Real.rpow_mul hp, ← Real.rpow_natCast p i]; congr 1; push_cast; ring

theorem root_share {i : ℕ} (hi : i < 16) : |(sh tables.TWELFTH_ROOT i : ℝ) / 2 ^ 40 - ((2 : ℝ) ^ ((i : ℝ) / 12) - 1)| ≤ 1 / 2 ^ 40 := by
  obtain ⟨h1, h2, h3⟩ := root_table i hi
  have := root_near (p := 2) (q := (2 : ℝ) ^ ((i : ℝ) / 12)) (by norm_num) (by positivity) (by push_cast; exact twelfth_pow (by norm_num) i) h1 h2
  have e : (((sh tables.TWELFTH_ROOT i).toNat : ℕ) : ℝ) = sh tables.TWELFTH_ROOT i := by exact_mod_cast Int.toNat_of_nonneg h3
  rw [e] at this; simpa using this

theorem treble_share {i : ℕ} (hi : i < 16) : |(sh tables.TREBLE i : ℝ) / 2 ^ 40 - ((3 : ℝ) ^ ((i : ℝ) / 12) - 1) / 2| ≤ 1 / 2 ^ 40 := by
  obtain ⟨h1, h2, h3⟩ := treble_table i hi
  have := root_near (p := 3) (q := (3 : ℝ) ^ ((i : ℝ) / 12)) (by norm_num) (by positivity) (by push_cast; exact twelfth_pow (by norm_num) i) h1 h2
  have e : (((sh tables.TREBLE i).toNat : ℕ) : ℝ) = sh tables.TREBLE i := by exact_mod_cast Int.toNat_of_nonneg h3
  rw [e] at this; simpa using this

theorem line_share {i : ℕ} (hi : i < 16) : |(sh tables.LINE i : ℝ) / 2 ^ 40 - (i : ℝ) / 12| ≤ 1 / 2 ^ 40 := by
  have h := (line_table i hi).1
  have hR : |12 * (sh tables.LINE i : ℝ) - i * 2 ^ 40| ≤ 12 := by exact_mod_cast h
  have e : (sh tables.LINE i : ℝ) / 2 ^ 40 - (i : ℝ) / 12 = (12 * (sh tables.LINE i : ℝ) - i * 2 ^ 40) / (12 * 2 ^ 40) := by field_simp
  rw [e, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 12 * 2 ^ 40), div_le_iff₀ (by positivity)]
  refine hR.trans (le_of_eq ?_); field_simp

/-! ## The keys between -/

/-- Where partial k of key n lies on curve x, in cents. -/
def partC (b : Array U64 88#usize) (x : ℕ → ℝ) (k n : ℕ) : ℝ := x n + pOff (bA b n) ((k : ℝ) ^ 2)

/-- The keys `pos 1` to `pos (count - 1)` have their k-th partials along a span: step j lies `share j` of the way from o, and they go steadily
one way, never back (all but for rounding). -/
structure Laid (b : Array U64 88#usize) (x : ℕ → ℝ) (pos : ℕ → ℕ) (count k : ℕ) (o span : ℝ) (share : ℕ → ℝ) : Prop where
  near : ∀ j, 1 ≤ j → j < count → |partC b x k (pos j) - (o + span * share j)| < 1 / 10 ^ 7
  steady : ∀ i j, 1 ≤ i → i < j → j < count →
    (0 ≤ span → partC b x k (pos i) ≤ partC b x k (pos j) + 1 / 10 ^ 8) ∧ (span ≤ 0 → partC b x k (pos j) ≤ partC b x k (pos i) + 1 / 10 ^ 8)

theorem alongZ_real (o span t : ℤ) {total : ℤ} (hT : 0 < total) : |(alongZ o span t total : ℝ) - (o + span * ((t : ℝ) / total))| < 1 := by
  have h := tdiv_real (span * t) hT
  unfold alongZ; push_cast at h ⊢
  rw [show (span : ℝ) * ((t : ℝ) / total) = (span : ℝ) * t / total by ring]
  rw [abs_lt] at h ⊢; constructor <;> linarith [h.1, h.2]

theorem laid_of {b : Array U64 88#usize} {x : Array I64 88#usize} {pos : ℕ → ℕ} {count k : ℕ} {o span total : ℤ} {t : Array I64 16#usize} {share : ℕ → ℝ}
    (hs : |span| ≤ 2 ^ 46) (hT : 0 < total)
    (H : ∀ j, 1 ≤ j → j < count → |(ent x (pos j) : ℝ) + pOff (bA b (pos j)) ((k : ℝ) ^ 2) * 2 ^ 32 - alongZ o span (sh t j) total| < 1.2)
    (S : ∀ j, 1 ≤ j → j < count → |(sh t j : ℝ) / total - share j| ≤ 1 / 2 ^ 38)
    (R : ∀ i j, 1 ≤ i → i < j → j < count → sh t i ≤ sh t j) :
    Laid b (cen x) pos count k ((o : ℝ) / 2 ^ 32) ((span : ℝ) / 2 ^ 32) share := by
  have hsR : |(span : ℝ)| ≤ 2 ^ 46 := by exact_mod_cast hs
  have hTR : (0 : ℝ) < total := by exact_mod_cast hT
  have e : ∀ j, partC b (cen x) k (pos j) * 2 ^ 32 = (ent x (pos j) : ℝ) + pOff (bA b (pos j)) ((k : ℝ) ^ 2) * 2 ^ 32 := by
    intro j; unfold partC cen; field_simp
  have H2 : ∀ j, 1 ≤ j → j < count → |partC b (cen x) k (pos j) * 2 ^ 32 - (o + span * ((sh t j : ℝ) / total))| < 2.2 := by
    intro j h1 h2
    have a := H j h1 h2; have c := alongZ_real o span (sh t j) hT
    rw [e]; rw [abs_lt] at a c ⊢; constructor <;> linarith [a.1, a.2, c.1, c.2]
  constructor
  · intro j h1 h2
    have a := H2 j h1 h2
    have c : |(span : ℝ) * ((sh t j : ℝ) / total - share j)| ≤ 256 := by
      rw [abs_mul]
      calc _ ≤ (2 : ℝ) ^ 46 * (1 / 2 ^ 38) := mul_le_mul hsR (S j h1 h2) (abs_nonneg _) (by positivity)
        _ = _ := by norm_num
    have e2 : partC b (cen x) k (pos j) - ((o : ℝ) / 2 ^ 32 + (span : ℝ) / 2 ^ 32 * share j) =
      ((partC b (cen x) k (pos j) * 2 ^ 32 - (o + span * ((sh t j : ℝ) / total))) + (span : ℝ) * ((sh t j : ℝ) / total - share j)) / 2 ^ 32 := by field_simp; ring
    rw [e2, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_lt_iff₀ (by positivity), abs_lt]
    rw [abs_lt] at a; rw [abs_le] at c
    norm_num
    constructor <;> linarith [a.1, a.2, c.1, c.2]
  · intro i j h1 h2 h3
    have a := H2 i h1 (by omega); have c := H2 j (by omega) h3
    have r : (sh t i : ℝ) / total ≤ (sh t j : ℝ) / total := by
      have : (sh t i : ℝ) ≤ sh t j := by exact_mod_cast R i j h1 h2 h3
      gcongr
    rw [abs_lt] at a c
    constructor
    · intro h0
      have hs0 : (0 : ℝ) ≤ span := by by_contra hc; push Not at hc; linarith [div_neg_of_neg_of_pos hc (by positivity : (0 : ℝ) < 2 ^ 32)]
      have := mul_le_mul_of_nonneg_left r hs0
      norm_num at a c ⊢; linarith [a.1, a.2, c.1, c.2]
    · intro h0
      have hs0 : (span : ℝ) ≤ 0 := by by_contra hc; push Not at hc; linarith [div_pos hc (by positivity : (0 : ℝ) < 2 ^ 32)]
      have := mul_le_mul_of_nonpos_left r hs0
      norm_num at a c ⊢; linarith [a.1, a.2, c.1, c.2]

theorem Laid.congr {b : Array U64 88#usize} {x y : Array I64 88#usize} {pos : ℕ → ℕ} {count k : ℕ} {o span : ℝ} {share : ℕ → ℝ}
    (h : Laid b (cen x) pos count k o span share) (e : ∀ j, 1 ≤ j → j < count → ent y (pos j) = ent x (pos j)) :
    Laid b (cen y) pos count k o span share := by
  have e' : ∀ j, 1 ≤ j → j < count → partC b (cen y) k (pos j) = partC b (cen x) k (pos j) := by
    intro j h1 h2; unfold partC cen; rw [e j h1 h2]
  constructor
  · intro j h1 h2; rw [e' j h1 h2]; exact h.near j h1 h2
  · intro i j h1 h2 h3; rw [e' i h1 (by omega), e' j (by omega) h3]; exact h.steady i j h1 h2 h3

theorem span_down_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (o span : I64) (t : Array I64 16#usize) (total : I64) (i : Usize)
    (hb : Fine b) (ho : |o.val| ≤ 2 ^ 46) (hs : |span.val| ≤ 2 ^ 46) (hT : 0 < total.val)
    (ht : ∀ i < 12, 0 ≤ sh t i ∧ sh t i ≤ 2 * total.val) (hi : 1 ≤ i.val ∧ i.val ≤ 12) :
    anchors.span_down_loop b x o span t total i ⦃ (y : Array I64 88#usize) =>
      (∀ n, n = 0 ∨ 12 < n + i.val → ent y n = ent x n) ∧
      (∀ j, i.val ≤ j → j < 12 →
        |(ent y (12 - j) : ℝ) + pOff (bA b (12 - j)) (((8 : ℕ) : ℝ) ^ 2) * 2 ^ 32 - alongZ o.val span.val (sh t j) total.val| < 1.2) ⦄ := by
  unfold anchors.span_down_loop
  have hlt16 : t.val.length = 16 := by simp
  have hlb : b.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < 12 := by scalar_tac
    have hti := ht _ hlt'
    step as ⟨i1, h1⟩
    have h1' : i1.val = sh t i.val := by rw [h1, sh_get]
    rw [← h1'] at hti
    step as ⟨i2, h2, h2b, _, _⟩
    have h2b' := abs_le.mp h2b
    step as ⟨i3, h3⟩
    have h3' : i3.val = 12 - i.val := by omega
    step as ⟨i4, h4⟩
    have h4' : i4 = b.val[12 - i.val]! := by rw [h4, get_eq (by omega)]; simp only [h3']
    have hb4 : i4.val ≤ 2 ^ 48 := by rw [h4']; exact hb _ (by omega)
    step as ⟨i5, a1, a2⟩
    have a1' := abs_lt.mp a1
    step as ⟨i6, h6⟩
    step as ⟨a, ha⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = i.val + 1 := h7
    have he := set_ent' ha (by omega)
    apply WP.spec_mono (span_down_loop_spec b a o span t total i7 hb ho hs hT ht (by omega))
    intro y ⟨g1, g2⟩
    refine ⟨fun n hn => ?_, fun j j1 j2 => ?_⟩
    · rw [g1 n (by omega), he, ite_eq_right (by omega)]
    · by_cases h : j = i.val
      · subst h
        rw [g1 _ (by omega), he, ite_eq_left (by omega), h6, ← h1', ← h2]
        unfold bA; rw [← h4']; push_cast
        push_cast at a2
        have : (i2.val : ℝ) - i5.val + pOff (bR i4) (8 ^ 2) * 2 ^ 32 - i2.val = -((i5.val : ℝ) - pOff (bR i4) (8 ^ 2) * 2 ^ 32) := by ring
        rw [this, abs_neg]; exact a2
      · exact g2 j (by omega) j2
  · rename_i hge
    have : i.val = 12 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun j h1 h2 => by omega⟩
termination_by 12 - i.val
decreasing_by omega

theorem set_as_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (s : Array I64 7#usize) (a : Usize) (hb : Fine b)
    (hs : ∀ m < 7, |(s.val[m]!).val| ≤ 2 ^ 46) (ha : a.val ≤ 7) :
    anchors.set_as_loop b x s a ⦃ (y : Array I64 88#usize) =>
      (∀ n, n < 12 * a.val → ent y n = ent x n) ∧
      (∀ m, a.val ≤ m → m < 7 → |(ent y (12 * m) : ℝ) + pOff (bA b (12 * m)) (((1 : ℕ) : ℝ) ^ 2) * 2 ^ 32 - (s.val[m]!).val| < 1.2) ⦄ := by
  unfold anchors.set_as_loop
  have hls : s.val.length = 7 := by simp
  have hlb : b.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : a.val < 7 := by scalar_tac
    step as ⟨i, hi⟩
    have hi' : i = s.val[a.val]! := by rw [hi, get_eq]
    have hsi := abs_le.mp (hs _ hlt')
    rw [← hi'] at hsi
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    have h2' : i2 = b.val[12 * a.val]! := by rw [h2, get_eq (by omega)]; simp only [h1]
    have hb2 : i2.val ≤ 2 ^ 48 := by rw [h2']; exact hb _ (by omega)
    step as ⟨i3, a1, a2⟩
    have a1' := abs_lt.mp a1
    step as ⟨i4, h4⟩
    step as ⟨x1, hx1⟩
    step as ⟨a3, h3⟩
    have h3' : a3.val = a.val + 1 := h3
    have he := set_ent' hx1 (by omega)
    apply WP.spec_mono (set_as_loop_spec b x1 s a3 hb hs (by omega))
    intro y ⟨g1, g2⟩
    refine ⟨fun n hn => ?_, fun m m1 m2 => ?_⟩
    · rw [g1 n (by omega), he, ite_eq_right (by omega)]
    · by_cases h : m = a.val
      · subst h
        rw [g1 _ (by omega), he, ite_eq_left (by omega), h4, ← hi']
        unfold bA; rw [← h2']; push_cast
        push_cast at a2
        have : (i.val : ℝ) - i3.val + pOff (bR i2) (1 ^ 2) * 2 ^ 32 - i.val = -((i3.val : ℝ) - pOff (bR i2) (1 ^ 2) * 2 ^ 32) := by ring
        rw [this, abs_neg]; exact a2
      · exact g2 m (by omega) m2
  · rename_i hge
    have : a.val = 7 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 h2 => by omega⟩
termination_by 7 - a.val
decreasing_by omega

/-! ## The whole curve -/

/-- What makes x the curve of the A's k. The keys between two A's lie along the span between them, on the partial a tuner would listen to there. -/
structure IsSixAs (b : Array U64 88#usize) (l : Array (Array I64 9#usize) 7#usize) (k : anchors.Anchors) (c q : ℤ) (x : ℕ → ℝ) : Prop where
  /-- Each A is where the rules put it. -/
  anchored : ∀ a < 7, |partC b x 1 (12 * a) - ancR k a| < 1 / 10 ^ 9
  /-- Below A1, down to A0: 8th partials, steps growing by `factor q`. -/
  a1_a0 : Laid b x (12 - ·) 12 8 (partA l k 1 8) (partA l k 0 8 - partA l k 1 8) (shareR q)
  /-- A1 to A2: 6th partials, even steps. -/
  a1_a2 : Laid b x (12 + ·) 12 6 (partA l k 1 6) (partA l k 2 6 - partA l k 1 6) (fun j => (j : ℝ) / 12)
  /-- A2 to A3 and A3 to A4: 4th partials, steps growing by `factor c` in both. -/
  a2_a3 : Laid b x (24 + ·) 12 4 (partA l k 2 4) (partA l k 3 4 - partA l k 2 4) (shareR c)
  a3_a4 : Laid b x (36 + ·) 12 4 (partA l k 3 4) (partA l k 4 4 - partA l k 3 4) (shareR c)
  /-- A4 to A5 on 2nd partials, A5 to A6 on 1st: steps that double over the octave. -/
  a4_a5 : Laid b x (48 + ·) 12 2 (partA l k 4 2) (partA l k 5 2 - partA l k 4 2) (fun j => 2 ^ ((j : ℝ) / 12) - 1)
  a5_a6 : Laid b x (60 + ·) 12 1 (ancR k 5) (ancR k 6 - ancR k 5) (fun j => 2 ^ ((j : ℝ) / 12) - 1)
  /-- Above A6: 1st partials, steps that treble over an octave, aimed at a pure 4:1 double octave from A5 to A7. -/
  a6_c8 : Laid b x (72 + ·) 16 1 (ancR k 6) (partA l k 5 4 - ancR k 6) (fun j => (3 ^ ((j : ℝ) / 12) - 1) / 2)
  /-- c is the ratio of the span A3 to A4 to the span A2 to A3. -/
  growth : IsGrowth (anc k 4 + lad l 4 4 - (anc k 3 + lad l 3 4)) (anc k 3 + lad l 3 4 - (anc k 2 + lad l 2 4)) c
  /-- q is the square of the ratio of the span A1 to A2 to the span A2 to A3, held within a factor of 20. -/
  bass : IsBassGrowth (anc k 2 + lad l 2 6 - (anc k 1 + lad l 1 6)) (anc k 3 + lad l 3 4 - (anc k 2 + lad l 2 4)) q

theorem ONE_val : anchors.ONE.val = 2 ^ 40 := by simp [global_simps]

theorem lt12 {i : ℕ} (hi : i < (12#usize : Usize).val) : i < 16 := by
  have : i < 12 := by simpa using hi
  omega

theorem steps_got {c : I64} {t : Array I64 16#usize}
    (h : (|c.val| ≤ 51000000000000 → ∃ t', some t = some t' ∧ IsSteps c.val t') ∧ (51000000000000 < |c.val| → some t = none)) : IsSteps c.val t := by
  by_cases hc : |c.val| ≤ 51000000000000
  · obtain ⟨t', h1, h2⟩ := h.1 hc
    rw [Option.some.injEq] at h1; rw [h1]; exact h2
  · exact absurd (h.2 (not_le.mp hc)) (by simp)

theorem IsSteps.fits {c : ℤ} {t : Array I64 16#usize} (h : IsSteps c t) : ∀ i < 12, 0 ≤ sh t i ∧ sh t i ≤ 2 * sh t 12 := by
  intro i hi
  have h12 := h.size.1
  have u := h.up i 12 hi (le_refl _)
  refine ⟨?_, by omega⟩
  by_cases h0 : i = 0
  · rw [h0, h.zero]
  · have := h.up 0 i (by omega) (by omega); rw [h.zero] at this; exact this.le

set_option maxHeartbeats 1000000 in
/-- `six_as`: for any strings and anything heard, either no curve, or one within 1200 cents of equal temperament, with A4's first partial on the
reference pitch, the A's where the patent's rules put them, and the keys between laid out as described. -/
theorem six_as_spec (b : Array U64 88#usize) (l : Array (Array I64 9#usize) 7#usize) :
    anchors.six_as b l ⦃ r => ∀ x, r = some x → Fine b ∧ SmallLadders l ∧ InRange x ∧ |partC b (cen x) 1 48| < 1 / 10 ^ 9 ∧
      ∃ k ta ba da c q, IsAnchors l k ta ba da ∧ IsSixAs b l k c q (cen x) ⦄ := by
  unfold anchors.six_as
  have hO := ONE_val
  have hll : l.val.length = 7 := by simp
  step as ⟨b1, h1⟩
  split
  swap
  · simp
  rename_i hb1
  have hb := h1.mp hb1
  unfold anchors.small
  apply WP.spec_bind (small_loop_spec l 0#usize (by simp) (by simp))
  intro b2 h2
  split
  swap
  · simp
  rename_i hb2
  have hl := h2.mp hb2
  clear h1 h2 hb1 hb2
  apply WP.spec_bind (anchors_exact l hl)
  rintro k ⟨o, Z⟩
  have hls : k.s.val.length = 7 := by simp
  obtain ⟨za2, zu23, zu34, zw1, za1, zu12, ze, zd, zw2, zw3, zw4⟩ := Z.sizes
  step as ⟨s5, e5⟩
  have e5' : s5.val = anc k 5 := by unfold anc; rw [e5, get_eq (by omega)]
  step as ⟨s6, e6⟩
  have e6' : s6.val = anc k 6 := by unfold anc; rw [e6, get_eq (by omega)]
  step as ⟨r4, hr4⟩
  step as ⟨a4, ea4⟩
  have ea4' : a4.val = lad l 4 2 := by rw [ea4, hr4]; exact lad_get l 4 2 (by simp) (by simp)
  have b42 := hl 4 (by norm_num) 2 (by norm_num)
  have b52 := abs_le.mp (hl 5 (by norm_num) 2 (by norm_num))
  have b54 := abs_le.mp (hl 5 (by norm_num) 4 (by norm_num))
  have bs5 := abs_le.mp (Z.size 5 (by norm_num))
  have bs6 := abs_le.mp (Z.size 6 (by norm_num))
  apply WP.spec_bind (growth_spec k.up34 k.up23)
  intro c hc
  apply WP.spec_bind (steps_spec c)
  intro ot hot
  match ot, hot with
  | none, _ => simp
  | some t, hot =>
  have T := steps_got hot
  simp only
  apply WP.spec_bind (bass_growth_spec k.up12 k.up23 zu12 zu23)
  intro q hq
  apply WP.spec_bind (steps_spec q)
  intro oq hoq
  match oq, hoq with
  | none, _ => simp
  | some u, hoq =>
  have U := steps_got hoq
  simp only
  clear hot hoq
  have hlt : t.val.length = 16 := by simp
  have hlu : u.val.length = 16 := by simp
  step as ⟨i2, h2⟩
  have h2' : i2.val = sh t 12 := by rw [h2]; exact sh_get t 12 (by simp)
  split
  · simp
  step as ⟨i3, h3⟩
  have h3' : i3.val = sh u 12 := by rw [h3]; exact sh_get u 12 (by simp)
  split
  · simp
  have T0 : 0 < i2.val := by rw [h2']; have := T.size.1; omega
  have U0 : 0 < i3.val := by rw [h3']; have := U.size.1; omega
  have O0 : 0 < anchors.ONE.val := by rw [hO]; norm_num
  have sz : ∀ m < 7, |(k.s.val[m]!).val| ≤ 2 ^ 46 := Z.size
  unfold anchors.set_as
  apply WP.spec_bind (set_as_loop_spec b _ k.s 0#usize hb sz (by simp))
  intro x1 ⟨_, g1⟩
  have v1 : ∀ m < 7, |(ent x1 (12 * m) : ℝ) + pOff (bA b (12 * m)) (((1 : ℕ) : ℝ) ^ 2) * 2 ^ 32 - anc k m| < 1.2 := fun m hm => g1 m (by simp) hm
  clear g1
  unfold anchors.span_down
  apply WP.spec_bind (span_down_loop_spec b x1 k.a1e k.down10 u i3 1#usize hb ze zd U0 (by rw [h3']; exact U.fits) (by simp))
  intro x2 ⟨f2', g2⟩
  have f2 : ∀ n, n = 0 ∨ 12 ≤ n → ent x2 n = ent x1 n := fun n hn => f2' n (by simp; omega)
  have v2 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => g2 j (by simpa using j1) j2
  clear f2' g2
  apply WP.spec_bind (span_up_spec b x2 12#usize 12#usize 6#u64 k.a1 k.up12 tables.LINE anchors.ONE hb (by simp) (by simp) (by simp) za1 zu12 O0
    (fun i hi => ⟨(line_table i (lt12 hi)).2, by rw [hO]; exact (fixed_size i (lt12 hi)).1⟩))
  intro x3 ⟨f3', g3⟩
  have f3 : ∀ n, n ≤ 12 ∨ 24 ≤ n → ent x3 n = ent x2 n := fun n hn => f3' n (by simpa using hn)
  have v3 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => (g3 j j1 (by simpa using j2)).2
  clear f3' g3
  apply WP.spec_bind (span_up_spec b x3 24#usize 12#usize 4#u64 k.a2 k.up23 t i2 hb (by simp) (by simp) (by simp) za2 zu23 T0
    (fun i hi => by rw [h2']; exact T.fits i (by simpa using hi)))
  intro x4 ⟨f4', g4⟩
  have f4 : ∀ n, n ≤ 24 ∨ 36 ≤ n → ent x4 n = ent x3 n := fun n hn => f4' n (by simpa using hn)
  have v4 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => (g4 j j1 (by simpa using j2)).2
  clear f4' g4
  have zw1' := abs_le.mp zw1
  step as ⟨i4, h4⟩
  apply WP.spec_bind (span_up_spec b x4 36#usize 12#usize 4#u64 i4 k.up34 t i2 hb (by simp) (by simp) (by simp) (by rw [h4]; exact zw1) zu34 T0
    (fun i hi => by rw [h2']; exact T.fits i (by simpa using hi)))
  intro x5 ⟨f5', g5⟩
  have f5 : ∀ n, n ≤ 36 ∨ 48 ≤ n → ent x5 n = ent x4 n := fun n hn => f5' n (by simpa using hn)
  have v5 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => (g5 j j1 (by simpa using j2)).2
  clear f5' g5
  step as ⟨r5, hr5⟩
  step as ⟨i5, h5⟩
  have h5' : i5.val = lad l 5 2 := by rw [h5, hr5]; exact lad_get l 5 2 (by simp) (by simp)
  step as ⟨i6, h6⟩
  have b42' := abs_le.mp b42
  step as ⟨i7, h7⟩
  have h7' : i7.val = anc k 5 + lad l 5 2 - lad l 4 2 := by rw [h7, h6, e5', h5', ea4']
  have rt : ∀ i < 16, 0 ≤ sh tables.TWELFTH_ROOT i ∧ sh tables.TWELFTH_ROOT i ≤ 2 * anchors.ONE.val := fun i hi =>
    ⟨(root_table i hi).2.2, by rw [hO]; exact (fixed_size i hi).2.1⟩
  apply WP.spec_bind (span_up_spec b x5 48#usize 12#usize 2#u64 a4 i7 tables.TWELFTH_ROOT anchors.ONE hb (by simp) (by simp) (by simp)
    (by rw [ea4']; exact b42.trans (by norm_num)) (by rw [h7']; exact zw2) O0 (fun i hi => rt i (lt12 hi)))
  intro x6 ⟨f6', g6⟩
  have f6 : ∀ n, n ≤ 48 ∨ 60 ≤ n → ent x6 n = ent x5 n := fun n hn => f6' n (by simpa using hn)
  have v6 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => (g6 j j1 (by simpa using j2)).2
  clear f6' g6
  step as ⟨i8, h8⟩
  have h8' : i8.val = anc k 6 - anc k 5 := by rw [h8, e5', e6']
  apply WP.spec_bind (span_up_spec b x6 60#usize 12#usize 1#u64 s5 i8 tables.TWELFTH_ROOT anchors.ONE hb (by simp) (by simp) (by simp)
    (by rw [e5']; exact Z.size 5 (by norm_num)) (by rw [h8']; exact zw3) O0 (fun i hi => rt i (lt12 hi)))
  intro x7 ⟨f7', g7⟩
  have f7 : ∀ n, n ≤ 60 ∨ 72 ≤ n → ent x7 n = ent x6 n := fun n hn => f7' n (by simpa using hn)
  have v7 : ∀ j, 1 ≤ j → j < 12 → _ := fun j j1 j2 => (g7 j j1 (by simpa using j2)).2
  clear f7' g7
  step as ⟨i9, h9⟩
  have h9' : i9.val = lad l 5 4 := by rw [h9, hr5]; exact lad_get l 5 4 (by simp) (by simp)
  step as ⟨i10, h10⟩
  step as ⟨i11, h11⟩
  have h11' : i11.val = anc k 5 + lad l 5 4 - anc k 6 := by rw [h11, h10, e5', h9', e6']
  apply WP.spec_bind (span_up_spec b x7 72#usize 16#usize 1#u64 s6 i11 tables.TREBLE anchors.ONE hb (by simp) (by simp) (by simp)
    (by rw [e6']; exact Z.size 6 (by norm_num)) (by rw [h11']; exact zw4) O0
    (fun i hi => ⟨(treble_table i (by simpa using hi)).2.2, by rw [hO]; exact (fixed_size i (by simpa using hi)).2.2⟩))
  intro x8 ⟨f8', g8⟩
  have f8 : ∀ n, n ≤ 72 ∨ 88 ≤ n → ent x8 n = ent x7 n := fun n hn => f8' n (by simpa using hn)
  have v8 : ∀ j, 1 ≤ j → j < 16 → _ := fun j j1 j2 => (g8 j j1 (by simpa using j2)).2
  clear f8' g8
  step as ⟨b3, h3b⟩
  split
  swap
  · simp
  rename_i hb3
  simp only [WP.spec_ok]
  intro y hy
  rw [Option.some.injEq] at hy
  subst hy
  have near : ∀ a < 7, |partC b (cen x8) 1 (12 * a) - ancR k a| < 1 / 10 ^ 9 := by
    intro a ha
    have e : ent x8 (12 * a) = ent x1 (12 * a) := by
      rw [f8 _ (by omega), f7 _ (by omega), f6 _ (by omega), f5 _ (by omega), f4 _ (by omega), f3 _ (by omega), f2 _ (by omega)]
    have v := v1 a ha
    rw [← e] at v
    have e2 : partC b (cen x8) 1 (12 * a) - ancR k a =
      ((ent x8 (12 * a) : ℝ) + pOff (bA b (12 * a)) (((1 : ℕ) : ℝ) ^ 2) * 2 ^ 32 - anc k a) / 2 ^ 32 := by unfold partC cen ancR; field_simp
    rw [e2, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_lt_iff₀ (by positivity)]
    refine v.trans ?_; norm_num
  have cT : ∀ j, 1 ≤ j → j < 12 → |(sh t j : ℝ) / (i2.val : ℤ) - shareR c.val j| ≤ 1 / 2 ^ 38 := fun j _ j2 => by rw [h2']; exact T.share j (by omega)
  have cU : ∀ j, 1 ≤ j → j < 12 → |(sh u j : ℝ) / (i3.val : ℤ) - shareR q.val j| ≤ 1 / 2 ^ 38 := fun j _ j2 => by rw [h3']; exact U.share j (by omega)
  have hOR : ((anchors.ONE.val : ℤ) : ℝ) = 2 ^ 40 := by rw [hO]; norm_num
  have small : (1 : ℝ) / 2 ^ 40 ≤ 1 / 2 ^ 38 := by norm_num
  have cr : ∀ j, 1 ≤ j → j < 12 → |(sh tables.TWELFTH_ROOT j : ℝ) / (anchors.ONE.val : ℤ) - (fun j : ℕ => (2 : ℝ) ^ ((j : ℝ) / 12) - 1) j| ≤ 1 / 2 ^ 38 :=
    fun j _ j2 => by rw [hOR]; exact (root_share (by omega)).trans small
  have rT : ∀ i j, 1 ≤ i → i < j → j < 12 → sh t i ≤ sh t j := fun i j _ h _ => (T.up i j h (by omega)).le
  have rU : ∀ i j, 1 ≤ i → i < j → j < 12 → sh u i ≤ sh u j := fun i j _ h _ => (U.up i j h (by omega)).le
  have L2 := laid_of (pos := (12 - ·)) (k := 8) zd U0 v2 cU rU
  have L3 := laid_of (pos := (12 + ·)) (k := 6) (share := fun j => (j : ℝ) / 12) zu12 O0 v3
    (fun j _ j2 => by rw [hOR]; exact (line_share (by omega)).trans small) (fun i j _ h h2 => (fixed_rise j (by omega) i h).1)
  have L4 := laid_of (pos := (24 + ·)) (k := 4) zu23 T0 v4 cT rT
  have L5 := laid_of (pos := (36 + ·)) (k := 4) zu34 T0 v5 cT rT
  have L6 := laid_of (pos := (48 + ·)) (k := 2) (by rw [h7']; exact zw2) O0 v6 cr (fun i j _ h h2 => (fixed_rise j (by omega) i h).2.1)
  have L7 := laid_of (pos := (60 + ·)) (k := 1) (by rw [h8']; exact zw3) O0 v7 cr (fun i j _ h h2 => (fixed_rise j (by omega) i h).2.1)
  have L8 := laid_of (pos := (72 + ·)) (k := 1) (share := fun j => ((3 : ℝ) ^ ((j : ℝ) / 12) - 1) / 2) (by rw [h11']; exact zw4) O0 v8
    (fun j _ j2 => by rw [hOR]; exact (treble_share (by omega)).trans small) (fun i j _ h h2 => (fixed_rise j (by omega) i h).2.2)
  have s4 := Z.s4
  have p : ∀ {v w : ℤ}, v = w → ((v : ℝ) / 2 ^ 32) = (w : ℝ) / 2 ^ 32 := fun h => by rw [h]
  have z1 := Z.a1e; have z2 := Z.down10; have z3 := Z.s1; have z4 := Z.up12; have z5 := Z.a2; have z6 := Z.up23; have z7 := Z.up34
  have o2 : (k.a1e.val : ℝ) / 2 ^ 32 = partA l k 1 8 := by rw [p z1]; unfold partA ancR ladR; push_cast; ring
  have w2 : (k.down10.val : ℝ) / 2 ^ 32 = partA l k 0 8 - partA l k 1 8 := by
    rw [p (by rw [z2, z1] : k.down10.val = anc k 0 + lad l 0 8 - (anc k 1 + lad l 1 8))]; unfold partA ancR ladR; push_cast; ring
  have o3 : (k.a1.val : ℝ) / 2 ^ 32 = partA l k 1 6 := by rw [p (by omega : k.a1.val = anc k 1 + lad l 1 6)]; unfold partA ancR ladR; push_cast; ring
  have w3 : (k.up12.val : ℝ) / 2 ^ 32 = partA l k 2 6 - partA l k 1 6 := by
    rw [p (by omega : k.up12.val = anc k 2 + lad l 2 6 - (anc k 1 + lad l 1 6))]; unfold partA ancR ladR; push_cast; ring
  have o4 : (k.a2.val : ℝ) / 2 ^ 32 = partA l k 2 4 := by rw [p z5]; unfold partA ancR ladR; push_cast; ring
  have w4 : (k.up23.val : ℝ) / 2 ^ 32 = partA l k 3 4 - partA l k 2 4 := by
    rw [p (by omega : k.up23.val = anc k 3 + lad l 3 4 - (anc k 2 + lad l 2 4))]; unfold partA ancR ladR; push_cast; ring
  have o5 : (i4.val : ℝ) / 2 ^ 32 = partA l k 3 4 := by rw [p (by omega : i4.val = anc k 3 + lad l 3 4)]; unfold partA ancR ladR; push_cast; ring
  have w5 : (k.up34.val : ℝ) / 2 ^ 32 = partA l k 4 4 - partA l k 3 4 := by
    rw [p (by omega : k.up34.val = anc k 4 + lad l 4 4 - (anc k 3 + lad l 3 4))]; unfold partA ancR ladR; push_cast; ring
  have o6 : (a4.val : ℝ) / 2 ^ 32 = partA l k 4 2 := by rw [p (by omega : a4.val = anc k 4 + lad l 4 2)]; unfold partA ancR ladR; push_cast; ring
  have w6 : (i7.val : ℝ) / 2 ^ 32 = partA l k 5 2 - partA l k 4 2 := by
    rw [p (by omega : i7.val = anc k 5 + lad l 5 2 - (anc k 4 + lad l 4 2))]; unfold partA ancR ladR; push_cast; ring
  have o7 : (s5.val : ℝ) / 2 ^ 32 = ancR k 5 := by rw [p e5']; rfl
  have w7 : (i8.val : ℝ) / 2 ^ 32 = ancR k 6 - ancR k 5 := by rw [p h8']; unfold ancR; push_cast; ring
  have o8 : (s6.val : ℝ) / 2 ^ 32 = ancR k 6 := by rw [p e6']; rfl
  have w8 : (i11.val : ℝ) / 2 ^ 32 = partA l k 5 4 - ancR k 6 := by rw [p h11']; unfold partA ancR ladR; push_cast; ring
  rw [o2, w2] at L2; rw [o3, w3] at L3; rw [o4, w4] at L4; rw [o5, w5] at L5; rw [o6, w6] at L6; rw [o7, w7] at L7; rw [o8, w8] at L8
  obtain ⟨ta, ba, da, hA⟩ := Z.real
  refine ⟨hb, hl, h3b.mp hb3, ?_, k, ta, ba, da, c.val, q.val, hA, near, ?_, ?_, ?_, ?_, ?_, ?_, L8, ?_, ?_⟩
  · have := near 4 (by norm_num); rw [hA.a4, sub_zero] at this; exact this
  · exact L2.congr fun j j1 j2 => by
      rw [f8 _ (by omega), f7 _ (by omega), f6 _ (by omega), f5 _ (by omega), f4 _ (by omega), f3 _ (by omega)]
  · exact L3.congr fun j j1 j2 => by rw [f8 _ (by omega), f7 _ (by omega), f6 _ (by omega), f5 _ (by omega), f4 _ (by omega)]
  · exact L4.congr fun j j1 j2 => by rw [f8 _ (by omega), f7 _ (by omega), f6 _ (by omega), f5 _ (by omega)]
  · exact L5.congr fun j j1 j2 => by rw [f8 _ (by omega), f7 _ (by omega), f6 _ (by omega)]
  · exact L6.congr fun j j1 j2 => by rw [f8 _ (by omega), f7 _ (by omega)]
  · exact L7.congr fun j j1 j2 => by rw [f8 _ (by omega)]
  · rw [← (by omega : k.up34.val = anc k 4 + lad l 4 4 - (anc k 3 + lad l 3 4)), ← (by omega : k.up23.val = anc k 3 + lad l 3 4 - (anc k 2 + lad l 2 4))]
    exact hc
  · rw [← (by omega : k.up12.val = anc k 2 + lad l 2 6 - (anc k 1 + lad l 1 6)), ← (by omega : k.up23.val = anc k 3 + lad l 3 4 - (anc k 2 + lad l 2 4))]
    exact hq

end

end Tuning
