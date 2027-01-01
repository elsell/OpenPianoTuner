import Tuning.Shift

/-! # The curve
What the octave blend, the default curve until version 0.20, promises, for any strings: it never fails, A4 sounds the reference pitch, every
octave is beatless at its chosen pair of partials, and the whole curve is the exact mathematical one to a few billionths of a cent. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-- How far partial k sits above its harmonic, in cents, on a string of inharmonicity B. k2 is k squared. -/
def pOff (B k2 : ℝ) : ℝ := 600 * Real.logb 2 (1 + k2 * B)

/-- Inharmonicity as a real number. -/
def bR (b : U64) : ℝ := (b.val : ℝ) / 2 ^ 48

theorem B_ONE_val : B_ONE.val = 2 ^ 48 := by simp [global_simps]
theorem K2_ONE_val : curve.K2_ONE.val = 2 ^ 32 := by simp [global_simps]
theorem CENT_val : CENT.val = 2 ^ 32 := by simp [global_simps]
theorem KEYS_val : KEYS.val = 88 := by simp [global_simps]
theorem A4_val : A4.val = 48 := by simp [global_simps]

/-- `partial_offset` is right to 1.2 units of 2^-32 cent. -/
@[step]
theorem partial_offset_spec (b k2 : U64) (hb : b.val ≤ 2 ^ 48) (hk : k2.val ≤ 2 ^ 44) :
    curve.partial_offset b k2 ⦃ (r : I64) =>
      |r.val| < 2 ^ 45 ∧ |(r.val : ℝ) - pOff (bR b) (k2.val / 2 ^ 32) * 2 ^ 32| < 1.2 ⦄ := by
  unfold curve.partial_offset
  step as ⟨i, hi⟩
  step as ⟨i1, hi1⟩
  have hbk : b.val * k2.val ≤ 2 ^ 48 * 2 ^ 44 := Nat.mul_le_mul hb hk
  step as ⟨i2, hi2⟩
  step as ⟨i3, hi3⟩
  have hi3' : i3.val = b.val * k2.val / 2 ^ 32 := by rw [hi3, hi2, hi, hi1]; norm_num
  have hi3b : i3.val ≤ 2 ^ 60 := by
    rw [hi3']; apply Nat.div_le_of_le_mul; calc _ ≤ _ := hbk
      _ = 2 ^ 32 * 2 ^ 60 := by norm_num
  step as ⟨i4, hi4⟩
  have hB1 := B_ONE_val
  step as ⟨v, hv⟩
  have hv' : v.val = 2 ^ 48 + b.val * k2.val / 2 ^ 32 := by rw [hv, hB1, hi4, hi3']
  have hvlt : v.val < 2 ^ 61 := by omega
  have hv48 : 2 ^ 48 ≤ v.val := by rw [hv']; exact Nat.le_add_right _ _
  step as ⟨L, l0, l1, l2, l3⟩
  -- the exact value under the logarithm
  set V : ℝ := 2 ^ 48 * (1 + (k2.val / 2 ^ 32 : ℝ) * bR b) with hV
  have hVe : V = 2 ^ 48 + (b.val : ℝ) * k2.val / 2 ^ 32 := by rw [hV]; unfold bR; field_simp
  have hq1 : ((b.val * k2.val / 2 ^ 32 : ℕ) : ℝ) ≤ (b.val : ℝ) * k2.val / 2 ^ 32 := by
    have := @Nat.cast_div_le ℝ _ _ _ (b.val * k2.val) (2 ^ 32)
    simp only [Nat.cast_mul, Nat.cast_pow, Nat.cast_ofNat] at this; exact this
  have hq2 : (b.val : ℝ) * k2.val / 2 ^ 32 < ((b.val * k2.val / 2 ^ 32 : ℕ) : ℝ) + 1 := by
    have := Nat.lt_div_mul_add (a := b.val * k2.val) (b := 2 ^ 32) (by positivity)
    rw [div_lt_iff₀ (by positivity)]
    have h3 : ((b.val * k2.val : ℕ) : ℝ) < ((b.val * k2.val / 2 ^ 32 * 2 ^ 32 + 2 ^ 32 : ℕ) : ℝ) := by exact_mod_cast this
    push_cast at h3 ⊢
    linarith
  have hvR : (v.val : ℝ) = 2 ^ 48 + ((b.val * k2.val / 2 ^ 32 : ℕ) : ℝ) := by rw [hv', Nat.cast_add]; norm_num
  obtain ⟨m1, m2⟩ := logb_floor hv48 (x := V) (by rw [hVe, hvR]; linarith) (by rw [hVe, hvR]; linarith)
  have hB0 : 0 ≤ bR b := by unfold bR; positivity
  have hpos : (0 : ℝ) < 1 + (k2.val / 2 ^ 32 : ℝ) * bR b := by positivity
  have hlogV : Real.logb 2 V = 48 + pOff (bR b) (k2.val / 2 ^ 32) / 600 := by
    rw [hV, Real.logb_mul (by positivity) hpos.ne', Real.logb_pow]; unfold pOff; norm_num
  have hlog61 : Real.logb 2 v.val ≤ 61 := by
    have h1 : (v.val : ℝ) ≤ 2 ^ 61 := by exact_mod_cast hvlt.le
    have h0 : (0 : ℝ) < v.val := by rw [hvR]; positivity
    calc _ ≤ Real.logb 2 ((2 : ℝ) ^ 61) := Real.logb_le_logb_of_le (by norm_num) h0 h1
      _ = 61 := by rw [Real.logb_pow]; norm_num
  have hlog48 : 48 ≤ Real.logb 2 v.val := by
    have h1 : (2 : ℝ) ^ 48 ≤ v.val := by exact_mod_cast hv48
    calc (48 : ℝ) = Real.logb 2 ((2 : ℝ) ^ 48) := by rw [Real.logb_pow]; norm_num
      _ ≤ _ := Real.logb_le_logb_of_le (by norm_num) (by positivity) h1
  have hLhi : L.val ≤ 61 * 2 ^ 44 := by
    have : (L.val : ℝ) ≤ 61 * 2 ^ 44 := by linarith [mul_le_mul_of_nonneg_right hlog61 (by positivity : (0 : ℝ) ≤ 2 ^ 44)]
    exact_mod_cast this
  have hLlo : 48 * 2 ^ 44 - 2 ≤ L.val := by
    have : (48 * 2 ^ 44 - 2 : ℝ) ≤ L.val := by
      have := mul_le_mul_of_nonneg_right hlog48 (by positivity : (0 : ℝ) ≤ 2 ^ 44)
      norm_num at this l3 ⊢; linarith
    exact_mod_cast this
  step as ⟨i6, hi6⟩
  step as ⟨i7, hi7⟩
  step as ⟨r, hr⟩
  have hr' : r.val = (i7.val).tdiv 512 := by simpa using hr
  have hi7' : i7.val = (L.val - 48 * 2 ^ 44) * 75 := by rw [hi7, hi6]; norm_num
  constructor
  · rw [hr', hi7']
    apply tdiv_abs_lt (by norm_num)
    rw [abs_le]; constructor <;> omega
  · have h := tdiv_real i7.val (d := 512) (by norm_num)
    rw [← hr', hi7'] at h
    push_cast at h
    have e : pOff (bR b) (k2.val / 2 ^ 32) = 600 * (Real.logb 2 V - 48) := by rw [hlogV]; ring
    rw [e]
    rw [abs_lt] at h ⊢
    norm_num at l2 l3 m1 m2 h ⊢
    obtain ⟨h4, h5⟩ := h
    constructor <;> linarith

@[step]
theorem offset_of_spec (b k : U64) (hb : b.val ≤ 2 ^ 48) (hk : k.val ≤ 64) :
    curve.offset_of b k ⦃ (r : I64) =>
      |r.val| < 2 ^ 45 ∧ |(r.val : ℝ) - pOff (bR b) (k.val ^ 2) * 2 ^ 32| < 1.2 ⦄ := by
  unfold curve.offset_of
  have hkk : k.val * k.val ≤ 64 * 64 := Nat.mul_le_mul hk hk
  have hK := K2_ONE_val
  step as ⟨i, hi⟩
  step as ⟨i1, hi1⟩
  have hi1' : i1.val = k.val * k.val * 2 ^ 32 := by rw [hi1, hi, hK]
  step as ⟨r, r1, r2⟩
  refine ⟨r1, ?_⟩
  have e : ((i1.val : ℕ) : ℝ) / 2 ^ 32 = (k.val : ℝ) ^ 2 := by rw [hi1']; push_cast; field_simp; norm_num
  rw [e] at r2; exact r2

/-- q squared for the octave above key n (0 to 75), as the code has it. -/
def q2N (n : ℕ) : ℕ := (tables.Q2.val[n]!).val
def q2R (n : ℕ) : ℝ := (q2N n : ℝ) / 2 ^ 32

theorem q2_bound : ∀ n < 76, q2N n ≤ 85131357970 ∧ 2 ^ 32 ≤ q2N n := by
  unfold q2N
  simp only [global_simps]
  decide

/-- Key n's inharmonicity. -/
def bA (b : Array U64 88#usize) (n : ℕ) : ℝ := bR (b.val[n]!)

/-- What the code accepts: every B at most 1. -/
def Fine (b : Array U64 88#usize) : Prop := ∀ n < 88, (b.val[n]!).val ≤ 2 ^ 48

/-- The exact octave above key n, in cents past 1200, that makes partial 2q of the lower key meet partial q of the upper. -/
def octR (b : Array U64 88#usize) (n : ℕ) : ℝ := pOff (bA b n) (4 * q2R n) - pOff (bA b (n + 12)) (q2R n)

theorem get_eq {α} [Inhabited α] {l : List α} {n : ℕ} (h : n < l.length) : l[n]! = l[n] := getElem!_pos l n h

@[step]
theorem octave_spec (b : Array U64 88#usize) (lo : Usize) (hb : Fine b) (hlo : lo.val < 76) :
    curve.octave b lo ⦃ (r : I64) => |r.val| < 2 ^ 46 ∧ |(r.val : ℝ) - octR b lo.val * 2 ^ 32| < 2.4 ⦄ := by
  unfold curve.octave
  have hlen : b.val.length = 88 := by simp
  have hlenq : tables.Q2.val.length = 76 := by simp
  step as ⟨i, hi⟩
  step as ⟨i1, hi1⟩
  have hi' : i = b.val[lo.val]! := by rw [hi, get_eq]
  have hq : i1.val = q2N lo.val := by rw [hi1]; unfold q2N; rw [get_eq]
  have hq2 := (q2_bound lo.val hlo).1
  have hb1 : i.val ≤ 2 ^ 48 := by rw [hi']; exact hb _ (by omega)
  step as ⟨i2, hi2⟩
  step as ⟨i3, h3, h3'⟩
  step as ⟨i4, hi4⟩
  have hi4' : i4.val = lo.val + 12 := hi4
  step as ⟨i5, hi5⟩
  have hi5' : i5 = b.val[lo.val + 12]! := by rw [hi5, get_eq (by omega)]; simp only [hi4']
  have hb2 : i5.val ≤ 2 ^ 48 := by rw [hi5']; exact hb _ (by omega)
  step as ⟨i6, h6, h6'⟩
  rw [abs_lt] at h3 h6
  step as ⟨r, hr⟩
  have e1 : ((i2.val : ℕ) : ℝ) / 2 ^ 32 = 4 * q2R lo.val := by
    have : i2.val = 4 * q2N lo.val := by rw [hi2, hq]
    rw [this]; unfold q2R; push_cast; ring
  have e2 : ((i1.val : ℕ) : ℝ) / 2 ^ 32 = q2R lo.val := by rw [hq]; rfl
  rw [e1] at h3'
  rw [e2] at h6'
  constructor
  · rw [abs_lt]; constructor <;> omega
  · unfold octR bA
    rw [← hi', ← hi5', hr]
    push_cast
    rw [abs_lt] at h3' h6' ⊢
    constructor <;> linarith [h3'.1, h3'.2, h6'.1, h6'.2]

theorem valid_loop_spec (b : Array U64 88#usize) (i : Usize) (hi : i.val ≤ 88)
    (h : ∀ n < i.val, (b.val[n]!).val ≤ 2 ^ 48) :
    curve.valid_loop b i ⦃ (r : Bool) => r = true ↔ Fine b ⦄ := by
  unfold curve.valid_loop
  have hK := KEYS_val
  have hlen : b.val.length = 88 := by simp
  have hB1 := B_ONE_val
  split
  · rename_i hlt
    have hlt' : i.val < 88 := by scalar_tac
    step as ⟨i1, hi1⟩
    have hi1' : i1 = b.val[i.val]! := by rw [hi1, get_eq]
    split
    · rename_i hgt
      have : 2 ^ 48 < i1.val := by scalar_tac
      simp only [WP.spec_ok, Bool.false_eq_true, false_iff]
      intro hf
      have := hf i.val hlt'
      rw [← hi1'] at this; omega
    · rename_i hle
      have hle' : i1.val ≤ 2 ^ 48 := by scalar_tac
      step as ⟨i2, hi2⟩
      have hi2' : i2.val = i.val + 1 := hi2
      apply valid_loop_spec b i2 (by omega)
      intro n hn
      rcases Nat.lt_succ_iff_lt_or_eq.mp (by omega : n < i.val + 1) with h1 | h1
      · exact h n h1
      · rw [h1, ← hi1']; exact hle'
  · rename_i hge
    have : i.val = 88 := by scalar_tac
    simp only [WP.spec_ok, true_iff]
    intro n hn; exact h n (by omega)
termination_by 88 - i.val
decreasing_by omega

@[step]
theorem valid_spec (b : Array U64 88#usize) : curve.valid b ⦃ (r : Bool) => r = true ↔ Fine b ⦄ := by
  unfold curve.valid
  apply valid_loop_spec <;> simp

/-- Key n of an array of cents, as a whole number of 2^-32 cents. -/
def ent (x : Array I64 88#usize) (n : ℕ) : ℤ := (x.val[n]!).val

theorem set_ent (x : Array I64 88#usize) (i : Usize) (v : I64) (hi : i.val < 88) (n : ℕ) :
    ent (x.set i v) n = if n = i.val then v.val else ent x n := by
  have hlen : x.val.length = 88 := by simp
  unfold ent
  by_cases h : n = i.val
  · subst h; simp [hlen, hi]
  · simp [h, List.getElem!_eq_getElem?_getD, Ne.symm h]

@[step]
theorem between_spec (lo hi : I64) (n : Usize) (hlo : |lo.val| < 2 ^ 47) (hhi : |hi.val| < 2 ^ 47) (hn : 36 ≤ n.val ∧ n.val ≤ 48) :
    curve.between lo hi n ⦃ (r : I64) => |r.val| < 2 ^ 49 ∧
      |(r.val : ℝ) - (lo.val + (hi.val - lo.val) * ((n.val : ℝ) - 36) / 12)| < 1 ⦄ := by
  rw [abs_lt] at hlo hhi
  unfold curve.between
  step as ⟨i, hi1⟩
  step as ⟨i1, hi2⟩
  step as ⟨i2, hi3⟩
  have hi3' : i2.val = (n.val : ℤ) - 36 := by rw [hi3, hi2]
  have hb1 : -(2 ^ 48) < i.val ∧ i.val < 2 ^ 48 := by constructor <;> omega
  have hb2 : 0 ≤ i2.val ∧ i2.val ≤ 12 := by constructor <;> omega
  have hb3 : |i.val * i2.val| ≤ 2 ^ 48 * 12 := by
    rw [abs_mul]; exact mul_le_mul (abs_le.mpr ⟨by omega, by omega⟩) (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
  rw [abs_le] at hb3
  step as ⟨i3, hi4⟩
  step as ⟨i4, hi5⟩
  have hi5' : i4.val = (i3.val).tdiv 12 := by simpa using hi5
  have hb4 : |i4.val| < 2 ^ 48 + 1 := by
    rw [hi5', hi4]; apply tdiv_abs_lt (by norm_num); rw [abs_le]; constructor <;> omega
  rw [abs_lt] at hb4
  step as ⟨r, hr⟩
  constructor
  · rw [abs_lt]; constructor <;> omega
  · have h := tdiv_real i3.val (d := 12) (by norm_num)
    rw [← hi5', hi4, hi1, hi3'] at h
    rw [hr]
    push_cast at h ⊢
    have e : (i4.val : ℝ) - ((hi.val : ℝ) - lo.val) * ((n.val : ℝ) - 36) / 12 =
      (lo.val : ℝ) + i4.val - (lo.val + (hi.val - lo.val) * ((n.val : ℝ) - 36) / 12) := by ring
    rw [← e]; exact h

theorem fill_temperament_loop_spec (x : Array I64 88#usize) (lo hi : I64) (n : Usize)
    (hlo : |lo.val| < 2 ^ 47) (hhi : |hi.val| < 2 ^ 47) (hn : 37 ≤ n.val ∧ n.val ≤ 48) :
    curve.fill_temperament_loop x lo hi n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val ∨ 48 ≤ m → ent y m = ent x m) ∧
      (∀ m, n.val ≤ m → m < 48 → |ent y m| < 2 ^ 49 ∧
        |(ent y m : ℝ) - (lo.val + (hi.val - lo.val) * ((m : ℝ) - 36) / 12)| < 1) ⦄ := by
  unfold curve.fill_temperament_loop
  have hA := A4_val
  split
  · rename_i hlt
    have hlt' : n.val < 48 := by scalar_tac
    step as ⟨v, v1, v2⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    apply WP.spec_mono (fill_temperament_loop_spec a lo hi n1 hlo hhi (by omega))
    intro y ⟨h1, h2⟩
    have hs := set_ent x n v (by omega)
    rw [← ha] at hs
    constructor
    · intro m hm
      rw [h1 m (by omega), hs, ite_eq_right (by omega)]
    · intro m hm1 hm2
      by_cases h : m = n.val
      · subst h
        rw [h1 _ (by omega), hs, ite_eq_left rfl]; exact ⟨v1, v2⟩
      · exact h2 m (by omega) hm2
  · rename_i hge
    have : n.val = 48 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨by simp, fun m h1 h2 => by omega⟩
termination_by 48 - n.val
decreasing_by omega

theorem fill_up_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hn : 49 ≤ n.val ∧ n.val ≤ 88) (hx : ∀ m, 36 ≤ m → m < n.val → |ent x m| ≤ 2 ^ 50 + m * 2 ^ 46) :
    curve.fill_up_loop b x n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val → ent y m = ent x m) ∧
      (∀ m, 36 ≤ m → m < 88 → |ent y m| ≤ 2 ^ 50 + m * 2 ^ 46) ∧
      (∀ m, n.val ≤ m → m < 88 → |((ent y m - ent y (m - 12) : ℤ) : ℝ) - octR b (m - 12) * 2 ^ 32| < 2.4) ⦄ := by
  unfold curve.fill_up_loop
  have hK := KEYS_val
  have hlen : x.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi, hi'⟩
    have hi2 : i.val = n.val - 12 := by omega
    step as ⟨i1, hi1⟩
    have hi1' : i1.val = ent x (n.val - 12) := by unfold ent; rw [hi1, get_eq (by omega)]; simp only [hi2]
    step as ⟨i2, o1, o2⟩
    have hx1 := hx (n.val - 12) (by omega) (by omega)
    rw [← hi1'] at hx1
    rw [abs_le] at hx1
    rw [abs_lt] at o1
    step as ⟨i3, hi3⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent x n i3 (by omega)
    rw [← ha] at hs
    have hx' : ∀ m, 36 ≤ m → m < n1.val → |ent a m| ≤ 2 ^ 50 + m * 2 ^ 46 := by
      intro m h1 h2
      rw [hs]
      by_cases h : m = n.val
      · rw [ite_eq_left h, abs_le]; constructor <;> omega
      · rw [ite_eq_right h]; exact hx m h1 (by omega)
    apply WP.spec_mono (fill_up_loop_spec b a n1 hb (by omega) hx')
    intro y ⟨h1, h2, h3⟩
    refine ⟨?_, h2, ?_⟩
    · intro m hm; rw [h1 m (by omega), hs, ite_eq_right (by omega)]
    · intro m hm1 hm2
      by_cases h : m = n.val
      · subst h
        rw [h1 _ (by omega), h1 _ (by omega), hs, hs, ite_eq_left rfl, ite_eq_right (by omega), ← hi1', hi3]
        rw [hi2] at o2
        have e : i1.val + i2.val - i1.val = i2.val := by ring
        rw [e]; exact o2
      · exact h3 m (by omega) hm2
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨by simp, fun m h1 h2 => hx m h1 (by omega), fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

theorem fill_down_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hn : n.val ≤ 36) (hx : ∀ m, n.val ≤ m → m < 48 → |ent x m| ≤ 2 ^ 53 + (88 - m) * 2 ^ 46) :
    curve.fill_down_loop b x n ⦃ (y : Array I64 88#usize) =>
      (∀ m, n.val ≤ m → ent y m = ent x m) ∧
      (∀ m, m < 48 → |ent y m| ≤ 2 ^ 53 + (88 - m) * 2 ^ 46) ∧
      (∀ m, m < n.val → |((ent y (m + 12) - ent y m : ℤ) : ℝ) - octR b m * 2 ^ 32| < 2.4) ⦄ := by
  unfold curve.fill_down_loop
  have hlen : x.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : 0 < n.val := by scalar_tac
    step as ⟨n1, hn1, hn1'⟩
    have hn2 : n1.val = n.val - 1 := by omega
    step as ⟨i, hi⟩
    have hi2 : i.val = n1.val + 12 := hi
    step as ⟨i1, hi1⟩
    have hi1' : i1.val = ent x (n1.val + 12) := by unfold ent; rw [hi1, get_eq (by omega)]; simp only [hi2]
    step as ⟨i2, o1, o2⟩
    have hx1 := hx (n1.val + 12) (by omega) (by omega)
    rw [← hi1', abs_le] at hx1
    rw [abs_lt] at o1
    push_cast at hx1
    step as ⟨i3, hi3⟩
    step as ⟨a, ha⟩
    have hs := set_ent x n1 i3 (by omega)
    rw [← ha] at hs
    have hx' : ∀ m, n1.val ≤ m → m < 48 → |ent a m| ≤ 2 ^ 53 + (88 - m) * 2 ^ 46 := by
      intro m h1 h2
      rw [hs]
      by_cases h : m = n1.val
      · rw [ite_eq_left h, abs_le]; constructor <;> omega
      · rw [ite_eq_right h]; exact hx m (by omega) h2
    apply WP.spec_mono (fill_down_loop_spec b a n1 hb (by omega) hx')
    intro y ⟨h1, h2, h3⟩
    refine ⟨?_, h2, ?_⟩
    · intro m hm; rw [h1 m (by omega), hs, ite_eq_right (by omega)]
    · intro m hm
      by_cases h : m = n1.val
      · subst h
        rw [h1 _ (by omega), h1 _ (by omega), hs, hs, ite_eq_right (by omega), ite_eq_left rfl, ← hi1', hi3]
        have e : i1.val - (i1.val - i2.val) = i2.val := by ring
        rw [e]; exact o2
      · exact h3 m (by omega)
  · rename_i hge
    have : n.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨by simp, fun m h2 => hx m (by omega) h2, fun m h1 => by omega⟩
termination_by n.val
decreasing_by omega

/-- What makes a curve the octave blend for strings b, each to within the stated number of 2^-32 cents. -/
structure IsBlend (b : Array U64 88#usize) (x : Array I64 88#usize) : Prop where
  /-- A4's first partial is on the reference pitch. -/
  pitch : |(ent x 48 : ℝ) + pOff (bA b 48) 1 * 2 ^ 32| < 1.2
  /-- Every octave on the piano is beatless where its partials 2q and q meet. -/
  octave : ∀ n < 76, |((ent x (n + 12) - ent x n : ℤ) : ℝ) - octR b n * 2 ^ 32| < 2.4
  /-- A3 to A4 is spaced evenly. -/
  even : ∀ n, 36 ≤ n → n ≤ 48 →
    |(ent x n : ℝ) - (ent x 36 + (ent x 48 - ent x 36) * ((n : ℝ) - 36) / 12)| < 1
  size : ∀ n < 88, |ent x n| ≤ 2 ^ 54

@[step]
theorem blend_spec (b : Array U64 88#usize) :
    curve.blend b ⦃ r => (Fine b → ∃ x, r = some x ∧ IsBlend b x) ∧ (¬ Fine b → r = none) ⦄ := by
  unfold curve.blend
  have hA := A4_val
  have hlen : b.val.length = 88 := by simp
  have hK2 := K2_ONE_val
  step as ⟨ok1, hok⟩
  split
  · rename_i h1
    have hb : Fine b := hok.mp h1
    step as ⟨i, hi⟩
    have hi' : i = b.val[48]! := by rw [hi, get_eq (by omega)]; simp only [hA]
    have hb48 : i.val ≤ 2 ^ 48 := by rw [hi']; exact hb 48 (by norm_num)
    step as ⟨i1, p1, p2⟩
    rw [abs_lt] at p1
    step as ⟨hi4, hh⟩
    step as ⟨i2, o1, o2⟩
    rw [abs_lt] at o1
    step as ⟨lo, hlo⟩
    step as ⟨x1, hx1⟩
    step as ⟨x2, hx2⟩
    have hs1 := set_ent (Array.repeat 88#usize 0#i64) A4 hi4 (by omega)
    rw [← hx1] at hs1
    have hs2 := set_ent x1 36#usize lo (by simp)
    rw [← hx2] at hs2
    have e36 : ent x2 36 = lo.val := by rw [hs2]; simp
    have e48 : ent x2 48 = hi4.val := by rw [hs2, hs1, hA]; simp
    have hhb : |hi4.val| < 2 ^ 47 := by rw [abs_lt]; constructor <;> omega
    have hlb : |lo.val| < 2 ^ 47 := by rw [abs_lt]; constructor <;> omega
    unfold curve.fill_temperament
    apply WP.spec_bind (fill_temperament_loop_spec x2 lo hi4 37#usize hlb hhb (by simp))
    intro x3 ⟨t1, t2⟩
    have f36 : ent x3 36 = lo.val := by rw [t1 36 (by simp), e36]
    have f48 : ent x3 48 = hi4.val := by rw [t1 48 (by simp), e48]
    rw [abs_lt] at hhb hlb
    unfold curve.fill_up
    apply WP.spec_bind (fill_up_loop_spec b x3 49#usize hb (by simp) (by
      intro m h1 h2
      have h2' : m < 49 := by simpa using h2
      rcases (by omega : m = 36 ∨ m = 48 ∨ (37 ≤ m ∧ m < 48)) with h | h | h
      · rw [h, f36, abs_le]; constructor <;> omega
      · rw [h, f48, abs_le]; constructor <;> omega
      · have := (t2 m (by simpa using h.1) h.2).1
        rw [abs_lt] at this; rw [abs_le]; constructor <;> omega))
    intro x4 ⟨u1, u2, u3⟩
    have u1' : ∀ m, m < 49 → ent x4 m = ent x3 m := fun m hm => u1 m (by simpa using hm)
    unfold curve.fill_down
    apply WP.spec_bind (fill_down_loop_spec b x4 36#usize hb (by simp) (by
      intro m h1 h2
      have h1' : 36 ≤ m := by simpa using h1
      have := u2 m h1' (by omega)
      rw [abs_le] at this ⊢; constructor <;> omega))
    intro x5 ⟨d1, d2, d3⟩
    have d1' : ∀ m, 36 ≤ m → ent x5 m = ent x4 m := fun m hm => d1 m (by simpa using hm)
    have g36 : ent x5 36 = lo.val := by rw [d1' 36 (by omega), u1' 36 (by omega), f36]
    have g48 : ent x5 48 = hi4.val := by rw [d1' 48 (by omega), u1' 48 (by omega), f48]
    simp only [WP.spec_ok]
    refine ⟨fun _ => ⟨x5, rfl, ?_, ?_, ?_, ?_⟩, fun h => absurd hb h⟩
    · rw [g48, hh]
      have e1 : ((curve.K2_ONE.val : ℕ) : ℝ) / 2 ^ 32 = 1 := by rw [hK2]; norm_num
      rw [e1, hi'] at p2
      unfold bA
      push_cast
      rw [abs_lt] at p2 ⊢
      constructor <;> linarith [p2.1, p2.2]
    · intro n hn
      rcases (by omega : n < 36 ∨ n = 36 ∨ 37 ≤ n) with h | h | h
      · exact d3 n (by simpa using h)
      · rw [h, g36, g48, hlo]
        have e : hi4.val - (hi4.val - i2.val) = i2.val := by ring
        rw [e]; simpa using o2
      · have := u3 (n + 12) (by simp; omega) (by omega)
        rw [d1' _ (by omega), d1' _ (by omega)]
        simpa using this
    · intro n h1 h2
      rw [g36, g48]
      rcases (by omega : n = 36 ∨ n = 48 ∨ (37 ≤ n ∧ n < 48)) with h | h | h
      · rw [h, g36]; norm_num
      · rw [h, g48]; norm_num
      · rw [d1' n h1, u1' n (by omega)]
        exact (t2 n (by simpa using h.1) h.2).2
    · intro n hn
      by_cases h : n < 48
      · have := d2 n h; rw [abs_le] at this ⊢; constructor <;> omega
      · have := u2 n (by omega) hn
        rw [d1' n (by omega)]; rw [abs_le] at this ⊢; constructor <;> omega
  · rename_i h1
    simp only [WP.spec_ok]
    exact ⟨fun h => absurd (hok.mpr h) h1, fun _ => trivial⟩

end

end Tuning
