import Tuning.Span

/-! # The register mix
A temperament octave whose 4th partials widen by a steady factor, then every key outward from a weighted mix of intervals to the keys
already set, then six rounds that calm the widths. Whatever the strings, the code either refuses or does exactly these steps. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-! ## The tables -/

/-- Interval k of the mix: how many semitones, which partial of the lower key, which of the upper; and its weight at key n. -/
def mj (k : ℕ) : ℕ := (((tables.MIXED.val[k]!).val)[0]!).val
def mp (k : ℕ) : ℕ := (((tables.MIXED.val[k]!).val)[1]!).val
def mq (k : ℕ) : ℕ := (((tables.MIXED.val[k]!).val)[2]!).val
def mw (n k : ℕ) : ℤ := (((tables.MIX.val[n]!).val)[k]!).val

theorem mixed_table : ∀ k < 8, (12 ≤ mj k ∧ mj k ≤ 24) ∧ (1 ≤ mp k ∧ mp k ≤ 64) ∧ (1 ≤ mq k ∧ mq k ≤ 64) := by
  unfold mj mp mq; simp only [global_simps]; decide

set_option maxHeartbeats 2000000 in
/-- Every key's weights are not negative and add up to the whole. -/
theorem mix_table : ∀ n < 88, (∀ k < 8, 0 ≤ mw n k ∧ mw n k ≤ 3600) ∧ ∑ k ∈ Finset.range 8, mw n k = 3600 := by
  unfold mw; simp only [global_simps]; decide +kernel

/-! ## Interval k at key n -/

/-- The exact width of interval k at key n on a curve y: against the key below (up) or above. -/
def wk (b : Array U64 88#usize) (y : ℕ → ℝ) (n k : ℕ) (up : Bool) : ℝ :=
  if up then widthR b y (n - mj k) n (mp k) (mq k) else widthR b y n (n + mj k) (mp k) (mq k)

/-- Where key n makes that width zero. -/
def wishR (b : Array U64 88#usize) (y : ℕ → ℝ) (n k : ℕ) (up : Bool) : ℝ :=
  if up then y (n - mj k) + pOff (bA b (n - mj k)) ((mp k : ℝ) ^ 2) + centsR (mp k) (mq k) - 100 * mj k - pOff (bA b n) ((mq k : ℝ) ^ 2)
  else y (n + mj k) + pOff (bA b (n + mj k)) ((mq k : ℝ) ^ 2) + 100 * mj k - centsR (mp k) (mq k) - pOff (bA b n) ((mp k : ℝ) ^ 2)

theorem wk_eq (b : Array U64 88#usize) (y : ℕ → ℝ) (n k : ℕ) (up : Bool) (h : up = true → mj k ≤ n) :
    wk b y n k up = if up then y n - wishR b y n k up else wishR b y n k up - y n := by
  cases up
  · simp only [wk, wishR, widthR, Bool.false_eq_true, ite_false]; push_cast; ring
  · simp only [wk, wishR, widthR, ite_true]; rw [Nat.cast_sub (h rfl)]; ring

theorem mixed_get {k : Usize} (_hk : k.val < 8) {v : Array U64 3#usize} (hv : v = tables.MIXED.val[k.val]!) :
    ∀ h : v.val.length = 3, (v.val[0]).val = mj k.val ∧ (v.val[1]).val = mp k.val ∧ (v.val[2]).val = mq k.val := by
  intro h
  unfold mj mp mq
  rw [← hv, get_eq (by omega), get_eq (by omega), get_eq (by omega)]
  exact ⟨rfl, rfl, rfl⟩

/-- `wish`: the place it gives key n makes that interval beatless, to 3.7 units. -/
@[step]
theorem wish_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n k : Usize) (up : Bool) (hb : Fine b) (hx : InRange x)
    (hn : n.val < 88) (hk : k.val < 8) (h : if up then mj k.val ≤ n.val else n.val + mj k.val < 88) :
    mix.wish b x n k up ⦃ (r : I64) => |r.val| ≤ 2 ^ 50 ∧ |(r.val : ℝ) - wishR b (cen x) n.val k.val up * 2 ^ 32| < 3.7 ⦄ := by
  unfold mix.wish
  have hC := CENT_val
  have hl1 : tables.MIXED.val.length = 8 := by simp
  have hlx : x.val.length = 88 := by simp
  have hlb : b.val.length = 88 := by simp
  obtain ⟨⟨j1, j2⟩, ⟨p1, p2⟩, q1, q2⟩ := mixed_table k.val hk
  step as ⟨v, hv⟩
  have hlv : v.val.length = 3 := by simp
  obtain ⟨g0, g1, g2⟩ := mixed_get hk (by rw [hv, get_eq]) hlv
  step as ⟨i, hi⟩
  have hi' : i.val = mj k.val := by rw [hi]; exact g0
  step as ⟨j, hj⟩
  rw [hi'] at hj
  cases up
  · simp only [Bool.false_eq_true, ite_false] at h ⊢
    step as ⟨i1, h1⟩
    have h1' : i1.val = n.val + mj k.val := by rw [h1, hj]
    step as ⟨i2, h2⟩
    have h2' : i2.val = ent x (n.val + mj k.val) := by rw [h2, ent_get _ _ (by omega)]; simp only [h1']
    have hx2 := abs_le.mp (hx (n.val + mj k.val) h)
    rw [← h2'] at hx2
    step as ⟨i3, h3⟩
    have h3' : i3 = b.val[n.val + mj k.val]! := by rw [h3, get_eq (by omega)]; simp only [h1']
    have hb3 : i3.val ≤ 2 ^ 48 := by rw [h3']; exact hb _ h
    step as ⟨i4, h4⟩
    have h4' : i4.val = mq k.val := by rw [h4]; exact g2
    step as ⟨i5, a1, a2⟩
    have a1' := abs_lt.mp a1
    step as ⟨i6, h6⟩
    step as ⟨i7, h7⟩
    step as ⟨i8, h8⟩
    step as ⟨i9, h9⟩
    have h9' : i9.val = (mj k.val : ℤ) * 100 * 2 ^ 32 := by rw [h9, h8, h7, hC, hj]
    step as ⟨i10, h10⟩
    step as ⟨i11, h11⟩
    have h11' : i11.val = mp k.val := by rw [h11]; exact g1
    step as ⟨i12, c1, c2⟩
    have c1' := abs_lt.mp c1
    step as ⟨i13, h13⟩
    step as ⟨i14, h14⟩
    have h14' : i14 = b.val[n.val]! := by rw [h14, get_eq]
    have hb14 : i14.val ≤ 2 ^ 48 := by rw [h14']; exact hb _ hn
    step as ⟨i15, d1, d2⟩
    have d1' := abs_lt.mp d1
    step as ⟨r, hr⟩
    have hrv : r.val = ent x (n.val + mj k.val) + i5.val + (mj k.val : ℤ) * 100 * 2 ^ 32 - i12.val - i15.val := by
      rw [hr, h13, h10, h6, h2', h9']
    refine ⟨by rw [abs_le]; constructor <;> omega, ?_⟩
    rw [h4', h11'] at c2
    rw [h4'] at a2
    rw [h11'] at d2
    rw [hrv]; simp only [wishR, Bool.false_eq_true, ite_false]; unfold cen bA; rw [← h3', ← h14']; push_cast
    have e : (ent x (n.val + mj k.val) : ℝ) / 2 ^ 32 * 2 ^ 32 = ent x (n.val + mj k.val) := by field_simp
    rw [abs_lt] at a2 c2 d2 ⊢
    constructor <;> linarith [a2.1, a2.2, c2.1, c2.2, d2.1, d2.2]
  · simp only [ite_true] at h ⊢
    step as ⟨i1, h1, h1a⟩
    have h1' : i1.val = n.val - mj k.val := by omega
    step as ⟨i2, h2⟩
    have h2' : i2.val = ent x (n.val - mj k.val) := by rw [h2, ent_get _ _ (by omega)]; simp only [h1']
    have hx2 := abs_le.mp (hx (n.val - mj k.val) (by omega))
    rw [← h2'] at hx2
    step as ⟨i3, h3⟩
    have h3' : i3 = b.val[n.val - mj k.val]! := by rw [h3, get_eq (by omega)]; simp only [h1']
    have hb3 : i3.val ≤ 2 ^ 48 := by rw [h3']; exact hb _ (by omega)
    step as ⟨i4, h4⟩
    have h4' : i4.val = mp k.val := by rw [h4]; exact g1
    step as ⟨i5, a1, a2⟩
    have a1' := abs_lt.mp a1
    step as ⟨i6, h6⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = mq k.val := by rw [h7]; exact g2
    step as ⟨i8, c1, c2⟩
    have c1' := abs_lt.mp c1
    step as ⟨i9, h9⟩
    step as ⟨i10, h10⟩
    step as ⟨i11, h11⟩
    step as ⟨i12, h12⟩
    have h12' : i12.val = (mj k.val : ℤ) * 100 * 2 ^ 32 := by rw [h12, h11, h10, hC, hj]
    step as ⟨i13, h13⟩
    step as ⟨i14, h14⟩
    have h14' : i14 = b.val[n.val]! := by rw [h14, get_eq]
    have hb14 : i14.val ≤ 2 ^ 48 := by rw [h14']; exact hb _ hn
    step as ⟨i15, d1, d2⟩
    have d1' := abs_lt.mp d1
    step as ⟨r, hr⟩
    have hrv : r.val = ent x (n.val - mj k.val) + i5.val + i8.val - (mj k.val : ℤ) * 100 * 2 ^ 32 - i15.val := by
      rw [hr, h13, h9, h6, h2', h12']
    refine ⟨by rw [abs_le]; constructor <;> omega, ?_⟩
    rw [h4', h7'] at c2
    rw [h4'] at a2
    rw [h7'] at d2
    rw [hrv]; simp only [wishR, ite_true]; unfold cen bA; rw [← h3', ← h14']; push_cast
    have e : (ent x (n.val - mj k.val) : ℝ) / 2 ^ 32 * 2 ^ 32 = ent x (n.val - mj k.val) := by field_simp
    rw [abs_lt] at a2 c2 d2 ⊢
    constructor <;> linarith [a2.1, a2.2, c2.1, c2.2, d2.1, d2.2]

/-! ## One key from the mix -/

/-- Whether the other key of interval k is among those set. -/
def avail (n k : ℕ) (up : Bool) (lo hi : ℕ) : Prop := if up then lo + mj k ≤ n else n + mj k ≤ hi
instance (n k : ℕ) (up : Bool) (lo hi : ℕ) : Decidable (avail n k up lo hi) := by unfold avail; infer_instance

/-- The weight interval k has at key n when keys lo and up (or up to hi) are set. -/
def qW (n k : ℕ) (up : Bool) (lo hi : ℕ) : ℤ := if avail n k up lo hi then mw n k else 0

theorem qW_range {n k : ℕ} (up : Bool) (lo hi : ℕ) (hn : n < 88) (hk : k < 8) : 0 ≤ qW n k up lo hi ∧ qW n k up lo hi ≤ 3600 := by
  unfold qW; split
  · exact (mix_table n hn).1 k hk
  · norm_num

theorem mix_get (n k : Usize) (hn : n.val < 88) (hk : k.val < 8) :
    (do let a1 ← Array.index_usize tables.MIX n
        Array.index_usize a1 k) ⦃ (r : I64) => r.val = mw n.val k.val ⦄ := by
  have hl : tables.MIX.val.length = 88 := by simp
  step as ⟨a, ha⟩
  have hla : a.val.length = 8 := by simp
  step as ⟨r, hr⟩
  unfold mw; rw [get_eq (by omega : n.val < tables.MIX.val.length), ← ha, get_eq (by omega), hr]

@[step]
theorem mix_weight_spec (n k : Usize) (up : Bool) (lo hi : Usize) (hn : n.val < 88) (hk : k.val < 8) (hlo : lo.val < 88) :
    mix.weight n k up lo hi ⦃ (r : I64) => r.val = qW n.val k.val up lo.val hi.val ⦄ := by
  unfold mix.weight mix.there
  have hl1 : tables.MIXED.val.length = 8 := by simp
  obtain ⟨⟨j1, j2⟩, _, _⟩ := mixed_table k.val hk
  step as ⟨v, hv⟩
  have hlv : v.val.length = 3 := by simp
  obtain ⟨g0, _, _⟩ := mixed_get hk (by rw [hv, get_eq]) hlv
  step as ⟨i, hi1⟩
  have hi' : i.val = mj k.val := by rw [hi1]; exact g0
  step as ⟨j, hj⟩
  rw [hi'] at hj
  have fin : ∀ B : Bool, (B = true ↔ avail n.val k.val up lo.val hi.val) →
      (if B then (do let a1 ← Array.index_usize tables.MIX n
                     Array.index_usize a1 k) else ok 0#i64) ⦃ (r : I64) => r.val = qW n.val k.val up lo.val hi.val ⦄ := by
    intro B hB
    unfold qW
    split
    · rename_i h; rw [ite_eq_left (hB.mp h)]; exact mix_get n k hn hk
    · rename_i h; rw [ite_eq_right (fun h2 => h (hB.mpr h2))]; simp
  cases up
  · simp only [Bool.false_eq_true, ite_false]
    step as ⟨i1, h1⟩
    apply fin; unfold avail; simp only [Bool.false_eq_true, ite_false, decide_eq_true_eq]; scalar_tac
  · simp only [ite_true]
    step as ⟨i1, h1⟩
    apply fin; unfold avail; simp only [ite_true, decide_eq_true_eq]; scalar_tac

theorem avail_ok {n k : ℕ} {up : Bool} {lo hi : ℕ} (h : avail n k up lo hi) (hhi : hi < 88) :
    if up then mj k ≤ n else n + mj k < 88 := by
  unfold avail at h; cases up
  · simp only [Bool.false_eq_true, ite_false] at h ⊢; omega
  · simp only [ite_true] at h ⊢; omega

theorem mul_err {q r : ℤ} {R e : ℝ} (hq : 0 ≤ q) (h : |(r : ℝ) - R| ≤ e) : |((q * r : ℤ) : ℝ) - q * R| ≤ q * e := by
  have hqR : (0 : ℝ) ≤ q := by exact_mod_cast hq
  push_cast; rw [← mul_sub, abs_mul, abs_of_nonneg hqR]; exact mul_le_mul_of_nonneg_left h hqR

@[step]
theorem weighted_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n k : Usize) (up : Bool) (q : I64) (lo hi : ℕ) (hb : Fine b)
    (hx : InRange x) (hn : n.val < 88) (hk : k.val < 8) (hhi : hi < 88) (hq : q.val = qW n.val k.val up lo hi) :
    mix.weighted b x n k up q ⦃ (r : I128) => |r.val| ≤ q.val * 2 ^ 50 ∧
      |(r.val : ℝ) - q.val * (wishR b (cen x) n.val k.val up * 2 ^ 32)| ≤ (q.val : ℝ) * 3.7 ⦄ := by
  unfold mix.weighted
  obtain ⟨q0, q1⟩ := qW_range (n := n.val) up lo hi hn hk
  rw [← hq] at q0 q1
  split
  · rename_i h; subst h; simp
  · rename_i h
    have hne : q.val ≠ 0 := by scalar_tac
    have hav : avail n.val k.val up lo hi := by
      by_contra hc; apply hne; rw [hq]; unfold qW; rw [ite_eq_right hc]
    step as ⟨i, h1⟩
    step with wish_spec b x n k up hb hx hn hk (avail_ok hav hhi) as ⟨i1, a1, a2⟩
    have a1' := abs_le.mp a1
    step as ⟨i2, h2⟩
    have hp : |i.val * i2.val| ≤ q.val * 2 ^ 50 := by
      rw [h1, h2, abs_mul, abs_of_nonneg q0]; exact mul_le_mul_of_nonneg_left a1 q0
    have hp' := abs_le.mp hp
    step as ⟨r, hr⟩
    refine ⟨by rw [hr]; exact hp, ?_⟩
    rw [hr, h1, h2]; exact mul_err q0 a2.le

theorem place_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (up : Bool) (lo hi : Usize) (s : I128) (w : I64) (k : Usize)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) (hlo : lo.val < 88) (hhi : hi.val < 88) (hk : k.val ≤ 8)
    (hw : w.val = ∑ i ∈ Finset.range k.val, qW n.val i up lo.val hi.val) (hs : |s.val| ≤ w.val * 2 ^ 50)
    (hs2 : |(s.val : ℝ) - ∑ i ∈ Finset.range k.val, (qW n.val i up lo.val hi.val : ℝ) * (wishR b (cen x) n.val i up * 2 ^ 32)| ≤ (w.val : ℝ) * 3.7) :
    mix.place_loop b x n up lo hi s w k ⦃ (r : I128 × I64) =>
      r.2.val = ∑ i ∈ Finset.range 8, qW n.val i up lo.val hi.val ∧ |r.1.val| ≤ r.2.val * 2 ^ 50 ∧
      |(r.1.val : ℝ) - ∑ i ∈ Finset.range 8, (qW n.val i up lo.val hi.val : ℝ) * (wishR b (cen x) n.val i up * 2 ^ 32)| ≤ (r.2.val : ℝ) * 3.7 ⦄ := by
  unfold mix.place_loop
  have hwb : 0 ≤ w.val ∧ w.val ≤ 8 * 3600 := by
    rw [hw]; constructor
    · exact Finset.sum_nonneg fun i hi => (qW_range up _ _ hn (by have := Finset.mem_range.mp hi; omega)).1
    · calc _ ≤ ∑ _i ∈ Finset.range k.val, (3600 : ℤ) :=
            Finset.sum_le_sum fun i hi => (qW_range up _ _ hn (by have := Finset.mem_range.mp hi; omega)).2
        _ = k.val * 3600 := by simp
        _ ≤ _ := by have : (k.val : ℤ) ≤ 8 := by exact_mod_cast hk
                    omega
  split
  · rename_i hlt
    have hlt' : k.val < 8 := by scalar_tac
    step as ⟨q, hq⟩
    have hqr := qW_range (n := n.val) up lo.val hi.val hn hlt'
    rw [← hq] at hqr
    step with weighted_spec b x n k up q lo.val hi.val hb hx hn hlt' hhi hq as ⟨i, a1, a2⟩
    have a1' := abs_le.mp a1
    have hs' := abs_le.mp hs
    step as ⟨s1, h1⟩
    step as ⟨w1, h2⟩
    step as ⟨k1, h3⟩
    have h3' : k1.val = k.val + 1 := h3
    apply place_loop_spec b x n up lo hi s1 w1 k1 hb hx hn hlo hhi (by omega)
    · rw [h3', Finset.sum_range_succ, h2, hw, hq]
    · rw [h1, h2, abs_le]; constructor <;> omega
    · rw [h3', Finset.sum_range_succ, h1, h2, ← hq]; push_cast
      rw [abs_le] at a2 hs2 ⊢; constructor <;> linarith [a2.1, a2.2, hs2.1, hs2.2]
  · rename_i hge
    have : k.val = 8 := by scalar_tac
    rw [this] at hw hs2
    simp only [WP.spec_ok]; exact ⟨hw, hs, hs2⟩
termination_by 8 - k.val
decreasing_by omega

/-- Key n is balanced on curve y: the weighted average width of its intervals to the keys lo and up (or up to hi) is zero, to 4.7 units
of 2^-32 cent, and there is at least one such interval. -/
def Balanced (b : Array U64 88#usize) (y : ℕ → ℝ) (n : ℕ) (up : Bool) (lo hi : ℕ) : Prop :=
  0 < ∑ k ∈ Finset.range 8, qW n k up lo hi ∧
  |∑ k ∈ Finset.range 8, (qW n k up lo hi : ℝ) * wk b y n k up| * 2 ^ 32 ≤ 4.7 * ((∑ k ∈ Finset.range 8, qW n k up lo hi : ℤ) : ℝ)

theorem wishR_congr {b : Array U64 88#usize} {y y' : ℕ → ℝ} {n k : ℕ} {up : Bool} (h : if up then y (n - mj k) = y' (n - mj k) else y (n + mj k) = y' (n + mj k)) :
    wishR b y n k up = wishR b y' n k up := by
  cases up
  · simp only [Bool.false_eq_true, ite_false, wishR] at h ⊢; rw [h]
  · simp only [ite_true, wishR] at h ⊢; rw [h]

/-- Being balanced depends only on key n and the keys lo and up (or up to hi). -/
theorem Balanced.congr {b : Array U64 88#usize} {y y' : ℕ → ℝ} {n : ℕ} {up : Bool} {lo hi : ℕ} (H : Balanced b y n up lo hi)
    (h0 : y n = y' n) (h : ∀ m, (if up then lo ≤ m ∧ m < n else n < m ∧ m ≤ hi) → y m = y' m) : Balanced b y' n up lo hi := by
  obtain ⟨h1, h2⟩ := H
  refine ⟨h1, ?_⟩
  have e : ∑ k ∈ Finset.range 8, (qW n k up lo hi : ℝ) * wk b y' n k up = ∑ k ∈ Finset.range 8, (qW n k up lo hi : ℝ) * wk b y n k up := by
    apply Finset.sum_congr rfl
    intro k hk
    have hk := Finset.mem_range.mp hk
    by_cases ha : avail n k up lo hi
    · have hj := (mixed_table k hk).1.1
      have hu : up = true → mj k ≤ n := by
        intro hu; subst hu; unfold avail at ha; simp only [ite_true] at ha; omega
      rw [wk_eq _ _ _ _ _ hu, wk_eq _ _ _ _ _ hu, h0]
      have : wishR b y n k up = wishR b y' n k up := by
        apply wishR_congr
        unfold avail at ha
        cases up
        · simp only [Bool.false_eq_true, ite_false] at ha h ⊢; exact h _ ⟨by omega, by omega⟩
        · simp only [ite_true] at ha h ⊢; exact h _ ⟨by omega, by omega⟩
      rw [this]
    · unfold qW; rw [ite_eq_right ha]; simp
  rw [e]; exact h2

/-- `place`: gives key n a place where the mix is balanced, within an octave of equal temperament, or refuses. -/
@[step]
theorem place_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (up : Bool) (lo hi : Usize)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) (hlo : lo.val < 88) (hhi : hi.val < 88) :
    mix.place b x n up lo hi ⦃ r => ∀ v, r = some v → |v.val| ≤ 1200 * 2 ^ 32 ∧
      Balanced b (Function.update (cen x) n.val ((v.val : ℝ) / 2 ^ 32)) n.val up lo.val hi.val ⦄ := by
  unfold mix.place
  have hM := MAX_OFF_val
  apply WP.spec_bind (place_loop_spec b x n up lo hi 0#i128 0#i64 0#usize hb hx hn hlo hhi (by simp) (by simp) (by simp) (by simp))
  rintro ⟨s, w⟩ ⟨h1, h2, h3⟩
  dsimp only at h1 h2 h3
  show (if w = 0#i64 then (ok none : Result (Option I64)) else _) ⦃ _ ⦄
  split
  · simp
  · rename_i hw0
    have hwne : w.val ≠ 0 := by scalar_tac
    have hwp : 0 < w.val := by
      have : 0 ≤ w.val := by
        rw [h1]; exact Finset.sum_nonneg fun i hi => (qW_range up _ _ hn (Finset.mem_range.mp hi)).1
      omega
    step as ⟨i, hi1⟩
    step as ⟨i1, hi2⟩
    have hq : i1.val = s.val.tdiv w.val := by
      have : i1.val = s.val.tdiv i.val := by simpa using hi2
      rw [this, hi1]
    have hb1 : |i1.val| < 2 ^ 50 + 1 := by rw [hq]; apply tdiv_abs_lt hwp; rw [add_sub_cancel_right]; exact h2
    have hb1' := abs_lt.mp hb1
    step as ⟨v, hv⟩
    split
    · simp
    · step as ⟨m, hm⟩
      split
      · simp
      · simp only [WP.spec_ok]
        rintro v' ⟨⟩
        refine ⟨by rw [abs_le]; constructor <;> scalar_tac, by rw [← h1]; exact hwp, ?_⟩
        rw [← h1]
        have hwR : (0 : ℝ) < w.val := by exact_mod_cast hwp
        have t := tdiv_real s.val hwp
        rw [← hq, ← hv] at t
        set V : ℝ := (v.val : ℝ) / 2 ^ 32 with hV
        set A : ℝ := ∑ k ∈ Finset.range 8, (qW n.val k up lo.val hi.val : ℝ) * (wishR b (cen x) n.val k up * 2 ^ 32) with hA
        have wR : ∑ k ∈ Finset.range 8, (qW n.val k up lo.val hi.val : ℝ) = w.val := by rw [h1]; push_cast; rfl
        -- each width is the distance to its wish
        have e : ∀ k ∈ Finset.range 8, (qW n.val k up lo.val hi.val : ℝ) * wk b (Function.update (cen x) n.val V) n.val k up =
            (if up then 1 else -1) * ((qW n.val k up lo.val hi.val : ℝ) * V - (qW n.val k up lo.val hi.val : ℝ) * wishR b (cen x) n.val k up) := by
          intro k hk
          have hk := Finset.mem_range.mp hk
          by_cases ha : avail n.val k up lo.val hi.val
          · have hj := (mixed_table k hk).1.1
            have hu : up = true → mj k ≤ n.val := by
              intro hu; subst hu; unfold avail at ha; simp only [ite_true] at ha; omega
            rw [wk_eq _ _ _ _ _ hu, Function.update_self]
            have : wishR b (Function.update (cen x) n.val V) n.val k up = wishR b (cen x) n.val k up := by
              apply wishR_congr
              unfold avail at ha
              cases up
              · simp only [Bool.false_eq_true, ite_false] at ha ⊢; exact Function.update_of_ne (by omega) _ _
              · simp only [ite_true] at ha ⊢; exact Function.update_of_ne (by omega) _ _
            rw [this]
            cases up <;> simp <;> ring
          · unfold qW; rw [ite_eq_right ha]; simp
        rw [Finset.sum_congr rfl e, ← Finset.mul_sum, abs_mul]
        have s1 : |(if up then (1 : ℝ) else -1)| = 1 := by cases up <;> simp
        rw [s1, one_mul, Finset.sum_sub_distrib, ← Finset.sum_mul, wR]
        have e2 : ((w.val : ℝ) * V - ∑ k ∈ Finset.range 8, (qW n.val k up lo.val hi.val : ℝ) * wishR b (cen x) n.val k up) * 2 ^ 32 = w.val * v.val - A := by
          rw [sub_mul, Finset.sum_mul, hA, hV]
          congr 1
          · field_simp
          · exact Finset.sum_congr rfl fun k _ => by ring
        have e3 : |(w.val : ℝ) * v.val - A| ≤ 4.7 * w.val := by
          have t2 : |(w.val : ℝ) * v.val - s.val| ≤ w.val := by
            have : (w.val : ℝ) * v.val - s.val = w.val * (v.val - s.val / w.val) := by field_simp
            rw [this, abs_mul, abs_of_pos hwR]; nlinarith [t.le]
          rw [abs_le] at t2 h3 ⊢
          constructor <;> linarith [t2.1, t2.2, h3.1, h3.2]
        rw [← abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), ← abs_mul, e2]
        exact e3

/-! ## Outward from the temperament octave -/

theorem cen_set {x a : Array I64 88#usize} {i : Usize} {v : I64} (h : a = x.set i v) (hi : i.val < 88) :
    cen a = Function.update (cen x) i.val ((v.val : ℝ) / 2 ^ 32) := by
  funext m
  unfold cen; rw [set_ent' h hi]
  by_cases e : m = i.val
  · subst e; simp
  · rw [ite_eq_right e, Function.update_of_ne e]

theorem inRange_set {x a : Array I64 88#usize} {i : Usize} {v : I64} (h : a = x.set i v) (hi : i.val < 88) (hx : InRange x)
    (hv : |v.val| ≤ 1200 * 2 ^ 32) : InRange a := by
  intro m hm; rw [set_ent' h hi]; split
  · exact hv
  · exact hx m hm

@[step]
theorem next_down_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (i : Usize) (hb : Fine b) (hx : InRange x) :
    mix.next_down b x i ⦃ (r : Bool × Array I64 88#usize) => r.1 = true → InRange r.2 ∧
      (∀ m, (i.val ≤ 36 → m ≠ 36 - i.val) → ent r.2 m = ent x m) ∧
      (i.val ≤ 36 → Balanced b (cen r.2) (36 - i.val) false 0 (47 + i.val)) ⦄ := by
  unfold mix.next_down
  split
  · rename_i h
    have : 36 < i.val := by scalar_tac
    simp only [WP.spec_ok]
    exact fun _ => ⟨hx, fun _ _ => trivial, fun h => by omega⟩
  · rename_i h
    have h' : i.val ≤ 36 := by scalar_tac
    step as ⟨i1, h1, h1a⟩
    have h1' : i1.val = 36 - i.val := by omega
    step as ⟨i2, h2⟩
    step with place_spec b x i1 false 0#usize i2 hb hx (by omega) (by simp) (by omega) as ⟨o, ho⟩
    cases o with
    | none => simp
    | some v =>
      obtain ⟨a1, a2⟩ := ho v rfl
      have hlx : x.val.length = 88 := by simp
      simp only
      step as ⟨x1, hx1⟩
      intro _
      have h01 : i1.val < 88 := by omega
      refine ⟨inRange_set hx1 h01 hx a1, fun m hm => ?_, fun _ => ?_⟩
      · rw [set_ent' hx1 h01, ite_eq_right (by have := hm h'; omega)]
      · rw [cen_set hx1 h01, ← h1']
        have : (i2.val : ℕ) = 47 + i.val := by simpa using h2
        rw [← this]; simpa using a2

@[step]
theorem next_up_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (i : Usize) (hb : Fine b) (hx : InRange x) (hi : i.val < 40) :
    mix.next_up b x i ⦃ (r : Bool × Array I64 88#usize) => r.1 = true → InRange r.2 ∧
      (∀ m, m ≠ 48 + i.val → ent r.2 m = ent x m) ∧ Balanced b (cen r.2) (48 + i.val) true (36 - i.val) 0 ⦄ := by
  unfold mix.next_up
  apply WP.spec_bind (Pₘ := fun lo : Usize => lo.val = 36 - i.val)
  · split
    · step as ⟨lo, h1, h1a⟩; omega
    · rename_i h; have : 36 < i.val := by scalar_tac
      simp only [WP.spec_ok]; simp; omega
  · intro lo hlo
    step as ⟨i1, h1⟩
    have h1' : i1.val = 48 + i.val := by simpa using h1
    step with place_spec b x i1 true lo 0#usize hb hx (by omega) (by omega) (by simp) as ⟨o, ho⟩
    cases o with
    | none => simp
    | some v =>
      obtain ⟨a1, a2⟩ := ho v rfl
      have hlx : x.val.length = 88 := by simp
      simp only
      step as ⟨x1, hx1⟩
      intro _
      have h01 : i1.val < 88 := by omega
      refine ⟨inRange_set hx1 h01 hx a1, fun m hm => ?_, ?_⟩
      · rw [set_ent' hx1 h01, ite_eq_right (by omega)]
      · rw [cen_set hx1 h01, ← h1', ← hlo]; simpa using a2

/-- The keys up to i - 1 steps outside A3 to A4 are balanced against those nearer the middle. -/
def Outward (b : Array U64 88#usize) (y : ℕ → ℝ) (i : ℕ) : Prop :=
  ∀ j, 1 ≤ j → j < i → (j ≤ 36 → Balanced b y (36 - j) false 0 (47 + j)) ∧ Balanced b y (48 + j) true (36 - j) 0

theorem outward_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (i : Usize) (hb : Fine b) (hx : InRange x)
    (hi : 1 ≤ i.val ∧ i.val ≤ 40) (hd : Outward b (cen x) i.val) :
    mix.outward_loop b x i ⦃ (r : Bool × Array I64 88#usize) => r.1 = true → InRange r.2 ∧ Outward b (cen r.2) 40 ∧
      ∀ m, 36 ≤ m → m ≤ 48 → ent r.2 m = ent x m ⦄ := by
  unfold mix.outward_loop
  split
  · rename_i hlt
    have hlt' : i.val < 40 := by scalar_tac
    apply WP.spec_bind (next_down_spec b x i hb hx)
    rintro ⟨b1, x1⟩ H1
    cases b1 with
    | false => simp
    | true =>
      obtain ⟨r1, k1, d1⟩ := H1 rfl
      dsimp only at r1 k1 d1
      show (do let (b2, x2) ← mix.next_up b x1 i; if b2 then do let i1 ← i + 1#usize; mix.outward_loop b x2 i1 else ok (false, x2)) ⦃ _ ⦄
      apply WP.spec_bind (next_up_spec b x1 i hb r1 hlt')
      rintro ⟨b2, x2⟩ H2
      cases b2 with
      | false => simp
      | true =>
        obtain ⟨r2, k2, d2⟩ := H2 rfl
        dsimp only at r2 k2 d2
        show (do let i1 ← i + 1#usize; mix.outward_loop b x2 i1) ⦃ _ ⦄
        step as ⟨i1, h1⟩
        have h1' : i1.val = i.val + 1 := h1
        have same : ∀ m, (i.val ≤ 36 → m ≠ 36 - i.val) → m ≠ 48 + i.val → cen x m = cen x2 m := by
          intro m h2 h3; unfold cen; rw [k2 m h3, k1 m h2]
        have same2 : ∀ m, m ≠ 48 + i.val → cen x1 m = cen x2 m := by intro m h3; unfold cen; rw [k2 m h3]
        apply WP.spec_mono (outward_loop_spec b x2 i1 hb r2 (by omega) ?_)
        · intro r hr h
          obtain ⟨g1, g2, g3⟩ := hr h
          exact ⟨g1, g2, fun m m1 m2 => by rw [g3 m m1 m2, k2 m (by omega), k1 m (by omega)]⟩
        · intro j j1 j2
          by_cases e : j = i.val
          · subst e
            refine ⟨fun h36 => (d1 h36).congr (same2 _ (by omega)) fun m hm => ?_, d2⟩
            simp only [Bool.false_eq_true, ite_false] at hm; exact same2 _ (by omega)
          · obtain ⟨p1, p2⟩ := hd j j1 (by omega)
            refine ⟨fun h36 => (p1 h36).congr (same _ (by omega) (by omega)) fun m hm => ?_, p2.congr (same _ (by omega) (by omega)) fun m hm => ?_⟩
            · simp only [Bool.false_eq_true, ite_false] at hm; exact same _ (by omega) (by omega)
            · simp only [ite_true] at hm; exact same _ (by omega) (by omega)
  · rename_i hge
    have : i.val = 40 := by scalar_tac
    simp only [WP.spec_ok]
    intro _; exact ⟨hx, by rw [← this]; exact hd, fun _ _ _ => trivial⟩
termination_by 40 - i.val
decreasing_by omega

@[step]
theorem outward_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (hb : Fine b) (hx : InRange x) :
    mix.outward b x ⦃ (r : Bool × Array I64 88#usize) => r.1 = true → InRange r.2 ∧ Outward b (cen r.2) 40 ∧
      ∀ m, 36 ≤ m → m ≤ 48 → ent r.2 m = ent x m ⦄ := by
  unfold mix.outward
  exact outward_loop_spec b x 1#usize hb hx (by simp) (fun j h1 h2 => by simp at h2; omega)

/-! ## The temperament octave -/

/-- How much partial 4 of key n is stretched beyond partial 1, in cents. -/
def stretch4 (b : Array U64 88#usize) (n : ℕ) : ℝ := pOff (bA b n) ((4 : ℝ) ^ 2) - pOff (bA b n) 1

/-- c is the whole growth over the twelve steps from A3 to A4: the ratio of the two keys' `stretch4`, in cents of a ratio. When A4's is not
the larger, the steps are even. -/
def GrowthOf (b : Array U64 88#usize) (c : ℤ) : Prop :=
  ∃ p q : ℤ, |(p : ℝ) - stretch4 b 48 * 2 ^ 32| < 2.4 ∧ |(q : ℝ) - stretch4 b 36 * 2 ^ 32| < 2.4 ∧
    ((0 < q ∧ q < p ∧ |(c : ℝ) - centsR p q * 2 ^ 32| < 1.3) ∨ ((q ≤ 0 ∨ p ≤ q) ∧ c = 0))

/-- Place of the 4th partial of key n on a curve, in cents. -/
def p4 (b : Array U64 88#usize) (y : ℕ → ℝ) (n : ℕ) : ℝ := y n + pOff (bA b n) ((4 : ℝ) ^ 2)

/-- What makes a curve the plain mix, before the calming. -/
structure IsMix (b : Array U64 88#usize) (x : Array I64 88#usize) : Prop where
  /-- A4's first partial is on the reference pitch. -/
  pitch : |cen x 48 + pOff (bA b 48) 1| * 2 ^ 32 < 1.2
  /-- The 4:2 octave A3 to A4 is 0.67 cents wide. -/
  octave : |widthR b (cen x) 36 48 4 2 - 0.67| * 2 ^ 32 < 3
  /-- Between them the 4th partials go up in twelve steps, each a steady factor times the one before. -/
  steps : ∃ c, GrowthOf b c ∧ ∀ j ≤ 12, |p4 b (cen x) (36 + j) - (p4 b (cen x) 36 + (p4 b (cen x) 48 - p4 b (cen x) 36) * shareR c j)| * 2 ^ 32
    ≤ 3.5 + |p4 b (cen x) 48 - p4 b (cen x) 36| * 2 ^ 32 / 2 ^ 38
  /-- Below A3, every key's intervals up to the keys already set are beatless on the weighted average. -/
  down : ∀ j, 1 ≤ j → j ≤ 36 → Balanced b (cen x) (36 - j) false 0 (47 + j)
  /-- Above A4, the same for its intervals down. -/
  up : ∀ j, 1 ≤ j → j ≤ 39 → Balanced b (cen x) (48 + j) true (36 - j) 0
  range : InRange x

theorem offset_range (b k : U64) (hb : b.val ≤ 2 ^ 48) (hk : k.val ≤ 64) :
    curve.offset_of b k ⦃ (r : I64) => -2 ≤ r.val ∧ r.val ≤ 7801 * 2 ^ 32 ∧ |(r.val : ℝ) - pOff (bR b) (k.val ^ 2) * 2 ^ 32| < 1.2 ⦄ := by
  apply WP.spec_mono (offset_of_spec b k hb hk)
  rintro r ⟨_, h⟩
  have k1 : (k.val : ℝ) ≤ 64 := by exact_mod_cast hk
  have k0 : (0 : ℝ) ≤ k.val := Nat.cast_nonneg _
  have p1 := pOff_le b hb (k := (k.val : ℝ) ^ 2) (by positivity) (by nlinarith)
  have p0 : 0 ≤ pOff (bR b) ((k.val : ℝ) ^ 2) := pOff_nonneg (by unfold bR; positivity) (by positivity)
  have h' := abs_lt.mp h
  refine ⟨?_, ?_, h⟩
  · have : (-2 : ℝ) ≤ r.val := by nlinarith [h'.1]
    exact_mod_cast this
  · have : (r.val : ℝ) ≤ 7801 * 2 ^ 32 := by nlinarith [h'.2]
    exact_mod_cast this

theorem shareR_unit (c : ℤ) {i : ℕ} (hi : i ≤ 12) : 0 ≤ shareR c i ∧ shareR c i ≤ 1 := by
  have F := factor_pos c
  have T : 0 < ∑ j ∈ Finset.range 12, factor c ^ j := Finset.sum_pos (fun j _ => pow_pos F j) (by simp)
  constructor
  · exact div_nonneg (Finset.sum_nonneg fun j _ => (pow_pos F j).le) T.le
  · unfold shareR; rw [div_le_one T]
    exact Finset.sum_le_sum_of_subset_of_nonneg (Finset.range_mono hi) fun j _ _ => (pow_pos F j).le

theorem shareR_zero (c : ℤ) : shareR c 0 = 0 := by simp [shareR]
theorem shareR_twelve (c : ℤ) : shareR c 12 = 1 := by
  have T : 0 < ∑ j ∈ Finset.range 12, factor c ^ j := Finset.sum_pos (fun j _ => pow_pos (factor_pos c) j) (by simp)
  exact div_self T.ne'

/-- The errors of one key inside the octave, added up. -/
theorem inside_err {P P0 P12 o s z r S : ℝ} (h1 : |P - z| < 1.2) (h2 : |z - (o + s * r)| < 1) (h3 : |r - S| ≤ 1 / 2 ^ 38)
    (h4 : |o - P0| < 1.2) (h5 : |o + s - P12| < 1.2) (hS : 0 ≤ S ∧ S ≤ 1) :
    |P - (P0 + (P12 - P0) * S)| ≤ 3.5 + |P12 - P0| / 2 ^ 38 := by
  have a : |s * (r - S)| ≤ (|P12 - P0| + 2.4) * (1 / 2 ^ 38) := by
    rw [abs_mul]
    refine mul_le_mul ?_ h3 (abs_nonneg _) (by positivity)
    have e : s = (P12 - P0) + ((o + s - P12) - (o - P0)) := by ring
    calc |s| = |(P12 - P0) + ((o + s - P12) - (o - P0))| := by rw [← e]
      _ ≤ |P12 - P0| + (|o + s - P12| + |o - P0|) := (abs_add_le _ _).trans (by gcongr; exact abs_sub _ _)
      _ ≤ _ := by linarith
  have c1 : |(o - P0) * (1 - S) + (o + s - P12) * S| ≤ 1.2 := by
    rw [abs_lt] at h4 h5; rw [abs_le]
    constructor <;> nlinarith [mul_nonneg (by linarith [h4.1] : (0 : ℝ) ≤ o - P0 + 1.2) (by linarith [hS.2] : (0 : ℝ) ≤ 1 - S),
      mul_nonneg (by linarith [h4.2] : (0 : ℝ) ≤ 1.2 - (o - P0)) (by linarith [hS.2] : (0 : ℝ) ≤ 1 - S),
      mul_nonneg (by linarith [h5.1] : (0 : ℝ) ≤ o + s - P12 + 1.2) hS.1, mul_nonneg (by linarith [h5.2] : (0 : ℝ) ≤ 1.2 - (o + s - P12)) hS.1]
  have e : P - (P0 + (P12 - P0) * S) = (P - z) + (z - (o + s * r)) + s * (r - S) + ((o - P0) * (1 - S) + (o + s - P12) * S) := by ring
  rw [e]
  rw [abs_lt] at h1 h2; rw [abs_le] at a c1 ⊢
  norm_num at a ⊢
  constructor <;> linarith [h1.1, h1.2, h2.1, h2.2, a.1, a.2, c1.1, c1.2]

theorem units {a c : ℝ} (h : |a * 2 ^ 32| ≤ c) : |a| * 2 ^ 32 ≤ c := by
  rwa [abs_mul, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)] at h
theorem units_lt {a c : ℝ} (h : |a * 2 ^ 32| < c) : |a| * 2 ^ 32 < c := by
  rwa [abs_mul, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)] at h

theorem centsR_42 : centsR 4 2 = 1200 := by
  unfold centsR; rw [show (4 : ℝ) / 2 = 2 by norm_num, Real.logb_self_eq_one (by norm_num)]; norm_num

/-- `mixed`: refuses, or gives the plain mix. It refuses strings with a B above 1. -/
@[step]
theorem mixed_spec (b : Array U64 88#usize) :
    mix.mixed b ⦃ r => (∀ x, r = some x → IsMix b x) ∧ (¬ Fine b → r = none) ⦄ := by
  unfold mix.mixed
  have hlb : b.val.length = 88 := by simp
  step as ⟨ok1, hok⟩
  split
  · rename_i h1
    have hb : Fine b := hok.mp h1
    step as ⟨b48, h48⟩
    have h48' : b48 = b.val[48]! := by rw [h48, get_eq (by omega)]
    have f48 : b48.val ≤ 2 ^ 48 := by rw [h48']; exact hb 48 (by norm_num)
    step with offset_range b48 1#u64 f48 (by simp) as ⟨i1, a1, a2, a3⟩
    step as ⟨i2, h2⟩
    step as ⟨x1, hx1⟩
    have s1 := set_ent' hx1 (by simp)
    step as ⟨i3, h3⟩
    have h3' : i3.val = -i1.val := by
      have e : i3.val = ent x1 48 := by rw [h3, ent_get _ _ (by simp)]
      rw [e, s1, ite_eq_left (by simp), h2]
    step with offset_range b48 2#u64 f48 (by simp) as ⟨i4, c1, c2, c3⟩
    step as ⟨i5, h5⟩
    step as ⟨o, ho⟩
    step with offset_range b48 4#u64 f48 (by simp) as ⟨i6, d1, d2, d3⟩
    step as ⟨i7, h7⟩
    step as ⟨span, hsp⟩
    step with offset_range b48 4#u64 f48 (by simp) as ⟨i8, e1, e2, e3⟩
    step with offset_range b48 1#u64 f48 (by simp) as ⟨i9, g1, g2, g3⟩
    step as ⟨p, hp⟩
    step as ⟨b36, h36⟩
    have h36' : b36 = b.val[36]! := by rw [h36, get_eq (by omega)]
    have f36 : b36.val ≤ 2 ^ 48 := by rw [h36']; exact hb 36 (by norm_num)
    step with offset_range b36 4#u64 f36 (by simp) as ⟨i11, l1, l2, l3⟩
    step with offset_range b36 1#u64 f36 (by simp) as ⟨i12, m1, m2, m3⟩
    step as ⟨q, hq⟩
    -- the growth
    have T : ∀ (B : ℕ) (k : ℝ) (r : I64) (bb : U64), bb = b.val[B]! → |(r.val : ℝ) - pOff (bR bb) k * 2 ^ 32| < 1.2 →
        |(r.val : ℝ) - pOff (bA b B) k * 2 ^ 32| < 1.2 := by intro B k r bb hB h; unfold bA; rw [← hB]; exact h
    have n1 : ((1 : ℕ) : ℝ) ^ 2 = 1 := by norm_num
    have n2 : ((2 : ℕ) : ℝ) ^ 2 = (2 : ℝ) ^ 2 := by norm_num
    have n4 : ((4 : ℕ) : ℝ) ^ 2 = (4 : ℝ) ^ 2 := by norm_num
    rw [n1] at a3 g3 m3; rw [n2] at c3; rw [n4] at d3 e3 l3
    have a3 := abs_lt.mp (T 48 _ _ _ h48' a3)
    have g3 := abs_lt.mp (T 48 _ _ _ h48' g3)
    have c3 := abs_lt.mp (T 48 _ _ _ h48' c3)
    have d3 := abs_lt.mp (T 48 _ _ _ h48' d3)
    have e3 := abs_lt.mp (T 48 _ _ _ h48' e3)
    have l3 := abs_lt.mp (T 36 _ _ _ h36' l3)
    have m3 := abs_lt.mp (T 36 _ _ _ h36' m3)
    have hpR : |(p.val : ℝ) - stretch4 b 48 * 2 ^ 32| < 2.4 := by
      rw [hp]; push_cast; unfold stretch4; rw [abs_lt]; constructor <;> linarith [e3.1, e3.2, g3.1, g3.2]
    have hqR : |(q.val : ℝ) - stretch4 b 36 * 2 ^ 32| < 2.4 := by
      rw [hq]; push_cast; unfold stretch4; rw [abs_lt]; constructor <;> linarith [l3.1, l3.2, m3.1, m3.2]
    apply WP.spec_bind (Pₘ := fun c : I64 => GrowthOf b c.val)
    · split
      · rename_i hq0
        split
        · rename_i hpq
          have hq0' : 0 < q.val := by scalar_tac
          have hpq' : q.val < p.val := by scalar_tac
          step as ⟨i13, h13⟩
          step as ⟨i14, h14⟩
          step with cents_between_spec i13 i14 (by omega) (by omega) as ⟨c, _, hc⟩
          have r1 : ((i13.val : ℕ) : ℝ) = (p.val : ℝ) := by exact_mod_cast h13
          have r2 : ((i14.val : ℕ) : ℝ) = (q.val : ℝ) := by exact_mod_cast h14
          rw [r1, r2] at hc
          exact ⟨p.val, q.val, hpR, hqR, .inl ⟨hq0', hpq', hc⟩⟩
        · rename_i hpq
          simp only [WP.spec_ok]
          exact ⟨p.val, q.val, hpR, hqR, .inr ⟨.inr (by scalar_tac), by simp⟩⟩
      · rename_i hq0
        simp only [WP.spec_ok]
        exact ⟨p.val, q.val, hpR, hqR, .inr ⟨.inl (by scalar_tac), by simp⟩⟩
    intro c hc
    step as ⟨ot, ht1, ht2⟩
    cases ot with
    | none => simp
    | some t =>
      have hcb : |c.val| ≤ 51000000000000 := by by_contra h; exact absurd (ht2 (not_le.mp h)) (by simp)
      obtain ⟨t', e', ht⟩ := ht1 hcb
      cases e'
      simp only
      have hlt : t.val.length = 16 := by simp
      step as ⟨tot, htot⟩
      have htot' : tot.val = sh t 12 := by rw [htot, sh_get _ _ (by simp)]
      split
      · simp
      · step with offset_range b36 4#u64 f36 (by simp) as ⟨i14, u1, u2, u3⟩
        rw [n4] at u3
        have u3 := abs_lt.mp (T 36 _ _ _ h36' u3)
        step as ⟨i15, h15⟩
        step as ⟨x2, hx2⟩
        have s2 := set_ent' hx2 (by simp)
        have hov : o.val = i3.val + i4.val - 2877628088 := by rw [ho, h5]
        have hsv : span.val = i6.val - i4.val + 2877628088 := by rw [hsp, h7, hov]; ring
        have Bo : |o.val| ≤ 2 ^ 46 := by rw [abs_le]; constructor <;> omega
        have Bs : |span.val| ≤ 2 ^ 46 := by rw [abs_le]; constructor <;> omega
        have hT := ht.size
        have hTp : 0 < tot.val := by omega
        have htr : ∀ i < 12, 0 ≤ sh t i ∧ sh t i ≤ tot.val := by
          intro i hi
          have k1 := ht.up i 12 hi le_rfl
          have k0 := ht.zero
          rw [htot']
          rcases Nat.eq_zero_or_pos i with h | h
          · subst h; omega
          · have := ht.up 0 i h hi.le; omega
        step with span_up_spec b x2 36#usize 12#usize 4#u64 o span t tot hb (by simp) (by simp) (by simp) Bo Bs hTp
          (fun i hi => by have := htr i (by simpa using hi); constructor <;> omega) as ⟨x3, v1, v2⟩
        have x36 : ent x3 36 = i15.val := by rw [v1 36 (by simp), s2]; simp
        have x48 : ent x3 48 = -i1.val := by rw [v1 48 (by simp), s2, ite_eq_right (by simp), s1, ite_eq_left (by simp), h2]
        step as ⟨ok2, hr2⟩
        split
        · rename_i hh
          have hx3 : InRange x3 := hr2.mp hh
          apply WP.spec_bind (outward_spec b x3 hb hx3)
          rintro ⟨ok3, x4⟩ H4
          cases ok3 with
          | false => simp
          | true =>
            obtain ⟨w1, w2, w3⟩ := H4 rfl
            dsimp only at w1 w2 w3
            show (ok (some x4) : Result (Option (Array I64 88#usize))) ⦃ _ ⦄
            simp only [WP.spec_ok]
            refine ⟨?_, fun h => absurd hb h⟩
            rintro x' ⟨⟩
            have y36 : (ent x4 36 : ℝ) = o.val - i14.val := by rw [w3 36 (by norm_num) (by norm_num), x36, h15]; push_cast; ring
            have y48 : (ent x4 48 : ℝ) = -i1.val := by rw [w3 48 (by norm_num) (by norm_num), x48]; push_cast; ring
            have hoR : (o.val : ℝ) = -i1.val + i4.val - 2877628088 := by rw [hov, h3']; push_cast; ring
            have hsR : (span.val : ℝ) = i6.val - i4.val + 2877628088 := by rw [hsv]; push_cast; ring
            have cu : ∀ n, cen x4 n * 2 ^ 32 = ent x4 n := by intro n; unfold cen; field_simp
            refine ⟨?_, ?_, ⟨c.val, hc, ?_⟩, fun j j1 j2 => (w2 j j1 (by omega)).1 j2, fun j j1 j2 => (w2 j j1 (by omega)).2, w1⟩
            · apply units_lt; rw [add_mul, cu, y48, abs_lt]; constructor <;> linarith [a3.1, a3.2]
            · apply units_lt
              have e : (widthR b (cen x4) 36 48 4 2 - 0.67) * 2 ^ 32 = ent x4 48 - ent x4 36 + pOff (bA b 48) ((2 : ℝ) ^ 2) * 2 ^ 32
                  - pOff (bA b 36) ((4 : ℝ) ^ 2) * 2 ^ 32 - 0.67 * 2 ^ 32 := by
                rw [← cu 48, ← cu 36]; unfold widthR; push_cast; rw [centsR_42]; ring
              rw [e, y48, y36, hoR, abs_lt]
              norm_num at c3 u3 ⊢
              constructor <;> linarith [c3.1, c3.2, u3.1, u3.2]
            · intro j hj
              have P0 : |(o.val : ℝ) - p4 b (cen x4) 36 * 2 ^ 32| < 1.2 := by
                unfold p4; rw [add_mul, cu, y36, abs_lt]; constructor <;> linarith [u3.1, u3.2]
              have P12 : |(o.val : ℝ) + span.val - p4 b (cen x4) 48 * 2 ^ 32| < 1.2 := by
                unfold p4; rw [add_mul, cu, y48, hoR, hsR, abs_lt]; constructor <;> linarith [d3.1, d3.2]
              have fin : |p4 b (cen x4) (36 + j) * 2 ^ 32 - (p4 b (cen x4) 36 * 2 ^ 32 + (p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32) * shareR c.val j)|
                  ≤ 3.5 + |p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32| / 2 ^ 38 := by
                have ge : (0 : ℝ) ≤ 3.5 + |p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32| / 2 ^ 38 := by positivity
                rcases Nat.eq_zero_or_pos j with h | h
                · subst h; rw [shareR_zero]; simpa using ge
                · rcases Nat.lt_or_ge j 12 with h12 | h12
                  · obtain ⟨_, v3⟩ := v2 j h (by simpa using h12)
                    rw [n4, ← w3 (36 + j) (by omega) (by omega)] at v3
                    have hpj : p4 b (cen x4) (36 + j) * 2 ^ 32 = ent x4 (36 + j) + pOff (bA b (36 + j)) ((4 : ℝ) ^ 2) * 2 ^ 32 := by
                      unfold p4; rw [add_mul, cu]
                    rw [← hpj] at v3
                    have td := tdiv_real (span.val * sh t j) hTp
                    have hz : |(alongZ o.val span.val (sh t j) tot.val : ℝ) - (o.val + span.val * ((sh t j : ℝ) / tot.val))| < 1 := by
                      unfold alongZ; push_cast at td ⊢
                      rw [show (span.val : ℝ) * ((sh t j : ℝ) / tot.val) = (span.val : ℝ) * sh t j / tot.val by ring]
                      rw [abs_lt] at td ⊢; constructor <;> linarith [td.1, td.2]
                    have sj := ht.share j hj
                    rw [← htot'] at sj
                    exact inside_err v3 hz sj P0 P12 (shareR_unit c.val hj)
                  · have : j = 12 := by omega
                    subst this; rw [shareR_twelve]
                    have : p4 b (cen x4) (36 + 12) * 2 ^ 32 - (p4 b (cen x4) 36 * 2 ^ 32 + (p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32) * 1) = 0 := by
                      norm_num
                    rw [this, abs_zero]; exact ge
              have e : |p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32| = |p4 b (cen x4) 48 - p4 b (cen x4) 36| * 2 ^ 32 := by
                rw [← sub_mul, abs_mul, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)]
              rw [e] at fin
              apply units
              have e2 : (p4 b (cen x4) (36 + j) - (p4 b (cen x4) 36 + (p4 b (cen x4) 48 - p4 b (cen x4) 36) * shareR c.val j)) * 2 ^ 32 =
                p4 b (cen x4) (36 + j) * 2 ^ 32 - (p4 b (cen x4) 36 * 2 ^ 32 + (p4 b (cen x4) 48 * 2 ^ 32 - p4 b (cen x4) 36 * 2 ^ 32) * shareR c.val j) := by ring
              rw [e2]; exact fin
        · simp
  · rename_i h1
    simp only [WP.spec_ok]
    exact ⟨by simp, fun _ => trivial⟩

/-! ## Calming the widths -/

/-- 20 times how far the width of interval k above key n is from its neighbours' (0.15, 0.35, 0.35, 0.15), in cents. -/
def jagR (b : Array U64 88#usize) (y : ℕ → ℝ) (n k : ℕ) : ℝ :=
  let w := fun m : ℕ => widthR b y m (m + mj k) (mp k) (mq k)
  3 * w (n - 2) + 7 * w (n - 1) + 7 * w (n + 1) + 3 * w (n + 2) - 20 * w n

/-- Whether interval k ending (up) or starting on key n has two neighbours each side. -/
def insideP (n k : ℕ) (up : Bool) : Prop := if up then mj k + 2 ≤ n ∧ n + 2 < 88 else 2 ≤ n ∧ n + mj k + 2 < 88
instance (n k : ℕ) (up : Bool) : Decidable (insideP n k up) := by unfold insideP; infer_instance

/-- The weight of interval k ending (up) or starting on key n: 0 if it has no two neighbours each side. -/
def cW (n k : ℕ) (up : Bool) : ℤ := if insideP n k up then mw n k else 0

/-- How far, in cents, round `it` moves key n: the weighted sum of what its intervals are out by, over the weights (or the whole, if they
are less), a little less each round. -/
def nudgeR (b : Array U64 88#usize) (y : ℕ → ℝ) (n : ℕ) (it : ℤ) : ℝ :=
  (∑ k ∈ Finset.range 8, ((cW n k true : ℝ) * jagR b y (n - mj k) k - cW n k false * jagR b y n k)) /
    (20 * ((max 3600 (∑ k ∈ Finset.range 8, (cW n k true + cW n k false)) : ℤ) : ℝ) * it)

theorem cW_range {n k : ℕ} (up : Bool) (hn : n < 88) (hk : k < 8) : 0 ≤ cW n k up ∧ cW n k up ≤ 3600 := by
  unfold cW; split
  · exact (mix_table n hn).1 k hk
  · norm_num

@[step]
theorem calm_weight_spec (n k : Usize) (up : Bool) (hn : n.val < 88) (hk : k.val < 8) :
    mix.calm_weight n k up ⦃ (r : I64) => r.val = cW n.val k.val up ⦄ := by
  unfold mix.calm_weight mix.inside
  have hK := KEYS_val
  have hl1 : tables.MIXED.val.length = 8 := by simp
  obtain ⟨⟨j1, j2⟩, _, _⟩ := mixed_table k.val hk
  step as ⟨v, hv⟩
  have hlv : v.val.length = 3 := by simp
  obtain ⟨g0, _, _⟩ := mixed_get hk (by rw [hv, get_eq]) hlv
  step as ⟨i, hi1⟩
  have hi' : i.val = mj k.val := by rw [hi1]; exact g0
  step as ⟨j, hj⟩
  rw [hi'] at hj
  apply WP.spec_bind (Pₘ := fun B : Bool => (B = true ↔ insideP n.val k.val up))
  · unfold insideP
    cases up
    · simp only [Bool.false_eq_true, ite_false]
      split
      · step as ⟨i1, h1⟩
        step as ⟨i2, h2⟩
        simp only [decide_eq_true_eq]; scalar_tac
      · simp only [WP.spec_ok, Bool.false_eq_true, false_iff]; scalar_tac
    · simp only [ite_true]
      step as ⟨i1, h1⟩
      split
      · step as ⟨i2, h2⟩
        simp only [decide_eq_true_eq]; scalar_tac
      · simp only [WP.spec_ok, Bool.false_eq_true, false_iff]; scalar_tac
  · intro B hB
    unfold cW
    split
    · rename_i h; rw [ite_eq_left (hB.mp h)]; exact mix_get n k hn hk
    · rename_i h; rw [ite_eq_right (fun h2 => h (hB.mpr h2))]; simp

/-- `jag` is right to 148 units, which `calming` divides by 20. -/
@[step]
theorem jag_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n k : Usize) (hb : Fine b) (hx : InRange x)
    (hk : k.val < 8) (h2n : 2 ≤ n.val) (h : n.val + mj k.val + 2 < 88) :
    mix.jag b x n k ⦃ (r : I64) => |r.val| ≤ 2 ^ 53 ∧ |(r.val : ℝ) - jagR b (cen x) n.val k.val * 2 ^ 32| ≤ 148 ⦄ := by
  unfold mix.jag
  have hl1 : tables.MIXED.val.length = 8 := by simp
  obtain ⟨⟨j1, j2⟩, hp, hq⟩ := mixed_table k.val hk
  step as ⟨v, hv⟩
  have hlv : v.val.length = 3 := by simp
  obtain ⟨g0, g1, g2⟩ := mixed_get hk (by rw [hv, get_eq]) hlv
  step as ⟨i, hi1⟩
  have hi' : i.val = mj k.val := by rw [hi1]; exact g0
  step as ⟨j, hj⟩
  rw [hi'] at hj
  step as ⟨n1, a1, a1'⟩
  step as ⟨m1, a2⟩
  step as ⟨P, hP⟩
  have hP' : P.val = mp k.val := by rw [hP]; exact g1
  step as ⟨Q, hQ⟩
  have hQ' : Q.val = mq k.val := by rw [hQ]; exact g2
  have W : ∀ (N M : Usize) (m : ℕ), N.val = m → M.val = m + mj k.val → m + mj k.val < 88 →
      curve.interval_width x b N M P Q ⦃ (r : I64) => |r.val| < 2 ^ 47 ∧
        |(r.val : ℝ) - widthR b (cen x) m (m + mj k.val) (mp k.val) (mq k.val) * 2 ^ 32| < 3.7 ⦄ := by
    intro N M m h1 h2 h3
    have := interval_width_range x b N M P Q hb hx (by omega) (by omega) (by omega) (by omega)
    rw [h1, h2, hP', hQ'] at this; exact this
  step with W n1 m1 (n.val - 2) (by omega) (by omega) (by omega) as ⟨w1, b1, c1⟩
  have b1 := abs_lt.mp b1
  step as ⟨t1, d1⟩
  step as ⟨n2, a3, a3'⟩
  step as ⟨m2, a4⟩
  step with W n2 m2 (n.val - 1) (by omega) (by omega) (by omega) as ⟨w2, b2, c2⟩
  have b2 := abs_lt.mp b2
  step as ⟨t2, d2⟩
  step as ⟨t3, d3⟩
  step as ⟨n3, a5⟩
  step as ⟨m3, a6⟩
  step with W n3 m3 (n.val + 1) (by omega) (by omega) (by omega) as ⟨w3, b3, c3⟩
  have b3 := abs_lt.mp b3
  step as ⟨t4, d4⟩
  step as ⟨t5, d5⟩
  step as ⟨n4, a7⟩
  step as ⟨m4, a8⟩
  step with W n4 m4 (n.val + 2) (by omega) (by omega) (by omega) as ⟨w4, b4, c4⟩
  have b4 := abs_lt.mp b4
  step as ⟨t6, d6⟩
  step as ⟨t7, d7⟩
  step as ⟨m5, a9⟩
  step with W n m5 n.val rfl (by omega) (by omega) as ⟨w5, b5, c5⟩
  have b5 := abs_lt.mp b5
  step as ⟨t8, d8⟩
  step as ⟨r, hr⟩
  have hrv : r.val = 3 * w1.val + 7 * w2.val + 7 * w3.val + 3 * w4.val - 20 * w5.val := by
    rw [hr, d7, d5, d3, d1, d2, d4, d6, d8]
  refine ⟨by rw [abs_le]; constructor <;> omega, ?_⟩
  rw [hrv]; unfold jagR; push_cast
  rw [abs_lt] at c1 c2 c3 c4 c5; rw [abs_le]
  constructor <;> linarith [c1.1, c1.2, c2.1, c2.2, c3.1, c3.2, c4.1, c4.2, c5.1, c5.2]

@[step]
theorem strain_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n k : Usize) (up : Bool) (q : I64) (hb : Fine b)
    (hx : InRange x) (hn : n.val < 88) (hk : k.val < 8) (hq : q.val = cW n.val k.val up) :
    mix.strain b x n k up q ⦃ (r : I128) => |r.val| ≤ q.val * 2 ^ 53 ∧
      |(r.val : ℝ) - q.val * (jagR b (cen x) (if up then n.val - mj k.val else n.val) k.val * 2 ^ 32)| ≤ (q.val : ℝ) * 148 ⦄ := by
  unfold mix.strain
  obtain ⟨q0, q1⟩ := cW_range (n := n.val) up hn hk
  rw [← hq] at q0 q1
  split
  · rename_i h; subst h; simp
  · rename_i h
    have hne : q.val ≠ 0 := by scalar_tac
    have hin : insideP n.val k.val up := by
      by_contra hc; apply hne; rw [hq]; unfold cW; rw [ite_eq_right hc]
    apply WP.spec_bind (Pₘ := fun lo : Usize => lo.val = if up then n.val - mj k.val else n.val)
    · cases up
      · simp
      · simp only [ite_true]
        unfold insideP at hin; simp only [ite_true] at hin
        have hl1 : tables.MIXED.val.length = 8 := by simp
        obtain ⟨⟨j1, j2⟩, _, _⟩ := mixed_table k.val hk
        step as ⟨v, hv⟩
        have hlv : v.val.length = 3 := by simp
        obtain ⟨g0, _, _⟩ := mixed_get hk (by rw [hv, get_eq]) hlv
        step as ⟨i, hi1⟩
        have hi' : i.val = mj k.val := by rw [hi1]; exact g0
        step as ⟨j, hj⟩
        rw [hi'] at hj
        step as ⟨lo, l1, l2⟩
        omega
    · intro lo hlo
      step as ⟨i, h1⟩
      have hlo2 : 2 ≤ lo.val ∧ lo.val + mj k.val + 2 < 88 := by
        unfold insideP at hin
        cases up
        · simp only [Bool.false_eq_true, ite_false] at hin hlo; omega
        · simp only [ite_true] at hin hlo; omega
      step with jag_spec b x lo k hb hx hk hlo2.1 hlo2.2 as ⟨i1, a1, a2⟩
      have a1' := abs_le.mp a1
      step as ⟨i2, h2⟩
      have hp : |i.val * i2.val| ≤ q.val * 2 ^ 53 := by
        rw [h1, h2, abs_mul, abs_of_nonneg q0]; exact mul_le_mul_of_nonneg_left a1 q0
      have hp' := abs_le.mp hp
      step as ⟨r, hr⟩
      refine ⟨by rw [hr]; exact hp, ?_⟩
      rw [hr, h1, h2, ← hlo]; exact mul_err q0 a2

/-- What interval k does to key n, in one round. -/
def tug (b : Array U64 88#usize) (y : ℕ → ℝ) (n k : ℕ) : ℝ := (cW n k true : ℝ) * jagR b y (n - mj k) k - cW n k false * jagR b y n k

theorem calming_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (s : I128) (w : I64) (k : Usize)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) (hk : k.val ≤ 8)
    (hw : w.val = ∑ i ∈ Finset.range k.val, (cW n.val i true + cW n.val i false)) (hs : |s.val| ≤ w.val * 2 ^ 53)
    (hs2 : |(s.val : ℝ) - (∑ i ∈ Finset.range k.val, tug b (cen x) n.val i) * 2 ^ 32| ≤ (w.val : ℝ) * 148) :
    mix.calming_loop b x n s w k ⦃ (r : I128 × I64) =>
      r.2.val = ∑ i ∈ Finset.range 8, (cW n.val i true + cW n.val i false) ∧ 0 ≤ r.2.val ∧ r.2.val ≤ 57600 ∧ |r.1.val| ≤ r.2.val * 2 ^ 53 ∧
      |(r.1.val : ℝ) - (∑ i ∈ Finset.range 8, tug b (cen x) n.val i) * 2 ^ 32| ≤ (r.2.val : ℝ) * 148 ⦄ := by
  unfold mix.calming_loop
  have hwb : 0 ≤ w.val ∧ w.val ≤ k.val * 7200 := by
    rw [hw]; constructor
    · exact Finset.sum_nonneg fun i hi => by
        have h := Finset.mem_range.mp hi
        have := cW_range true hn (by omega : i < 8); have := cW_range false hn (by omega : i < 8); omega
    · calc _ ≤ ∑ _i ∈ Finset.range k.val, (7200 : ℤ) := Finset.sum_le_sum fun i hi => by
            have h := Finset.mem_range.mp hi
            have := cW_range true hn (by omega : i < 8); have := cW_range false hn (by omega : i < 8); omega
        _ = k.val * 7200 := by simp
  have hk8 : (k.val : ℤ) ≤ 8 := by exact_mod_cast hk
  split
  · rename_i hlt
    have hlt' : k.val < 8 := by scalar_tac
    step as ⟨q, hq⟩
    step as ⟨r, hr⟩
    have qr := cW_range true hn hlt'
    have rr := cW_range false hn hlt'
    rw [← hq] at qr; rw [← hr] at rr
    step with strain_spec b x n k true q hb hx hn hlt' hq as ⟨i, a1, a2⟩
    have a1' := abs_le.mp a1
    have hs' := abs_le.mp hs
    step as ⟨i1, h1⟩
    step with strain_spec b x n k false r hb hx hn hlt' hr as ⟨i2, c1, c2⟩
    have c1' := abs_le.mp c1
    step as ⟨s1, h2⟩
    step as ⟨i3, h3⟩
    step as ⟨w1, h4⟩
    step as ⟨k1, h5⟩
    have h5' : k1.val = k.val + 1 := h5
    simp only [ite_true] at a2
    simp only [Bool.false_eq_true, ite_false] at c2
    apply calming_loop_spec b x n s1 w1 k1 hb hx hn (by omega)
    · rw [h5', Finset.sum_range_succ, h4, h3, hw, hq, hr]; ring
    · rw [h2, h1, h4, h3, abs_le]; constructor <;> omega
    · rw [h5', Finset.sum_range_succ, h2, h1, h4, h3]
      have e : tug b (cen x) n.val k.val = (q.val : ℝ) * jagR b (cen x) (n.val - mj k.val) k.val - r.val * jagR b (cen x) n.val k.val := by
        rw [hq, hr]; rfl
      rw [e]; push_cast
      rw [abs_le] at a2 c2 hs2 ⊢; constructor <;> linarith [a2.1, a2.2, c2.1, c2.2, hs2.1, hs2.2]
  · rename_i hge
    have : k.val = 8 := by scalar_tac
    rw [this] at hw hs2 hwb
    simp only [WP.spec_ok]; exact ⟨hw, hwb.1, by simpa using hwb.2, hs, hs2⟩
termination_by 8 - k.val
decreasing_by omega

/-- `calming`: how far key n moves in round `it`, to 8.4 units. -/
@[step]
theorem calming_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (it : I64)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) (hit : 1 ≤ it.val ∧ it.val ≤ 6) :
    mix.calming b x n it ⦃ (r : I64) => |r.val| ≤ 2 ^ 49 ∧ |(r.val : ℝ) - nudgeR b (cen x) n.val it.val * 2 ^ 32| < 8.4 ⦄ := by
  unfold mix.calming
  apply WP.spec_bind (calming_loop_spec b x n 0#i128 0#i64 0#usize hb hx hn (by simp) (by simp) (by simp) (by simp))
  rintro ⟨s, w⟩ ⟨h1, h0, h57, h2, h3⟩
  dsimp only at h1 h0 h57 h2 h3
  show (do let t ← (if w > 3600#i64 then ok w else ok 3600#i64)
           let i ← 20#i64 * t
           let i1 ← i * it
           let i2 ← lift (IScalar.cast .I128 i1)
           let i3 ← s / i2
           lift (IScalar.cast .I64 i3)) ⦃ _ ⦄
  apply WP.spec_bind (Pₘ := fun t : I64 => t.val = max 3600 w.val)
  · split
    · rename_i h; simp only [WP.spec_ok]; scalar_tac
    · rename_i h; simp only [WP.spec_ok]; scalar_tac
  intro t ht
  have ht1 : 3600 ≤ t.val ∧ w.val ≤ t.val ∧ t.val ≤ 57600 := by omega
  step as ⟨i, hi⟩
  have hm : 0 < i.val * it.val ∧ i.val * it.val ≤ 20 * 57600 * 6 := by
    rw [hi]; constructor
    · have := hit.1; have := ht1.1; positivity
    · nlinarith [hit.1, hit.2, ht1.1, ht1.2.2]
  step as ⟨i1, h4⟩
  step as ⟨i2, h5⟩
  have hi2 : i2.val = 20 * t.val * it.val := by rw [h5, h4, hi]
  have hi2p : 0 < i2.val := by rw [h5, h4]; exact hm.1
  have hle : 20 * w.val ≤ i2.val := by rw [hi2]; nlinarith [hit.1, ht1.1, ht1.2.1]
  step as ⟨i3, h6⟩
  have h6' : i3.val = s.val.tdiv i2.val := by simpa using h6
  have hb1 : |i3.val| < 2 ^ 49 + 1 := by
    rw [h6']; apply tdiv_abs_lt hi2p
    calc |s.val| ≤ w.val * 2 ^ 53 := h2
      _ ≤ _ := by omega
  have hb1' := abs_lt.mp hb1
  apply WP.spec_mono (cast_ii .I64 i3 (by constructor <;> scalar_tac))
  intro r hr
  refine ⟨by rw [abs_le]; constructor <;> omega, ?_⟩
  have td := tdiv_real s.val hi2p
  rw [← h6', ← hr] at td
  have dR : (0 : ℝ) < i2.val := by exact_mod_cast hi2p
  have e : nudgeR b (cen x) n.val it.val * 2 ^ 32 = ((∑ i ∈ Finset.range 8, tug b (cen x) n.val i) * 2 ^ 32) / i2.val := by
    unfold nudgeR
    rw [← h1, ← ht, hi2]; push_cast; unfold tug; ring
  rw [e]
  have k1 : |(s.val : ℝ) / i2.val - ((∑ i ∈ Finset.range 8, tug b (cen x) n.val i) * 2 ^ 32) / i2.val| ≤ 7.4 := by
    rw [← sub_div, abs_div, abs_of_pos dR, div_le_iff₀ dR]
    refine h3.trans ?_
    have : (20 * w.val : ℝ) ≤ i2.val := by exact_mod_cast hle
    linarith
  rw [abs_lt] at td ⊢; rw [abs_le] at k1
  constructor <;> linarith [td.1, td.2, k1.1, k1.2]

/-- y is x after round `it` of calming: A4 stays, and every other key moves by `nudgeR` worked out on x, to 8.4 units of 2^-32 cent. -/
def Calmed (b : Array U64 88#usize) (x : Array I64 88#usize) (it : ℤ) (y : Array I64 88#usize) : Prop :=
  ent y 48 = ent x 48 ∧ ∀ n < 88, n ≠ 48 → |cen y n - (cen x n + nudgeR b (cen x) n it)| * 2 ^ 32 < 8.4

theorem calm_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (it : I64) (o : Array I64 88#usize) (n : Usize)
    (hb : Fine b) (hx : InRange x) (hit : 1 ≤ it.val ∧ it.val ≤ 6) (hn : n.val ≤ 88) :
    mix.calm_loop b x it o n ⦃ (y : Array I64 88#usize) => (∀ m, m < n.val ∨ m = 48 → ent y m = ent o m) ∧
      ∀ m, n.val ≤ m → m < 88 → m ≠ 48 → |cen y m - (cen x m + nudgeR b (cen x) m it.val)| * 2 ^ 32 < 8.4 ⦄ := by
  unfold mix.calm_loop
  have hK := KEYS_val
  have hlx : x.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    apply WP.spec_bind (Pₘ := fun a : Array I64 88#usize => (∀ m, m ≠ n.val ∨ m = 48 → ent a m = ent o m) ∧
      (n.val ≠ 48 → |cen a n.val - (cen x n.val + nudgeR b (cen x) n.val it.val)| * 2 ^ 32 < 8.4))
    · split
      · rename_i hne
        have hne' : n.val ≠ 48 := by scalar_tac
        step as ⟨i, hi⟩
        have hi' : i.val = ent x n.val := by rw [hi, ent_get]
        have hxn := abs_le.mp (hx n.val hlt')
        rw [← hi'] at hxn
        step with calming_spec b x n it hb hx hlt' hit as ⟨i1, a1, a2⟩
        have a1' := abs_le.mp a1
        step as ⟨i2, h2⟩
        step as ⟨a, ha⟩
        have hsn := set_ent' ha hlt'
        refine ⟨fun m hm => ?_, fun _ => ?_⟩
        · rw [hsn, ite_eq_right (by omega)]
        · apply units_lt
          have e : (cen a n.val - (cen x n.val + nudgeR b (cen x) n.val it.val)) * 2 ^ 32 = i1.val - nudgeR b (cen x) n.val it.val * 2 ^ 32 := by
            unfold cen; rw [hsn, ite_eq_left rfl, h2, hi']; push_cast; field_simp; ring
          rw [e]; exact a2
      · rename_i hne
        have hne' : n.val = 48 := by scalar_tac
        simp only [WP.spec_ok]; exact ⟨fun _ _ => trivial, fun h => absurd hne' h⟩
    · intro a ⟨h1, h2⟩
      step as ⟨n1, hn1⟩
      have hn1' : n1.val = n.val + 1 := hn1
      apply WP.spec_mono (calm_loop_spec b x it a n1 hb hx hit (by omega))
      intro y ⟨g1, g2⟩
      constructor
      · intro m hm; rw [g1 m (by omega), h1 m (by omega)]
      · intro m m1 m2 m3
        by_cases e : m = n.val
        · subst e; unfold cen; rw [g1 _ (by omega)]; exact h2 m3
        · exact g2 m (by omega) m2 m3
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => trivial, fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

/-- `calm`: one round, all worked out from the same curve. -/
@[step]
theorem calm_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (it : I64) (hb : Fine b) (hx : InRange x)
    (hit : 1 ≤ it.val ∧ it.val ≤ 6) : mix.calm b x it ⦃ (y : Array I64 88#usize) => Calmed b x it.val y ⦄ := by
  unfold mix.calm
  apply WP.spec_mono (calm_loop_spec b x it x 0#usize hb hx hit (by simp))
  intro y ⟨g1, g2⟩
  exact ⟨g1 48 (.inr rfl), fun n h1 h2 => g2 n (by simp) h1 h2⟩

/-- Six rounds of calming, from curve x 0 to curve x 6. -/
def SixRounds (b : Array U64 88#usize) (x : ℕ → Array I64 88#usize) : Prop :=
  ∀ i < 6, Calmed b (x i) (i + 1) (x (i + 1)) ∧ InRange (x (i + 1))

theorem rounds_loop_spec (b : Array U64 88#usize) (o : Array I64 88#usize) (it : I64) (hb : Fine b) (ho : InRange o)
    (hit : 1 ≤ it.val ∧ it.val ≤ 7) (x : ℕ → Array I64 88#usize) (h0 : x (it.val.toNat - 1) = o)
    (h : ∀ i : ℕ, (i : ℤ) + 1 < it.val → Calmed b (x i) (i + 1) (x (i + 1)) ∧ InRange (x (i + 1))) :
    mix.rounds_loop b o it ⦃ r => ∀ y, r = some y → ∃ x' : ℕ → Array I64 88#usize, x' 0 = x 0 ∧ x' 6 = y ∧ SixRounds b x' ⦄ := by
  unfold mix.rounds_loop
  split
  · rename_i hle
    have hle' : it.val ≤ 6 := by scalar_tac
    step with calm_spec b o it hb ho ⟨hit.1, hle'⟩ as ⟨o1, ho1⟩
    step as ⟨ok1, hok⟩
    split
    · rename_i h1
      have hr1 := hok.mp h1
      step as ⟨it1, hi1⟩
      obtain ⟨j, hj⟩ : ∃ j : ℕ, it.val = (j : ℤ) + 1 := ⟨it.val.toNat - 1, by omega⟩
      have hj0 : it.val.toNat - 1 = j := by omega
      have hj1 : it1.val.toNat - 1 = j + 1 := by omega
      rw [hj0] at h0
      have := rounds_loop_spec b o1 it1 hb hr1 (by omega) (Function.update x (j + 1) o1) (by rw [hj1, Function.update_self]) (by
        intro i hi
        by_cases e : i = j
        · subst e
          rw [Function.update_self, Function.update_of_ne (by omega), h0, ← hj]; exact ⟨ho1, hr1⟩
        · rw [Function.update_of_ne (by omega), Function.update_of_ne (by omega)]; exact h i (by omega))
      rw [Function.update_of_ne (by omega)] at this; exact this
    · simp
  · rename_i hgt
    have h7 : it.val = 7 := by scalar_tac
    simp only [WP.spec_ok]
    rintro y ⟨⟩
    have : it.val.toNat - 1 = 6 := by omega
    rw [this] at h0
    exact ⟨x, rfl, h0, fun i hi => h i (by omega)⟩
termination_by (7 - it.val).toNat
decreasing_by omega

/-- **The register mix.** For any strings: refused, or the plain mix followed by exactly six rounds of calming, each worked out from the
curve before it; A4 never moves, and every key ends within an octave of equal temperament. -/
theorem register_mix_spec (b : Array U64 88#usize) :
    mix.register_mix b ⦃ r => (∀ y, r = some y → InRange y ∧ ∃ x : ℕ → Array I64 88#usize, IsMix b (x 0) ∧ SixRounds b x ∧ x 6 = y ∧
      ent y 48 = ent (x 0) 48) ∧ (¬ Fine b → r = none) ⦄ := by
  unfold mix.register_mix
  step as ⟨o, h1, h2⟩
  cases o with
  | none => simp
  | some x0 =>
    have hm := h1 x0 rfl
    have hb : Fine b := by by_contra h; exact absurd (h2 h) (by simp)
    unfold mix.rounds
    apply WP.spec_mono (rounds_loop_spec b x0 1#i64 hb hm.range (by simp) (fun _ => x0) rfl (by
      intro i hi; have : (1#i64).val = 1 := by simp
      omega))
    intro r hr
    refine ⟨fun y hy => ?_, fun h => absurd hb h⟩
    obtain ⟨x, e0, e6, hs⟩ := hr y hy
    refine ⟨by rw [← e6]; exact (hs 5 (by norm_num)).2, x, by rw [e0]; exact hm, hs, e6, ?_⟩
    rw [← e6]
    have := fun i hi => (hs i hi).1.1
    rw [this 5 (by norm_num), this 4 (by norm_num), this 3 (by norm_num), this 2 (by norm_num), this 1 (by norm_num), this 0 (by norm_num)]

end

end Tuning
