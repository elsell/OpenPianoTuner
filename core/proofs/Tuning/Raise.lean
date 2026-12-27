import Tuning.Curve

/-! # Pitch raise
Whatever the rule and whatever was measured: no string is ever pulled further past its target than the cap, nor by more than 38 % of
the worst reading at or below it, a flat piano is never told to go lower, and a piano at pitch is told to stay. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

theorem MAX_OFF_val : raise.MAX_OFF.val = 1200 * 2 ^ 32 := by simp [global_simps]

/-- A reading at most an octave out, the most the code accepts. -/
def InRange (d : Array I64 88#usize) : Prop := ∀ n < 88, |ent d n| ≤ 1200 * 2 ^ 32

theorem in_range_loop_spec (d : Array I64 88#usize) (i : Usize) (hi : i.val ≤ 88) (h : ∀ n < i.val, |ent d n| ≤ 1200 * 2 ^ 32) :
    raise.in_range_loop d i ⦃ (r : Bool) => r = true ↔ InRange d ⦄ := by
  unfold raise.in_range_loop
  have hK := KEYS_val
  have hM := MAX_OFF_val
  have hlen : d.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < 88 := by scalar_tac
    step as ⟨v, hv⟩
    have hv' : v.val = ent d i.val := by unfold ent; rw [hv, get_eq]
    split
    · rename_i hgt
      have : 1200 * 2 ^ 32 < v.val := by scalar_tac
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hf
      have := hf i.val hlt'
      rw [← hv', abs_le] at this; omega
    · rename_i hle
      have hle' : v.val ≤ 1200 * 2 ^ 32 := by scalar_tac
      step as ⟨m, hm⟩
      split
      · rename_i hgt
        have : v.val < -(1200 * 2 ^ 32) := by scalar_tac
        simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
        intro hf
        have := hf i.val hlt'
        rw [← hv', abs_le] at this; omega
      · rename_i hge
        have hge' : -(1200 * 2 ^ 32) ≤ v.val := by scalar_tac
        step as ⟨i2, hi2⟩
        have hi2' : i2.val = i.val + 1 := hi2
        apply in_range_loop_spec d i2 (by omega)
        intro n hn
        by_cases h1 : n < i.val
        · exact h n h1
        · have : n = i.val := by omega
          rw [this, ← hv', abs_le]; exact ⟨hge', hle'⟩
  · rename_i hge
    have : i.val = 88 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    intro n hn; exact h n (by omega)
termination_by 88 - i.val
decreasing_by omega

@[step]
theorem in_range_spec (d : Array I64 88#usize) : raise.in_range d ⦃ (r : Bool) => r = true ↔ InRange d ⦄ := by
  unfold raise.in_range
  apply in_range_loop_spec <;> simp

/-! ## Division, cutting towards zero -/

theorem tdiv_nonneg' {a d : ℤ} (hd : 0 < d) (ha : 0 ≤ a) : 0 ≤ a.tdiv d := Int.tdiv_nonneg ha hd.le
theorem tdiv_nonpos' {a d : ℤ} (hd : 0 < d) (ha : a ≤ 0) : a.tdiv d ≤ 0 := by
  have := Int.tdiv_nonneg (a := -a) (b := d) (by omega) hd.le
  rw [Int.neg_tdiv] at this; omega

theorem tdiv_abs_mul_le (a : ℤ) {d : ℤ} (hd : 0 < d) : d * |a.tdiv d| ≤ |a| := by
  have h1 : d * a.tdiv d + a.tmod d = a := Int.mul_tdiv_add_tmod a d
  rcases le_total 0 a with h | h
  · rw [abs_of_nonneg (tdiv_nonneg' hd h), abs_of_nonneg h]
    have := Int.tmod_nonneg d h; omega
  · rw [abs_of_nonpos (tdiv_nonpos' hd h), abs_of_nonpos h]
    have := Int.tmod_nonneg d (by omega : 0 ≤ -a)
    rw [Int.neg_tmod] at this
    have e : d * -a.tdiv d = -(d * a.tdiv d) := by ring
    rw [e]; omega

/-- A share p/q of a mean s/w of readings, none bigger than D, with p/q at most 38 %. -/
theorem share_le {p s w q D : ℤ} (hq : 0 < q) (hw : 0 < w) (hp : 0 ≤ p) (hs : |s| ≤ w * D) (hpq : p * 100 ≤ 38 * q) (hD : 0 ≤ D) :
    |(p * s).tdiv (q * w)| * 100 ≤ 38 * D := by
  have hqw : 0 < q * w := Int.mul_pos hq hw
  have h1 := tdiv_abs_mul_le (p * s) hqw
  rw [abs_mul, abs_of_nonneg hp] at h1
  have h2 : p * |s| ≤ p * (w * D) := mul_le_mul_of_nonneg_left hs hp
  have h3 : q * w * (|(p * s).tdiv (q * w)| * 100) ≤ q * w * (38 * D) := by
    have h4 : p * 100 * (w * D) ≤ 38 * q * (w * D) := mul_le_mul_of_nonneg_right hpq (by positivity)
    nlinarith
  exact le_of_mul_le_mul_left h3 hqw

/-- What a rule's answer r must satisfy at key n, given the readings d of the keys up to n. -/
structure Sane (d : Array I64 88#usize) (n : ℕ) (r : ℤ) : Prop where
  small : ∀ D : ℤ, (∀ m ≤ n, |ent d m| ≤ D) → |r| * 100 ≤ 38 * D
  flat : (∀ m ≤ n, ent d m ≤ 0) → 0 ≤ r
  sharp : (∀ m ≤ n, 0 ≤ ent d m) → r ≤ 0

theorem sane_share {d : Array I64 88#usize} {n : ℕ} {p s w q : ℤ} (hq : 0 < q) (hw : 0 < w) (hp : 0 ≤ p) (hpq : p * 100 ≤ 38 * q)
    (hs : ∀ D : ℤ, (∀ m ≤ n, |ent d m| ≤ D) → |s| ≤ w * D) (h1 : (∀ m ≤ n, ent d m ≤ 0) → s ≤ 0) (h2 : (∀ m ≤ n, 0 ≤ ent d m) → 0 ≤ s) :
    Sane d n (-(p * s).tdiv (q * w)) := by
  have hqw : 0 < q * w := Int.mul_pos hq hw
  refine ⟨?_, ?_, ?_⟩
  · intro D hD
    rw [abs_neg]
    exact share_le hq hw hp (hs D hD) hpq (le_trans (abs_nonneg _) (hD n le_rfl))
  · intro h; have := tdiv_nonpos' hqw (mul_nonpos_of_nonneg_of_nonpos hp (h1 h)); omega
  · intro h; have := tdiv_nonneg' hqw (mul_nonneg hp (h2 h)); omega

/-! ## The rules -/

theorem six_below_loop_spec (d : Array I64 88#usize) (n : Usize) (s : I64) (k : Usize) (hn : n.val < 88) (hk : k.val ≤ 6 ∧ k.val ≤ n.val)
    (hd : InRange d) (h0 : ∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |s.val| ≤ k.val * D)
    (h1 : (∀ m ≤ n.val, ent d m ≤ 0) → s.val ≤ 0) (h2 : (∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ s.val) :
    raise.six_below_loop d n s k ⦃ (S : I64) (K : Usize) => K.val ≤ 6 ∧ (K.val = 0 → n.val = 0) ∧
      (∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |S.val| ≤ K.val * D) ∧
      ((∀ m ≤ n.val, ent d m ≤ 0) → S.val ≤ 0) ∧ ((∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ S.val) ⦄ := by
  unfold raise.six_below_loop
  have hlen : d.val.length = 88 := by simp
  have fin : (¬ k.val < 6 ∨ ¬ k.val < n.val) → (k.val = 0 → n.val = 0) := by omega
  split
  · rename_i a1
    split
    · rename_i a2
      have a2' : k.val < n.val := by scalar_tac
      have a1' : k.val < 6 := by scalar_tac
      step as ⟨i, hi, hi'⟩
      step as ⟨i1, hi1, hi1'⟩
      have hi1v : i1.val = n.val - 1 - k.val := by rw [hi1, hi]
      step as ⟨v, hv⟩
      have hv' : v.val = ent d i1.val := by unfold ent; rw [hv, get_eq]
      have hr := hd i1.val (by omega)
      have hs := h0 (1200 * 2 ^ 32) (fun m hm => hd m (by omega))
      rw [← hv', abs_le] at hr
      rw [abs_le] at hs
      step as ⟨s1, hs1⟩
      step as ⟨k1, hk1⟩
      have hk1' : k1.val = k.val + 1 := hk1
      apply six_below_loop_spec d n s1 k1 hn (by omega) hd
      · intro D hD
        have b1 := h0 D hD
        have b2 := hD i1.val (by omega)
        rw [← hv', abs_le] at b2
        rw [abs_le] at b1 ⊢
        rw [hs1, hk1']; push_cast
        constructor <;> linarith [b1.1, b1.2, b2.1, b2.2]
      · intro h; have b1 := h1 h; have b2 := h i1.val (by omega); rw [hs1]; rw [← hv'] at b2; omega
      · intro h; have b1 := h2 h; have b2 := h i1.val (by omega); rw [hs1]; rw [← hv'] at b2; omega
    · rename_i a2
      have a2' : ¬ k.val < n.val := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨hk.1, fin (Or.inr a2'), h0, h1, h2⟩
  · rename_i a1
    have a1' : ¬ k.val < 6 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨hk.1, fin (Or.inl a1'), h0, h1, h2⟩
termination_by 6 - k.val
decreasing_by omega

@[step]
theorem six_below_spec (d : Array I64 88#usize) (n : Usize) (hn : n.val < 88) (hd : InRange d) :
    raise.six_below d n ⦃ (S : I64) (K : I64) => 0 ≤ K.val ∧ K.val ≤ 6 ∧
      (∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |S.val| ≤ K.val * D) ∧
      ((∀ m ≤ n.val, ent d m ≤ 0) → S.val ≤ 0) ∧ ((∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ S.val) ⦄ := by
  unfold raise.six_below
  apply WP.spec_bind (six_below_loop_spec d n 0#i64 0#usize hn (by simp) hd (by intro D _; simp) (by simp) (by simp))
  rintro ⟨s, k⟩ ⟨h1, _, h3, h4, h5⟩
  step as ⟨i, hi⟩
  exact ⟨by omega, by omega, by rw [hi]; exact h3, h4, h5⟩

theorem fading_loop_spec (d : Array I64 88#usize) (n : Usize) (s w : I64) (k : Usize) (hn : n.val < 88) (hk : k.val ≤ 7 ∧ k.val ≤ n.val + 1)
    (hd : InRange d) (hw : 0 ≤ w.val ∧ w.val ≤ 7 * k.val ∧ (0 < k.val → 0 < w.val))
    (h0 : ∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |s.val| ≤ w.val * D)
    (h1 : (∀ m ≤ n.val, ent d m ≤ 0) → s.val ≤ 0) (h2 : (∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ s.val) :
    raise.fading_loop d n s w k ⦃ (S : I64) (W : I64) => 0 < W.val ∧ W.val ≤ 49 ∧
      (∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |S.val| ≤ W.val * D) ∧
      ((∀ m ≤ n.val, ent d m ≤ 0) → S.val ≤ 0) ∧ ((∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ S.val) ⦄ := by
  unfold raise.fading_loop
  have hlen : d.val.length = 88 := by simp
  split
  · rename_i a1
    split
    · rename_i a2
      have a2' : k.val ≤ n.val := by scalar_tac
      have a1' : k.val < 7 := by scalar_tac
      step as ⟨i, hi⟩
      step as ⟨q, hq⟩
      have hq' : q.val = 7 - (k.val : ℤ) := by rw [hq, hi]
      step as ⟨i1, hi1, hi1'⟩
      have hi1v : i1.val = n.val - k.val := by omega
      step as ⟨v, hv⟩
      have hv' : v.val = ent d i1.val := by unfold ent; rw [hv, get_eq]
      have hr := hd i1.val (by omega)
      have hs := h0 (1200 * 2 ^ 32) (fun m hm => hd m (by omega))
      rw [← hv', abs_le] at hr
      rw [abs_le] at hs
      have hq0 : 0 < q.val ∧ q.val ≤ 7 := by constructor <;> omega
      have hqv : |q.val * v.val| ≤ 7 * (1200 * 2 ^ 32) := by
        rw [abs_mul, abs_of_pos hq0.1]; exact mul_le_mul hq0.2 (abs_le.mpr hr) (abs_nonneg _) (by norm_num)
      rw [abs_le] at hqv
      step as ⟨i3, hi3⟩
      step as ⟨s1, hs1⟩
      step as ⟨w1, hw1⟩
      step as ⟨k1, hk1⟩
      have hk1' : k1.val = k.val + 1 := hk1
      apply fading_loop_spec d n s1 w1 k1 hn (by omega) hd (by omega)
      · intro D hD
        have b1 := h0 D hD
        have b2 := hD i1.val (by omega)
        rw [← hv'] at b2
        have b3 : |q.val * v.val| ≤ q.val * D := by
          rw [abs_mul, abs_of_pos hq0.1]; exact mul_le_mul_of_nonneg_left b2 hq0.1.le
        rw [hs1, hi3, hw1, add_mul]
        exact le_trans (abs_add_le _ _) (add_le_add b1 b3)
      · intro h; have b1 := h1 h; have b2 := h i1.val (by omega); rw [hs1, hi3]; rw [← hv'] at b2
        have := mul_nonpos_of_nonneg_of_nonpos hq0.1.le b2; omega
      · intro h; have b1 := h2 h; have b2 := h i1.val (by omega); rw [hs1, hi3]; rw [← hv'] at b2
        have := mul_nonneg hq0.1.le b2; omega
    · rename_i a2
      have a2' : ¬ k.val ≤ n.val := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨hw.2.2 (by omega), by omega, h0, h1, h2⟩
  · rename_i a1
    have a1' : ¬ k.val < 7 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨hw.2.2 (by omega), by omega, h0, h1, h2⟩
termination_by 7 - k.val
decreasing_by omega

@[step]
theorem fading_spec (d : Array I64 88#usize) (n : Usize) (hn : n.val < 88) (hd : InRange d) :
    raise.fading d n ⦃ (S : I64) (W : I64) => 0 < W.val ∧ W.val ≤ 49 ∧
      (∀ D : ℤ, (∀ m ≤ n.val, |ent d m| ≤ D) → |S.val| ≤ W.val * D) ∧
      ((∀ m ≤ n.val, ent d m ≤ 0) → S.val ≤ 0) ∧ ((∀ m ≤ n.val, 0 ≤ ent d m) → 0 ≤ S.val) ⦄ := by
  unfold raise.fading
  exact fading_loop_spec d n 0#i64 0#i64 0#usize hn (by simp) hd (by simp) (by intro D _; simp) (by simp) (by simp)

@[step]
theorem tunelab_share_spec (n mb : I64) (hn : 1 ≤ n.val ∧ n.val ≤ 88) :
    raise.tunelab_share n mb ⦃ (p : I64) => 0 ≤ p.val ∧ p.val ≤ 7548 ⦄ := by
  unfold raise.tunelab_share
  step* <;> constructor <;> scalar_tac

theorem reyburn_table : ∀ n < 88, 0 ≤ ent tables.REYBURN_PCT n ∧ ent tables.REYBURN_PCT n ≤ 38 := by
  unfold ent; simp only [global_simps]; decide

@[step]
theorem reyburn_share_spec (n mb : Usize) (hn : n.val < 88) : raise.reyburn_share n mb ⦃ (p : I64) => 0 ≤ p.val ∧ p.val ≤ 38 ⦄ := by
  unfold raise.reyburn_share
  have hlen : tables.REYBURN_PCT.val.length = 88 := by simp
  step as ⟨p, hp⟩
  have hp' : p.val = ent tables.REYBURN_PCT n.val := by unfold ent; rw [hp, get_eq]
  have ht := reyburn_table n.val hn
  rw [← hp'] at ht
  step as ⟨i, hi⟩
  split
  · split
    · simp only [WP.spec_ok]; exact ht
    · simp
  · split
    · simp
    · simp only [WP.spec_ok]; exact ht

theorem own_share {d : Array I64 88#usize} {n k : ℕ} (hk : k ≤ n) {p : ℤ} (hp : 0 ≤ p) (hp2 : p ≤ 38) :
    Sane d n (-(p * ent d k).tdiv 100) := by
  have := sane_share (d := d) (n := n) (p := p) (s := ent d k) (w := 1) (q := 100) (by norm_num) (by norm_num) hp (by omega)
    (fun D hD => by rw [one_mul]; exact hD k hk) (fun h => h k hk) (fun h => h k hk)
  simpa using this

/-- Every rule is sane. -/
@[step]
theorem one_spec (rule : U8) (d : Array I64 88#usize) (n mb at' : Usize) (hn : n.val < 88) (hmb : mb.val ≤ 88) (ha : at'.val ≤ n.val)
    (hd : InRange d) : raise.one rule d n mb at' ⦃ (r : I64) => Sane d n.val r.val ⦄ := by
  have hlen : d.val.length = 88 := by simp
  have hD0 : ∀ m ≤ n.val, |ent d m| ≤ 1200 * 2 ^ 32 := fun m hm => hd m (by omega)
  unfold raise.one
  split
  · step as ⟨s, k, k0, k6, h1, h2, h3⟩
    have hs := h1 _ hD0
    split
    · rename_i hk
      simp only [WP.spec_ok]
      refine ⟨?_, by simp, by simp⟩
      intro D hD; have := le_trans (abs_nonneg _) (hD n.val le_rfl); simp; omega
    · rename_i hk
      have hk1 : 0 < k.val := by scalar_tac
      step as ⟨p, p1, p2⟩
      have hs2 : |s.val| ≤ 6 * (1200 * 2 ^ 32) := le_trans hs (by nlinarith)
      have hps : |p.val * s.val| ≤ 38 * (6 * (1200 * 2 ^ 32)) := by
        rw [abs_mul, abs_of_nonneg p1]; exact mul_le_mul p2 hs2 (abs_nonneg _) (by norm_num)
      rw [abs_le] at hps
      step as ⟨i1, hi1⟩
      step as ⟨i2, hi2⟩
      step as ⟨i3, hi3⟩
      have hi3' : i3.val = (p.val * s.val).tdiv (100 * k.val) := by
        have : i3.val = i1.val.tdiv i2.val := by simpa using hi3
        rw [this, hi1, hi2]
      have hS := sane_share (d := d) (n := n.val) (q := 100) (by norm_num) hk1 p1 (by omega) h1 h2 h3
      rw [← hi3'] at hS
      have hb := hS.small _ hD0
      rw [abs_neg] at hb
      have hb' := abs_le.mp (by omega : |i3.val| ≤ 38 * (1200 * 2 ^ 32))
      step as ⟨r, hr⟩
      rw [hr]; exact hS
  · split
    · step as ⟨s, w, w0, w1, h1, h2, h3⟩
      have hs := h1 _ hD0
      step as ⟨i, hi⟩
      step as ⟨i1, hi1⟩
      have hi1b : 1 ≤ i1.val ∧ i1.val ≤ 88 := by rw [hi1, hi]; constructor <;> omega
      step as ⟨i2, hi2⟩
      step as ⟨p, p1, p2⟩
      have hs2 : |s.val| ≤ 49 * (1200 * 2 ^ 32) := le_trans hs (by nlinarith)
      have hps : |p.val * s.val| ≤ 7548 * (49 * (1200 * 2 ^ 32)) := by
        rw [abs_mul, abs_of_nonneg p1]; exact mul_le_mul p2 hs2 (abs_nonneg _) (by norm_num)
      rw [abs_le] at hps
      step as ⟨i4, hi4⟩
      step as ⟨i5, hi5⟩
      step as ⟨i6, hi6⟩
      have hi6' : i6.val = (p.val * s.val).tdiv (20400 * w.val) := by
        have : i6.val = i4.val.tdiv i5.val := by simpa using hi6
        rw [this, hi4, hi5]
      have hS := sane_share (d := d) (n := n.val) (q := 20400) (by norm_num) w0 p1 (by omega) h1 h2 h3
      rw [← hi6'] at hS
      have hb := hS.small _ hD0
      rw [abs_neg] at hb
      have hb' := abs_le.mp (by omega : |i6.val| ≤ 38 * (1200 * 2 ^ 32))
      step as ⟨r, hr⟩
      rw [hr]; exact hS
    · split
      · step as ⟨i, hi⟩
        apply WP.spec_bind (Pₘ := fun (p : I64) => 0 ≤ p.val ∧ p.val ≤ 38)
        · split
          · simp
          · split <;> simp
        · intro p ⟨p1, p2⟩
          step as ⟨v, hv⟩
          have hv' : v.val = ent d n.val := by unfold ent; rw [hv, get_eq]
          have hb0 := hD0 n.val le_rfl
          rw [← hv'] at hb0
          have hps : |p.val * v.val| ≤ 38 * (1200 * 2 ^ 32) := by
            rw [abs_mul, abs_of_nonneg p1]; exact mul_le_mul p2 hb0 (abs_nonneg _) (by norm_num)
          rw [abs_le] at hps
          step as ⟨i2, hi2⟩
          step as ⟨i3, hi3⟩
          have hi3' : i3.val = (p.val * ent d n.val).tdiv 100 := by
            have : i3.val = i2.val.tdiv 100 := by simpa using hi3
            rw [this, hi2, hv']
          have hS := own_share (d := d) (le_refl n.val) p1 p2
          rw [← hi3'] at hS
          have hb := hS.small _ hD0
          rw [abs_neg] at hb
          have hb' := abs_le.mp (by omega : |i3.val| ≤ 38 * (1200 * 2 ^ 32))
          step as ⟨r, hr⟩
          rw [hr]; exact hS
      · split
        · step as ⟨i, hi⟩
          apply WP.spec_bind (Pₘ := fun (p : I64) => 0 ≤ p.val ∧ p.val ≤ 38)
          · split
            · step as ⟨i1, hi1⟩
              split <;> simp
            · simp
          · intro p ⟨p1, p2⟩
            step as ⟨v, hv⟩
            have hv' : v.val = ent d at'.val := by unfold ent; rw [hv, get_eq]
            have hb0 := hD0 at'.val ha
            rw [← hv'] at hb0
            have hps : |p.val * v.val| ≤ 38 * (1200 * 2 ^ 32) := by
              rw [abs_mul, abs_of_nonneg p1]; exact mul_le_mul p2 hb0 (abs_nonneg _) (by norm_num)
            rw [abs_le] at hps
            step as ⟨i2, hi2⟩
            step as ⟨i3, hi3⟩
            have hi3' : i3.val = (p.val * ent d at'.val).tdiv 100 := by
              have : i3.val = i2.val.tdiv 100 := by simpa using hi3
              rw [this, hi2, hv']
            have hS := own_share (d := d) ha p1 p2
            rw [← hi3'] at hS
            have hb := hS.small _ hD0
            rw [abs_neg] at hb
            have hb' := abs_le.mp (by omega : |i3.val| ≤ 38 * (1200 * 2 ^ 32))
            step as ⟨r, hr⟩
            rw [hr]; exact hS
        · simp only [WP.spec_ok]
          refine ⟨?_, by simp, by simp⟩
          intro D hD; have := le_trans (abs_nonneg _) (hD n.val le_rfl); simp; omega

/-! ## The cap -/

@[step]
theorem cap_spec (v c : I64) (hc : 0 ≤ c.val) :
    raise.cap v c ⦃ (r : I64) => |r.val| ≤ c.val ∧ |r.val| ≤ |v.val| ∧ (0 ≤ v.val → 0 ≤ r.val) ∧ (v.val ≤ 0 → r.val ≤ 0) ∧
      (|v.val| ≤ c.val → r.val = v.val) ⦄ := by
  unfold raise.cap
  split
  · rename_i h
    have h' : c.val < v.val := by scalar_tac
    simp only [WP.spec_ok]
    have a1 : |v.val| = v.val := abs_of_nonneg (by omega)
    have a2 : |c.val| = c.val := abs_of_nonneg hc
    refine ⟨by omega, by omega, by omega, by omega, by omega⟩
  · rename_i h
    have h' : v.val ≤ c.val := by scalar_tac
    step as ⟨i, hi⟩
    split
    · rename_i h2
      have h2' : v.val < -c.val := by scalar_tac
      simp only [WP.spec_ok]
      have a1 : |v.val| = -v.val := abs_of_nonpos (by omega)
      have a2 : |i.val| = c.val := by rw [hi, abs_neg, abs_of_nonneg hc]
      refine ⟨by omega, by omega, by omega, by omega, by omega⟩
    · rename_i h2
      have h2' : -c.val ≤ v.val := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨abs_le.mpr ⟨h2', h'⟩, le_rfl, id, id, fun _ => trivial⟩

/-- The cap that holds at key n (from 0) when the lowest plain string is mb (from 1). -/
def capAt (mb : ℕ) (cw cp : ℤ) (n : ℕ) : ℤ := if n + 1 < mb then cw else cp

@[step]
theorem limit_spec (n mb : Usize) (cw cp : I64) (hn : n.val < 88) :
    raise.limit n mb cw cp ⦃ (r : I64) => r.val = capAt mb.val cw.val cp.val n.val ⦄ := by
  unfold raise.limit capAt
  step as ⟨i, hi⟩
  have hi' : i.val = n.val + 1 := hi
  split
  · rename_i h; have : n.val + 1 < mb.val := by scalar_tac
    simp [this]
  · rename_i h; have : ¬ n.val + 1 < mb.val := by scalar_tac
    simp [this]

@[step]
theorem reads_spec (n mb at' : Usize) (hn : n.val < 88) (hmb : mb.val ≤ 88) (ha : at'.val ≤ n.val) :
    raise.reads n mb at' ⦃ (r : Usize) => r.val ≤ n.val ∧ n.val - r.val < 8 ⦄ := by
  unfold raise.reads
  step as ⟨i, hi⟩
  split
  · simp
  · step as ⟨i1, hi1⟩
    split
    · simp
    · step as ⟨i2, hi2, hi2'⟩
      split
      · simp
      · rename_i h; have : i2.val < 8 := by scalar_tac
        simp only [WP.spec_ok]; exact ⟨ha, by omega⟩

/-- What every pitch raise the code returns satisfies at each key. -/
structure SafeRaise (d : Array I64 88#usize) (mb : ℕ) (cw cp : ℤ) (o : Array I64 88#usize) (n : ℕ) : Prop where
  /-- never past the cap, which is what protects the strings -/
  capped : |ent o n| ≤ capAt mb cw cp n
  /-- never past 38 % of the worst reading at or below this key -/
  small : ∀ D : ℤ, (∀ m ≤ n, |ent d m| ≤ D) → |ent o n| * 100 ≤ 38 * D
  /-- a flat piano is never told to go lower -/
  flat : (∀ m ≤ n, ent d m ≤ 0) → 0 ≤ ent o n
  /-- a sharp piano is never told to go higher -/
  sharp : (∀ m ≤ n, 0 ≤ ent d m) → ent o n ≤ 0

theorem raise_loop_spec (rule : U8) (d : Array I64 88#usize) (mb : Usize) (cw cp : I64) (o : Array I64 88#usize) (at' n : Usize)
    (hn : n.val ≤ 88) (hmb : mb.val ≤ 88) (ha : at'.val ≤ n.val) (hd : InRange d) (h1 : 0 ≤ cw.val) (h2 : 0 ≤ cp.val)
    (ho : ∀ m < n.val, SafeRaise d mb.val cw.val cp.val o m) :
    raise.raise_loop rule d mb cw cp o at' n ⦃ (y : Array I64 88#usize) => ∀ m < 88, SafeRaise d mb.val cw.val cp.val y m ⦄ := by
  unfold raise.raise_loop
  have hK := KEYS_val
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨at1, a1, a2⟩
    step as ⟨v, hv⟩
    step as ⟨c, hc⟩
    have hc0 : 0 ≤ c.val := by rw [hc]; unfold capAt; split <;> assumption
    step as ⟨r, r1, r2, r3, r4, r5⟩
    step as ⟨a, ha'⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent o n r (by omega)
    rw [← ha'] at hs
    apply raise_loop_spec rule d mb cw cp a at1 n1 (by omega) hmb (by omega) hd h1 h2
    intro m hm
    by_cases h : m = n.val
    · subst h
      have e : ent a n.val = r.val := by rw [hs]; simp
      refine ⟨by rw [e, ← hc]; exact r1, ?_, ?_, ?_⟩
      · intro D hD; rw [e]; have := hv.small D hD; omega
      · intro h; rw [e]; exact r3 (hv.flat h)
      · intro h; rw [e]; exact r4 (hv.sharp h)
    · have e : ent a m = ent o m := by rw [hs, ite_eq_right h]
      have := ho m (by omega)
      exact ⟨by rw [e]; exact this.capped, by rw [e]; exact this.small, by rw [e]; exact this.flat, by rw [e]; exact this.sharp⟩
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact ho m (by omega)
termination_by 88 - n.val
decreasing_by omega

/-- **Pitch raise is safe**: for every rule and every set of readings within an octave, the code answers, and the answer is `SafeRaise` at
every key. It answers nothing when a cap is negative or over an octave, the break is off the keyboard, or a reading is out of range. -/
theorem raise_spec (rule : U8) (d : Array I64 88#usize) (mb : Usize) (cw cp : I64) :
    raise.raise rule d mb cw cp ⦃ r =>
      (r = none ∨ ∃ o, r = some o ∧ ∀ n < 88, SafeRaise d mb.val cw.val cp.val o n) ∧
      (InRange d → 1 ≤ mb.val → mb.val ≤ 88 → 0 ≤ cw.val → cw.val ≤ 1200 * 2 ^ 32 → 0 ≤ cp.val → cp.val ≤ 1200 * 2 ^ 32 → r ≠ none) ⦄ := by
  unfold raise.raise
  have hK := KEYS_val
  have hM := MAX_OFF_val
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  split
  · simp only [WP.spec_ok]; exact ⟨Or.inl trivial, by intros; scalar_tac⟩
  rename_i g1 g2 g3 g4 g5 g6
  step as ⟨ok1, hok⟩
  split
  · rename_i h
    have hd := hok.mp h
    apply WP.spec_bind (raise_loop_spec rule d mb cw cp (Array.repeat 88#usize 0#i64) 0#usize 0#usize (by simp) (by scalar_tac) (by simp) hd
      (by scalar_tac) (by scalar_tac) (by intro m hm; simp at hm))
    intro o ho
    simp only [WP.spec_ok]
    exact ⟨Or.inr ⟨o, rfl, ho⟩, by intros; simp⟩
  · rename_i h
    simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun h2 => absurd (hok.mpr h2) h⟩

/-- On a piano at pitch every rule says: leave it. -/
theorem raise_at_pitch {d o : Array I64 88#usize} {mb : ℕ} {cw cp : ℤ} (h : ∀ n < 88, SafeRaise d mb cw cp o n)
    (h0 : ∀ n < 88, ent d n = 0) : ∀ n < 88, ent o n = 0 := by
  intro n hn
  have := (h n hn).small 0 (fun m hm => by rw [h0 m (by omega)]; simp)
  have := abs_nonneg (ent o n)
  exact abs_eq_zero.mp (by omega)

theorem cap_all_loop_spec (v : Array I64 88#usize) (mb : Usize) (cw cp : I64) (o : Array I64 88#usize) (n : Usize) (hn : n.val ≤ 88)
    (h1 : 0 ≤ cw.val) (h2 : 0 ≤ cp.val) (ho : ∀ m < n.val, |ent o m| ≤ capAt mb.val cw.val cp.val m) :
    raise.cap_all_loop v mb cw cp o n ⦃ (y : Array I64 88#usize) => ∀ m < 88, |ent y m| ≤ capAt mb.val cw.val cp.val m ⦄ := by
  unfold raise.cap_all_loop
  have hK := KEYS_val
  have hlen : v.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    step as ⟨c, hc⟩
    have hc0 : 0 ≤ c.val := by rw [hc]; unfold capAt; split <;> assumption
    step as ⟨r, r1, r2, r3, r4, r5⟩
    step as ⟨a, ha'⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent o n r (by omega)
    rw [← ha'] at hs
    apply cap_all_loop_spec v mb cw cp a n1 (by omega) h1 h2
    intro m hm
    rw [hs]
    by_cases h : m = n.val
    · rw [ite_eq_left h, h, ← hc]; exact r1
    · rw [ite_eq_right h]; exact ho m (by omega)
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact ho m (by omega)
termination_by 88 - n.val
decreasing_by omega

/-- The same cap over offsets that come from elsewhere, such as the bridge model. -/
theorem cap_all_spec (v : Array I64 88#usize) (mb : Usize) (cw cp : I64) :
    raise.cap_all v mb cw cp ⦃ r => ∀ o, r = some o → ∀ n < 88, |ent o n| ≤ capAt mb.val cw.val cp.val n ⦄ := by
  unfold raise.cap_all
  split
  · simp
  split
  · simp
  split
  · simp
  split
  · simp
  rename_i g1 g2 g3 g4
  apply WP.spec_bind (cap_all_loop_spec v mb cw cp (Array.repeat 88#usize 0#i64) 0#usize (by simp) (by scalar_tac) (by scalar_tac)
    (by intro m hm; simp at hm))
  intro o ho
  simp only [WP.spec_ok, Option.some.injEq]
  rintro _ rfl; exact ho

/-! ## Keys that were not measured -/

/-- Was key n measured? -/
def Got (h : Array Bool 88#usize) (n : ℕ) : Prop := n < 88 ∧ h.val[n]! = true

theorem next_loop_spec (h : Array Bool 88#usize) (n i : Usize) (hi : i.val ≤ 88) (hni : n.val ≤ i.val)
    (h0 : ∀ m, n.val ≤ m → m < i.val → ¬ Got h m) :
    raise.next_loop h i ⦃ (r : Usize) => (r.val = 88 ∧ ∀ m, n.val ≤ m → ¬ Got h m) ∨ (n.val ≤ r.val ∧ Got h r.val ∧ ∀ m, n.val ≤ m → m < r.val → ¬ Got h m) ⦄ := by
  unfold raise.next_loop
  have hK := KEYS_val
  have hlen : h.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < 88 := by scalar_tac
    step as ⟨b, hb⟩
    have hb' : b = h.val[i.val]! := by rw [hb, get_eq]
    split
    · rename_i hbt
      simp only [WP.spec_ok]
      exact Or.inr ⟨hni, ⟨hlt', by rw [← hb']; exact hbt⟩, h0⟩
    · rename_i hbf
      step as ⟨i1, hi1⟩
      have hi1' : i1.val = i.val + 1 := hi1
      apply next_loop_spec h n i1 (by omega) (by omega)
      intro m h1 h2
      by_cases h3 : m = i.val
      · rw [h3]; intro ⟨_, g⟩; rw [← hb'] at g; exact hbf g
      · exact h0 m h1 (by omega)
  · rename_i hge
    have : i.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    refine Or.inl ⟨hK, ?_⟩
    intro m h1 h2
    exact h0 m h1 (by have := h2.1; omega) h2
termination_by 88 - i.val
decreasing_by omega

@[step]
theorem next_spec (h : Array Bool 88#usize) (n : Usize) (hn : n.val ≤ 88) :
    raise.next h n ⦃ (r : Usize) => (r.val = 88 ∧ ∀ m, n.val ≤ m → ¬ Got h m) ∨ (n.val ≤ r.val ∧ Got h r.val ∧ ∀ m, n.val ≤ m → m < r.val → ¬ Got h m) ⦄ := by
  unfold raise.next
  exact next_loop_spec h n n hn le_rfl (fun m h1 h2 => by omega)

theorem last_loop_spec (h : Array Bool 88#usize) (n i : Usize) (hn : n.val ≤ 88) (hni : i.val ≤ n.val)
    (h0 : ∀ m, i.val ≤ m → m < n.val → ¬ Got h m) :
    raise.last_loop h i ⦃ (r : Usize) => (r.val = 88 ∧ ∀ m < n.val, ¬ Got h m) ∨ (r.val < n.val ∧ Got h r.val) ⦄ := by
  unfold raise.last_loop
  have hK := KEYS_val
  have hlen : h.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : 0 < i.val := by scalar_tac
    step as ⟨i1, hi1, hi1'⟩
    have hi2 : i1.val = i.val - 1 := by omega
    step as ⟨b, hb⟩
    have hb' : b = h.val[i1.val]! := by rw [hb, get_eq]
    split
    · rename_i hbt
      simp only [WP.spec_ok]
      exact Or.inr ⟨by omega, by omega, by rw [← hb']; exact hbt⟩
    · rename_i hbf
      apply last_loop_spec h n i1 hn (by omega)
      intro m h1 h2
      by_cases h3 : m = i1.val
      · rw [h3]; intro ⟨_, g⟩; rw [← hb'] at g; exact hbf g
      · exact h0 m (by omega) h2
  · rename_i hge
    have : i.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    exact Or.inl ⟨hK, fun m hm => h0 m (by omega) hm⟩
termination_by i.val
decreasing_by omega

@[step]
theorem last_spec (h : Array Bool 88#usize) (n : Usize) (hn : n.val ≤ 88) :
    raise.last h n ⦃ (r : Usize) => (r.val = 88 ∧ ∀ m < n.val, ¬ Got h m) ∨ (r.val < n.val ∧ Got h r.val) ⦄ := by
  unfold raise.last
  exact last_loop_spec h n n hn le_rfl (fun m h1 h2 => by omega)

/-- A step of a/b of the way, for 0 ≤ a ≤ b, stays between the ends. -/
theorem between_ends {x y a b : ℤ} (ha : 0 ≤ a) (hab : a ≤ b) (hb : 0 < b) :
    min x y ≤ x + ((y - x) * a).tdiv b ∧ x + ((y - x) * a).tdiv b ≤ max x y := by
  have h1 := tdiv_abs_mul_le ((y - x) * a) hb
  rcases le_total x y with h | h
  · have h2 : 0 ≤ (y - x) * a := mul_nonneg (by omega) ha
    have h3 := tdiv_nonneg' hb h2
    rw [abs_of_nonneg h3, abs_of_nonneg h2] at h1
    have h4 : (y - x) * a ≤ b * (y - x) := by nlinarith
    have h5 : ((y - x) * a).tdiv b ≤ y - x := le_of_mul_le_mul_left (le_trans h1 h4) hb
    rw [min_eq_left h, max_eq_right h]; constructor <;> omega
  · have h2 : (y - x) * a ≤ 0 := mul_nonpos_of_nonpos_of_nonneg (by omega) ha
    have h3 := tdiv_nonpos' hb h2
    rw [abs_of_nonpos h3, abs_of_nonpos h2] at h1
    have h4 : -((y - x) * a) ≤ b * (x - y) := by nlinarith
    have h5 : -((y - x) * a).tdiv b ≤ x - y := le_of_mul_le_mul_left (le_trans h1 h4) hb
    rw [min_eq_right h, max_eq_left h]; constructor <;> omega

/-- What a filled key n may be: its own reading if it was measured, else something between two real readings. -/
def FilledOk (d : Array I64 88#usize) (h : Array Bool 88#usize) (n : ℕ) (v : ℤ) : Prop :=
  (Got h n → v = ent d n) ∧ ∃ i j, Got h i ∧ Got h j ∧ min (ent d i) (ent d j) ≤ v ∧ v ≤ max (ent d i) (ent d j)

@[step]
theorem filled_spec (d : Array I64 88#usize) (h : Array Bool 88#usize) (n : Usize) (hn : n.val < 88) (hd : InRange d) (h1 : ∃ m, Got h m) :
    raise.filled d h n ⦃ (v : I64) => FilledOk d h n.val v.val ⦄ := by
  unfold raise.filled
  have hK := KEYS_val
  have hlen : d.val.length = 88 := by simp
  step as ⟨hi, hhi⟩
  step as ⟨lo, hlo⟩
  split
  · rename_i e
    have e' : hi.val = n.val := by rw [e]
    have g : Got h n.val := by rw [← e']; exact (hhi.resolve_left (fun g => by omega)).2.1
    step as ⟨v, hv⟩
    have hv' : v.val = ent d n.val := by unfold ent; rw [hv, get_eq]
    exact ⟨fun _ => hv', n.val, n.val, g, g, by rw [hv']; simp, by rw [hv']; simp⟩
  · rename_i e
    have e' : hi.val ≠ n.val := by intro h2; apply e; scalar_tac
    have ng : ¬ Got h n.val := by
      rcases hhi with ⟨_, g⟩ | ⟨g1, _, g⟩
      · exact g _ le_rfl
      · exact g _ le_rfl (by omega)
    split
    · rename_i l
      have l' : lo.val = 88 := by rw [l]; exact hK
      have hg : Got h hi.val := by
        rcases hhi with ⟨_, g⟩ | ⟨_, g, _⟩
        · obtain ⟨m, hm⟩ := h1
          rcases hlo with ⟨_, g'⟩ | ⟨g', _⟩
          · rcases lt_or_ge m n.val with h3 | h3
            · exact absurd hm (g' m h3)
            · exact absurd hm (g m h3)
          · omega
        · exact g
      have := hg.1
      step as ⟨v, hv⟩
      have hv' : v.val = ent d hi.val := by unfold ent; rw [hv, get_eq]
      exact ⟨fun g => absurd g ng, hi.val, hi.val, hg, hg, by rw [hv']; simp, by rw [hv']; simp⟩
    · rename_i l
      have l' : lo.val ≠ 88 := by intro h2; apply l; scalar_tac
      have hg2 : lo.val < n.val ∧ Got h lo.val := hlo.resolve_left (fun g => l' g.1)
      have hlo88 := hg2.2.1
      split
      · step as ⟨v, hv⟩
        have hv' : v.val = ent d lo.val := by unfold ent; rw [hv, get_eq]
        exact ⟨fun g => absurd g ng, lo.val, lo.val, hg2.2, hg2.2, by rw [hv']; simp, by rw [hv']; simp⟩
      · rename_i l2
        have l2' : hi.val ≠ 88 := by intro h2; apply l2; scalar_tac
        have hg : n.val ≤ hi.val ∧ Got h hi.val := by
          have := hhi.resolve_left (fun g => l2' g.1); exact ⟨this.1, this.2.1⟩
        have hhi88 := hg.2.1
        step as ⟨x, hx⟩
        step as ⟨y, hy⟩
        have hx' : x.val = ent d lo.val := by unfold ent; rw [hx, get_eq]
        have hy' : y.val = ent d hi.val := by unfold ent; rw [hy, get_eq]
        have bx := hd lo.val hlo88
        have bY := hd hi.val hhi88
        rw [← hx', abs_le] at bx
        rw [← hy', abs_le] at bY
        step as ⟨i2, hi2⟩
        step as ⟨i3, hi3, hi3'⟩
        step as ⟨i4, hi4⟩
        have h4v : i4.val = (n.val : ℤ) - lo.val := by rw [hi4]; omega
        have hm : |i2.val * i4.val| ≤ 2400 * 2 ^ 32 * 88 := by
          rw [abs_mul]; exact mul_le_mul (abs_le.mpr ⟨by omega, by omega⟩) (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
        rw [abs_le] at hm
        step as ⟨i5, hi5⟩
        step as ⟨i6, hi6, hi6'⟩
        step as ⟨i7, hi7⟩
        have h7v : i7.val = (hi.val : ℤ) - lo.val := by rw [hi7]; omega
        have h7p : 0 < i7.val := by omega
        step as ⟨i8, hi8⟩
        have h8v : i8.val = ((ent d hi.val - ent d lo.val) * i4.val).tdiv i7.val := by
          have : i8.val = i5.val.tdiv i7.val := by simpa using hi8
          rw [this, hi5, hi2, hx', hy']
        have key := between_ends (x := ent d lo.val) (y := ent d hi.val) (a := i4.val) (b := i7.val) (by omega) (by omega) h7p
        rw [← h8v, ← hx', ← hy'] at key
        have : -(1200 * 2 ^ 32) ≤ min x.val y.val := le_min bx.1 bY.1
        have : max x.val y.val ≤ 1200 * 2 ^ 32 := max_le bx.2 bY.2
        step as ⟨r, hr⟩
        refine ⟨fun g => absurd g ng, lo.val, hi.val, hg2.2, hg.2, ?_, ?_⟩
        · rw [← hx', ← hy', hr]; exact key.1
        · rw [← hx', ← hy', hr]; exact key.2

/-- At least one key was measured. -/
def AnyGot (h : Array Bool 88#usize) : Prop := ∃ m, Got h m

theorem fill_loop_spec (d : Array I64 88#usize) (h : Array Bool 88#usize) (o : Array I64 88#usize) (n : Usize) (hn : n.val ≤ 88)
    (hd : InRange d) (h1 : ∃ m, Got h m) (ho : ∀ m < n.val, FilledOk d h m (ent o m)) :
    raise.fill_loop d h o n ⦃ (y : Array I64 88#usize) => ∀ m < 88, FilledOk d h m (ent y m) ⦄ := by
  unfold raise.fill_loop
  have hK := KEYS_val
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨v, hv⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent o n v (by omega)
    rw [← ha] at hs
    apply fill_loop_spec d h a n1 (by omega) hd h1
    intro m hm
    rw [hs]
    by_cases h2 : m = n.val
    · rw [ite_eq_left h2, h2]; exact hv
    · rw [ite_eq_right h2]; exact ho m (by omega)
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro m hm; exact ho m (by omega)
termination_by 88 - n.val
decreasing_by omega

/-- `fill`: with at least one key measured and every reading within an octave, it answers; measured keys keep their reading and every
other key gets a value between two real readings. So the filled readings are in range for `raise`. -/
theorem fill_spec (d : Array I64 88#usize) (h : Array Bool 88#usize) :
    raise.fill d h ⦃ r => (AnyGot h → InRange d → ∃ o, r = some o ∧ (∀ n < 88, FilledOk d h n (ent o n)) ∧ InRange o) ∧
      (¬ AnyGot h ∨ ¬ InRange d → r = none) ⦄ := by
  unfold raise.fill
  have hK := KEYS_val
  step as ⟨i, hi⟩
  split
  · rename_i e
    have e' : i.val = 88 := by rw [e]; exact hK
    have ng : ¬ AnyGot h := by
      rintro ⟨m, hm⟩
      rcases hi with ⟨_, g⟩ | ⟨_, g, _⟩
      · exact g m (by simp) hm
      · have := g.1; omega
    simp only [WP.spec_ok]
    exact ⟨fun g => absurd g ng, fun _ => trivial⟩
  · rename_i e
    have e' : i.val ≠ 88 := by intro h2; apply e; scalar_tac
    have hg : AnyGot h := ⟨i.val, (hi.resolve_left (fun g => e' g.1)).2.1⟩
    step as ⟨ok1, hok⟩
    split
    · rename_i h2
      have hd := hok.mp h2
      apply WP.spec_bind (fill_loop_spec d h (Array.repeat 88#usize 0#i64) 0#usize (by simp) hd hg (by intro m hm; simp at hm))
      intro o ho
      simp only [WP.spec_ok]
      refine ⟨fun _ _ => ⟨o, rfl, ho, ?_⟩, ?_⟩
      · intro n hn
        obtain ⟨_, a, b, ga, gb, l1, l2⟩ := ho n hn
        have h3 := abs_le.mp (hd a ga.1)
        have h4 := abs_le.mp (hd b gb.1)
        rw [abs_le]
        exact ⟨le_trans (le_min h3.1 h4.1) l1, le_trans l2 (max_le h3.2 h4.2)⟩
      · rintro (g | g)
        · exact absurd hg g
        · exact absurd hd g
    · rename_i h2
      simp only [WP.spec_ok]
      exact ⟨fun _ hd => absurd (hok.mpr hd) h2, fun _ => trivial⟩

end

end Tuning
