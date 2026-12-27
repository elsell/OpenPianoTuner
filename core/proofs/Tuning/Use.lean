import Tuning.Meaning

/-! # Using the curve
Readings against the targets, the width of an interval, the pitch of a partial, the nearest key, and temperaments. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

theorem ent_get (x : Array I64 88#usize) (n : ℕ) (h : n < x.val.length) : (x.val[n]).val = ent x n := by
  unfold ent; rw [get_eq h]

/-- `fundamental_cents`: from the frequency f of partial k, where the string's fundamental sits in cents from equal temperament. -/
@[step]
theorem fundamental_cents_spec (f k a4 : U64) (n : Usize) (b : U64) (hf : 0 < f.val) (hk : 1 ≤ k.val ∧ k.val ≤ 64)
    (ha : 0 < a4.val ∧ a4.val < 2 ^ 57) (hn : n.val < 88) (hb : b.val ≤ 2 ^ 48) :
    curve.fundamental_cents f k a4 n b ⦃ (r : I64) => |r.val| < 2 ^ 50 ∧
      |(r.val : ℝ) - (centsR f.val (a4.val * k.val) - 100 * ((n.val : ℝ) - 48) - pOff (bR b) (k.val ^ 2)) * 2 ^ 32| < 2.5 ⦄ := by
  unfold curve.fundamental_cents
  have hC := CENT_val
  have hak : a4.val * k.val < 2 ^ 57 * 65 := by nlinarith [ha.2, hk.2]
  have hak0 : 0 < a4.val * k.val := Nat.mul_pos ha.1 (by omega)
  step as ⟨i, hi⟩
  step as ⟨i1, c1, c2⟩
  rw [abs_lt] at c1
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  have h5' : i5.val = ((n.val : ℤ) - 48) * 100 * 2 ^ 32 := by rw [h5, h4, h3, h2, hC]
  step as ⟨i6, h6⟩
  step as ⟨i7, d1, d2⟩
  rw [abs_lt] at d1
  step as ⟨r, hr⟩
  have hrv : r.val = i1.val - ((n.val : ℤ) - 48) * 100 * 2 ^ 32 - i7.val := by rw [hr, h6, h5']
  constructor
  · rw [abs_lt]; constructor <;> omega
  · have e : ((i.val : ℕ) : ℝ) = (a4.val : ℝ) * k.val := by rw [hi]; push_cast; ring
    rw [e] at c2
    rw [hrv]; push_cast
    rw [abs_lt] at c2 d2 ⊢
    constructor <;> linarith [c2.1, c2.2, d2.1, d2.2]

/-- If F is partial k of a string of fundamental g and inharmonicity B, the bracket in `fundamental_cents_spec` is exactly how far g is
from key n's equal-tempered pitch. -/
theorem fundamental_meaning {g B a4 k : ℝ} (n : ℕ) (hg : 0 < g) (hB : 0 ≤ B) (ha : 0 < a4) (hk : 0 < k) :
    centsR (partialR g B k) (a4 * k) - 100 * ((n : ℝ) - 48) - pOff B (k ^ 2) = centsR g (a4 * 2 ^ (((n : ℝ) - 48) / 12)) := by
  have h1 : (0 : ℝ) < 1 + k ^ 2 * B := by positivity
  have s1 := Real.sqrt_pos.mpr h1
  have p1 : (0 : ℝ) < 2 ^ (((n : ℝ) - 48) / 12) := Real.rpow_pos_of_pos (by norm_num) _
  have e1 : Real.logb 2 (Real.sqrt (1 + k ^ 2 * B)) = Real.logb 2 (1 + k ^ 2 * B) / 2 := by
    rw [Real.sqrt_eq_rpow, Real.logb_rpow_eq_mul_logb_of_pos h1]; ring
  unfold centsR partialR pOff
  rw [Real.logb_div (by positivity) (by positivity), Real.logb_mul (by positivity) s1.ne', Real.logb_mul hk.ne' hg.ne',
    Real.logb_mul ha.ne' hk.ne', Real.logb_div hg.ne' (by positivity), Real.logb_mul ha.ne' p1.ne', Real.logb_rpow (by norm_num) (by norm_num), e1]
  ring

/-- `off_target`: the reading less the target, exactly. So changing the target, by a method or a temperament, moves every reading by
exactly the change in the target, and nothing needs measuring again. -/
theorem off_target_spec (f k a4 : U64) (n : Usize) (b : U64) (t : I64) (hf : 0 < f.val) (hk : 1 ≤ k.val ∧ k.val ≤ 64)
    (ha : 0 < a4.val ∧ a4.val < 2 ^ 57) (hn : n.val < 88) (hb : b.val ≤ 2 ^ 48) (ht : |t.val| ≤ 2 ^ 54) :
    targets.off_target f k a4 n b t ⦃ (r : I64) =>
      |((r.val : ℝ) + t.val) - (centsR f.val (a4.val * k.val) - 100 * ((n.val : ℝ) - 48) - pOff (bR b) (k.val ^ 2)) * 2 ^ 32| < 2.5 ⦄ := by
  unfold targets.off_target
  step as ⟨i, h1, h2⟩
  rw [abs_lt] at h1; rw [abs_le] at ht
  step as ⟨r, hr⟩
  have : (r.val : ℝ) + t.val = i.val := by rw [hr]; push_cast; ring
  rw [this]; exact h2

theorem off_target_exact (f k a4 : U64) (n : Usize) (b : U64) (t i : I64) (hi : curve.fundamental_cents f k a4 n b = ok i)
    (hi2 : |i.val| < 2 ^ 50) (ht : |t.val| ≤ 2 ^ 54) :
    targets.off_target f k a4 n b t ⦃ (r : I64) => r.val = i.val - t.val ⦄ := by
  unfold targets.off_target
  rw [hi]
  rw [abs_lt] at hi2; rw [abs_le] at ht
  step as ⟨r, hr⟩
  exact hr

/-- `interval_width`: cents from beatless of partial i of key n against partial j of key m. -/
@[step]
theorem interval_width_spec (x : Array I64 88#usize) (b : Array U64 88#usize) (n m : Usize) (i j : U64) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 54) (hn : n.val < 88) (hm : m.val < 88) (hi : 1 ≤ i.val ∧ i.val ≤ 64) (hj : 1 ≤ j.val ∧ j.val ≤ 64) :
    curve.interval_width x b n m i j ⦃ (r : I64) =>
      |(r.val : ℝ) - ((ent x m.val : ℝ) - ent x n.val + (100 * ((m.val : ℝ) - n.val) + pOff (bA b m.val) (j.val ^ 2)
        - pOff (bA b n.val) (i.val ^ 2) - centsR i.val j.val) * 2 ^ 32)| < 3.7 ⦄ := by
  unfold curve.interval_width
  have hC := CENT_val
  have hlx : x.val.length = 88 := by simp
  have hlb : b.val.length = 88 := by simp
  have hxn := hx n.val hn
  have hxm := hx m.val hm
  rw [abs_le] at hxn hxm
  step as ⟨i1, h1⟩
  have h1' : i1.val = ent x m.val := by rw [h1, ent_get]
  step as ⟨i2, h2⟩
  have h2' : i2 = b.val[m.val]! := by rw [h2, get_eq]
  have hb2 : i2.val ≤ 2 ^ 48 := by rw [h2']; exact hb _ hm
  step as ⟨i3, a1, a2⟩
  rw [abs_lt] at a1
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  step as ⟨i6, h6⟩
  step as ⟨i7, h7⟩
  step as ⟨i8, h8⟩
  step as ⟨i9, h9⟩
  have h9' : i9.val = ((m.val : ℤ) - n.val) * 100 * 2 ^ 32 := by rw [h9, h8, h7, h5, h6, hC]
  step as ⟨i10, h10⟩
  step as ⟨i11, h11⟩
  have h11' : i11.val = ent x n.val := by rw [h11, ent_get]
  step as ⟨i12, h12⟩
  step as ⟨i13, h13⟩
  have h13' : i13 = b.val[n.val]! := by rw [h13, get_eq]
  have hb13 : i13.val ≤ 2 ^ 48 := by rw [h13']; exact hb _ hn
  step as ⟨i14, b1, b2⟩
  rw [abs_lt] at b1
  step as ⟨i15, h15⟩
  step as ⟨i16, c1, c2⟩
  rw [abs_lt] at c1
  step as ⟨r, hr⟩
  have hrv : r.val = ent x m.val + i3.val + ((m.val : ℤ) - n.val) * 100 * 2 ^ 32 - ent x n.val - i14.val - i16.val := by
    rw [hr, h15, h12, h10, h4, h1', h9', h11']
  rw [hrv]; unfold bA; rw [← h2', ← h13']; push_cast
  rw [abs_lt] at a2 b2 c2 ⊢
  constructor <;> linarith [a2.1, a2.2, b2.1, b2.2, c2.1, c2.2]

/-- `nearest_key`: no key is nearer (to within the 1.3 units of `cents_between`). -/
theorem nearest_key_spec (f a4 : U64) (hf : 0 < f.val) (ha : 0 < a4.val) :
    curve.nearest_key f a4 ⦃ (r : I64) => |centsR f.val a4.val - 100 * ((r.val : ℝ) - 48)| ≤ 50 + 1.3 / 2 ^ 32 ⦄ := by
  unfold curve.nearest_key
  have hC := CENT_val
  step as ⟨c, c1, c2⟩
  rw [abs_lt] at c1
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  have h4' : i4.val = c.val + 50 * 2 ^ 32 + 120000 * 2 ^ 32 := by rw [h4, h2, h3, h1, hC]
  have h5' : i5.val = 100 * 2 ^ 32 := by rw [h5, hC]
  step as ⟨i6, h6⟩
  have h6' : i6.val = i4.val / (100 * 2 ^ 32) := by
    have : i6.val = i4.val.tdiv i5.val := by simpa using h6
    rw [this, h5']; exact Int.tdiv_eq_ediv_of_nonneg (by omega)
  have h6b : 0 ≤ i6.val ∧ i6.val < 3000 := by rw [h6']; constructor <;> omega
  step as ⟨i7, h7⟩
  step as ⟨r, hr⟩
  have key : -(50 * 2 ^ 32) ≤ c.val - 100 * 2 ^ 32 * (r.val - 48) ∧ c.val - 100 * 2 ^ 32 * (r.val - 48) ≤ 50 * 2 ^ 32 := by
    have : r.val - 48 = i6.val - 1200 := by rw [hr, h7]; ring
    rw [this, h6']; constructor <;> omega
  have k1 : -(50 * 2 ^ 32 : ℝ) ≤ c.val - 100 * 2 ^ 32 * ((r.val : ℝ) - 48) := by exact_mod_cast key.1
  have k2 : (c.val : ℝ) - 100 * 2 ^ 32 * ((r.val : ℝ) - 48) ≤ 50 * 2 ^ 32 := by exact_mod_cast key.2
  rw [abs_lt] at c2
  rw [abs_le]
  constructor <;> linarith [c2.1, c2.2]

/-- `partial_freq`: the frequency of partial k of key n on a curve. The cents it is worked out from are right to 1.2 units, and the
frequency to one part in 2^43 plus 2^-32 Hz, never high. It refuses only pitches ten octaves or more from a4 times k. -/
theorem partial_freq_spec (x : I64) (k a4 : U64) (n : Usize) (b : U64) (hx : |x.val| ≤ 2 ^ 54) (hk : k.val ≤ 64)
    (ha : a4.val * k.val < 2 ^ 48) (hn : n.val < 88) (hb : b.val ≤ 2 ^ 48) :
    curve.partial_freq x k a4 n b ⦃ r => ∃ c : ℤ,
      |(c : ℝ) - ((100 * ((n.val : ℝ) - 48) + pOff (bR b) (k.val ^ 2)) * 2 ^ 32 + x.val)| < 1.2 ∧
      (|c| < 12000 * 2 ^ 32 → ∃ o : U64, r = some o ∧
        (o.val : ℝ) ≤ shiftR (a4.val * k.val) (c / 2 ^ 32) ∧
        shiftR (a4.val * k.val) (c / 2 ^ 32) * (1 - 1 / 2 ^ 43) - 1 < o.val) ∧
      (12000 * 2 ^ 32 ≤ |c| → r = none) ⦄ := by
  unfold curve.partial_freq
  have hC := CENT_val
  rw [abs_le] at hx
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  have h4' : i4.val = ((n.val : ℤ) - 48) * 100 * 2 ^ 32 := by rw [h4, h3, h2, h1, hC]
  step as ⟨i5, h5⟩
  step as ⟨i6, d1, d2⟩
  rw [abs_lt] at d1
  step as ⟨c, hc⟩
  have hf : i.val < 2 ^ 48 := by rw [hi]; exact ha
  have hiR : ((i.val : ℕ) : ℝ) = (a4.val : ℝ) * k.val := by rw [hi]; push_cast; ring
  have hcv : |(c.val : ℝ) - ((100 * ((n.val : ℝ) - 48) + pOff (bR b) (k.val ^ 2)) * 2 ^ 32 + x.val)| < 1.2 := by
    rw [hc, h5, h4']; push_cast
    rw [abs_lt] at d2 ⊢
    constructor <;> linarith [d2.1, d2.2]
  by_cases hcc : |c.val| < 12000 * 2 ^ 32
  · apply WP.spec_mono (shift_cents_spec i c hf hcc)
    rintro r ⟨o, h6, _, h7, h8⟩
    rw [hiR] at h7 h8
    exact ⟨c.val, hcv, fun _ => ⟨o, h6, h7, h8⟩, fun h => absurd hcc (not_lt.mpr h)⟩
  · have hnone : logs.shift_cents i c = ok none := by
      unfold logs.shift_cents
      rw [ite_eq_right (by scalar_tac)]
      by_cases h : c ≤ (-51539607552000)#i64
      · rw [ite_eq_left h]
      · rw [ite_eq_right h, ite_eq_left]
        rw [not_lt, le_abs] at hcc
        scalar_tac
    rw [hnone]
    simp only [WP.spec_ok]
    exact ⟨c.val, hcv, fun h => absurd h hcc, fun _ => trivial⟩

/-! ## Temperaments -/

/-- Offset of note name i (0 is A) in temperament id, in hundredths of a cent. -/
def tempH (id i : ℕ) : ℤ := (((tables.TEMPER.val[id]!).val)[i]!).val

theorem temper_table : ∀ id < 12, tempH id 0 = 0 ∧ ∀ i < 12, |tempH id i| ≤ 2100 := by
  unfold tempH; simp only [global_simps]; decide

theorem temper_equal : ∀ i < 12, tempH 0 i = 0 := by
  unfold tempH; simp only [global_simps]; decide

/-- What the code adds for hundredths h. -/
def tempU (h : ℤ) : ℤ := (h * 2 ^ 32).tdiv 100

theorem temper_loop_spec (x : Array I64 88#usize) (id : Usize) (o : Array I64 88#usize) (n : Usize) (hid : id.val < 12)
    (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 54) (hn : n.val ≤ 88) :
    curve.temper_loop x id o n ⦃ (y : Array I64 88#usize) =>
      (∀ m < n.val, ent y m = ent o m) ∧ (∀ m, n.val ≤ m → m < 88 → ent y m = ent x m + tempU (tempH id.val (m % 12))) ⦄ := by
  unfold curve.temper_loop
  have hK := KEYS_val
  have hC := CENT_val
  have hlx : x.val.length = 88 := by simp
  have hlT : tables.TEMPER.val.length = 12 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨i, hi⟩
    have hi' : i.val = ent x n.val := by rw [hi, ent_get]
    step as ⟨i1, h1⟩
    have h1' : i1.val = n.val % 12 := h1
    have h1b : i1.val < 12 := by rw [h1']; exact Nat.mod_lt _ (by norm_num)
    step as ⟨a, ha⟩
    have hla : a.val.length = 12 := by simp
    step as ⟨i2, h2⟩
    have h2' : i2.val = tempH id.val (n.val % 12) := by
      unfold tempH
      rw [← h1', h2, get_eq (by omega : id.val < tables.TEMPER.val.length), ← ha, get_eq (by omega)]
    have hb := (temper_table id.val hid).2 i1.val h1b
    rw [h1', ← h2', abs_le] at hb
    step as ⟨i3, h3⟩
    step as ⟨i4, h4⟩
    have h4' : i4.val = tempU (tempH id.val (n.val % 12)) := by
      unfold tempU; rw [← h2']
      have : i4.val = i3.val.tdiv 100 := by simpa using h4
      rw [this, h3, hC]
    have h4b : |i4.val| < 22 * 2 ^ 32 := by
      have : i4.val = i3.val.tdiv 100 := by simpa using h4
      rw [this, h3, hC]
      apply tdiv_abs_lt (by norm_num); rw [abs_le]; constructor <;> omega
    rw [abs_lt] at h4b
    have hxn := hx n.val hlt'
    rw [← hi', abs_le] at hxn
    step as ⟨i5, h5⟩
    step as ⟨a1, ha1⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent o n i5 (by omega)
    rw [← ha1] at hs
    apply WP.spec_mono (temper_loop_spec x id a1 n1 hid hx (by omega))
    intro y ⟨g1, g2⟩
    constructor
    · intro m hm; rw [g1 m (by omega), hs, ite_eq_right (by omega)]
    · intro m hm1 hm2
      by_cases h : m = n.val
      · subst h; rw [g1 _ (by omega), hs, ite_eq_left rfl, h5, hi', h4']
      · exact g2 m (by omega) hm2
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨by simp, fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

/-- `temper`: every key moves by its note name's offset and by nothing else. -/
@[step]
theorem temper_spec (x : Array I64 88#usize) (id : Usize) (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 54) :
    curve.temper x id ⦃ (y : Array I64 88#usize) =>
      (id.val < 12 → ∀ n < 88, ent y n = ent x n + tempU (tempH id.val (n % 12))) ∧ (12 ≤ id.val → y = x) ⦄ := by
  unfold curve.temper
  have hl : (Slice.len (Array.to_slice tables.TEMPER)).val = 12 := by simp
  step as ⟨s, hs⟩
  split
  · rename_i h
    have h' : id.val < 12 := by scalar_tac
    apply WP.spec_mono (temper_loop_spec x id x 0#usize h' hx (by simp))
    intro y ⟨_, g2⟩
    exact ⟨fun _ n hn => g2 n (by simp) hn, fun h3 => by omega⟩
  · rename_i h
    have h' : 12 ≤ id.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun h3 => by omega, fun _ => trivial⟩

/-- So, in every temperament: A's do not move, octaves keep exactly the width the curve gave them, and equal changes nothing. -/
theorem temper_keeps {x y : Array I64 88#usize} {id : ℕ} (hid : id < 12)
    (h : ∀ n < 88, ent y n = ent x n + tempU (tempH id (n % 12))) :
    (∀ n < 88, n % 12 = 0 → ent y n = ent x n) ∧
    (∀ n < 76, ent y (n + 12) - ent y n = ent x (n + 12) - ent x n) ∧
    (id = 0 → ∀ n < 88, ent y n = ent x n) := by
  refine ⟨?_, ?_, ?_⟩
  · intro n hn h0; rw [h n hn, h0, (temper_table id hid).1]; simp [tempU]
  · intro n hn
    rw [h (n + 12) (by omega), h n (by omega), Nat.add_mod_right]; ring
  · intro h0 n hn
    rw [h n hn, h0, temper_equal _ (Nat.mod_lt _ (by norm_num))]; simp [tempU]

end

end Tuning
