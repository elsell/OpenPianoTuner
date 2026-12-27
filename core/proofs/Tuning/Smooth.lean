import Tuning.Width

/-! # Two finishing steps
Evening out the middle of a curve, and putting its thirds and sixths in order. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

@[local step] theorem smooth_cast_ii {s : IScalarTy} (t : IScalarTy) (x : IScalar s) (h : IScalar.min t ≤ x.val ∧ x.val ≤ IScalar.max t) :
    lift (IScalar.cast t x) ⦃ y => y.val = x.val ⦄ := IScalar.cast_inBounds_spec t x h

/-! ## Evening out -/

/-- Where the 4th partial of key n lies, in cents from where equal temperament's harmonics are. -/
def fourthR (b : Array U64 88#usize) (x : ℕ → ℝ) (n : ℕ) : ℝ := x n + pOff (bA b n) 16

/-- Weight of the i-th of 27 neighbours (13 below to 13 above) in the smooth line, in 2^-40ths. -/
def evN (i : ℕ) : ℤ := (tables.EVEN.val[i]!).val

/-- The smooth line through the 4th partials around key n, read off at n. -/
def lineR (b : Array U64 88#usize) (x : ℕ → ℝ) (n : ℕ) : ℝ := ∑ i ∈ Finset.range 27, (evN i : ℝ) / 2 ^ 40 * fourthR b x (n + i - 13)

/-- How far key n's 4th partial is from that line. -/
def offLineR (b : Array U64 88#usize) (x : ℕ → ℝ) (n : ℕ) : ℝ := lineR b x n - fourthR b x n

/-- How much of it is taken away, in 42nds: all in the middle, fading out over the last keys. -/
def fadeN (n : ℕ) : ℤ := min 42 (min (7 * ((n : ℤ) - 21)) (6 * (63 - (n : ℤ))))

/-- What a curve must be for the finishing steps to work on it: sane strings, and no key more than an octave out. -/
def Usable (b : Array U64 88#usize) (x : Array I64 88#usize) : Prop := Fine b ∧ InRange x

theorem spec_get {α} {m : Result α} {p : α → Prop} (h : m ⦃ r => p r ⦄) : ∃ v, m = ok v ∧ p v := by
  cases m with
  | ret v => exact ⟨v, rfl, (WP.spec_ok _).mp h⟩
  | vis e k => exact absurd h (by simp)
  | div => exact absurd h (by simp)

theorem even_table : ∀ i < 27, |evN i| ≤ 2 ^ 38 := by unfold evN; simp only [global_simps]; decide
theorem even_abs : ∑ i ∈ Finset.range 27, |evN i| ≤ 1300000000000 := by unfold evN; simp only [global_simps]; decide
/-- The weights add up to one, and leave straight lines and parabolas alone. -/
theorem even_moments : ∑ i ∈ Finset.range 27, evN i = 2 ^ 40 ∧ ∑ i ∈ Finset.range 27, evN i * i = 13 * 2 ^ 40 ∧
    ∑ i ∈ Finset.range 27, evN i * (i * i) = 169 * 2 ^ 40 := by unfold evN; simp only [global_simps]; decide

theorem InRange.half {x : Array I64 88#usize} (h : InRange x) : ∀ n < 88, |ent x n| ≤ 2 ^ 44 := fun n hn => (h n hn).trans (by norm_num)

theorem fourth_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b) (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 44) (hn : n.val < 88) :
    smooth.fourth b x n ⦃ (r : I64) => |r.val| < 2 ^ 46 ∧ |(r.val : ℝ) - fourthR b (cen x) n.val * 2 ^ 32| < 1.2 ⦄ := by
  unfold smooth.fourth
  have hlx : x.val.length = 88 := by simp
  have hlb : b.val.length = 88 := by simp
  have hxn := hx _ hn
  rw [abs_le] at hxn
  step as ⟨i, hi⟩
  have hi' : i.val = ent x n.val := by rw [hi, ent_get]
  step as ⟨i1, h1⟩
  have h1' : i1 = b.val[n.val]! := by rw [h1, get_eq]
  have hb1 : i1.val ≤ 2 ^ 48 := by rw [h1']; exact hb _ hn
  step as ⟨i2, a1, a2⟩
  rw [abs_lt] at a1
  step as ⟨r, hr⟩
  constructor
  · rw [abs_lt]; constructor <;> omega
  · have e : (((4 : ℕ) : ℝ)) ^ 2 = 16 := by norm_num
    rw [e] at a2
    have e2 : fourthR b (cen x) n.val * 2 ^ 32 = ent x n.val + pOff (bR i1) 16 * 2 ^ 32 := by
      unfold fourthR cen bA; rw [← h1']; field_simp
    rw [e2, hr, hi']; push_cast
    have e3 : ((ent x n.val : ℝ) + i2.val - (ent x n.val + pOff (bR i1) 16 * 2 ^ 32)) = i2.val - pOff (bR i1) 16 * 2 ^ 32 := by ring
    rw [e3]; exact a2

theorem off_line_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (s : I128) (i : Usize) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 44) (hn : 13 ≤ n.val ∧ n.val ≤ 74) (hi : i.val ≤ 27) (hs : |s.val| ≤ i.val * 2 ^ 84) :
    smooth.off_line_loop b x n s i ⦃ (r : I128) => |r.val| ≤ 27 * 2 ^ 84 ∧
      |(r.val : ℝ) - s.val - ∑ k ∈ Finset.Ico i.val 27, (evN k : ℝ) * (fourthR b (cen x) (n.val + k - 13) * 2 ^ 32)|
        ≤ ∑ k ∈ Finset.Ico i.val 27, |(evN k : ℝ)| * 1.2 ⦄ := by
  unfold smooth.off_line_loop
  have hlE : tables.EVEN.val.length = 27 := by simp
  split
  · rename_i hlt
    have hlt' : i.val < 27 := by scalar_tac
    step as ⟨i1, h1⟩
    have h1' : i1.val = evN i.val := by unfold evN; rw [h1, get_eq]
    have ht := even_table _ hlt'
    rw [← h1'] at ht
    have ht' := abs_le.mp ht
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    step as ⟨i4, h4⟩
    have h4' : i4.val = n.val + i.val - 13 := by omega
    step with fourth_spec as ⟨i5, a1, a2⟩
    have a1' := abs_lt.mp a1
    step as ⟨i6, h6⟩
    have hp : |i2.val * i6.val| ≤ 2 ^ 84 := by
      rw [abs_mul, h2, h6]
      calc _ ≤ (2 : ℤ) ^ 38 * 2 ^ 46 := mul_le_mul ht a1.le (abs_nonneg _) (by norm_num)
        _ = _ := by norm_num
    have hp' := abs_le.mp hp
    step as ⟨i7, h7⟩
    have hs' := abs_le.mp hs
    have h7b : -(2 ^ 84) ≤ i7.val ∧ i7.val ≤ 2 ^ 84 := by rw [h7]; exact hp'
    clear hp hp'
    step as ⟨s1, hs1⟩
    step as ⟨i8, h8⟩
    have h8' : i8.val = i.val + 1 := h8
    have hs1b : |s1.val| ≤ (i8.val : ℤ) * 2 ^ 84 := by
      rw [h8', hs1, abs_le]; push_cast; constructor <;> linarith [hs'.1, hs'.2, h7b.1, h7b.2]
    apply WP.spec_mono (off_line_loop_spec b x n s1 i8 hb hx hn (by omega) hs1b)
    intro r ⟨g1, g2⟩
    refine ⟨g1, ?_⟩
    rw [Finset.sum_eq_sum_Ico_succ_bot hlt', Finset.sum_eq_sum_Ico_succ_bot hlt']
    rw [h8'] at g2
    have e1 : (s1.val : ℝ) = s.val + evN i.val * i5.val := by rw [hs1, h7, h2, h6, h1']; push_cast; ring
    rw [h4'] at a2
    have k1 : |(evN i.val : ℝ) * ((i5.val : ℝ) - fourthR b (cen x) (n.val + i.val - 13) * 2 ^ 32)| ≤ |(evN i.val : ℝ)| * 1.2 := by
      rw [abs_mul]; exact mul_le_mul_of_nonneg_left a2.le (abs_nonneg _)
    rw [e1] at g2
    refine le_trans (le_of_eq ?_) ((abs_add_le _ _).trans (add_le_add k1 g2))
    congr 1; ring
  · rename_i hge
    have : i.val = 27 := by scalar_tac
    simp only [WP.spec_ok]
    rw [this] at hs ⊢
    exact ⟨by simpa using hs, by simp⟩
termination_by 27 - i.val
decreasing_by omega

/-- `off_line` is right to 3.7 units of 2^-32 cent. -/
theorem off_line_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 44) (hn : 13 ≤ n.val ∧ n.val ≤ 74) :
    smooth.off_line b x n ⦃ (r : I64) => |r.val| < 2 ^ 50 ∧ |(r.val : ℝ) - offLineR b (cen x) n.val * 2 ^ 32| < 3.7 ⦄ := by
  unfold smooth.off_line
  step with off_line_loop_spec as ⟨s, s1, s2⟩
  have hd : |(s.val).tdiv 1099511627776| < 2 ^ 49 := by
    apply tdiv_abs_lt (by norm_num); exact s1.trans (by norm_num)
  have hd' := abs_lt.mp hd
  step as ⟨i, hi⟩
  have hi' : i.val = (s.val).tdiv 1099511627776 := by simpa using hi
  step as ⟨i1, h1⟩
  step with fourth_spec as ⟨i2, a1, a2⟩
  have a1' := abs_lt.mp a1
  step as ⟨r, hr⟩
  constructor
  · rw [abs_lt]; constructor <;> omega
  · have t := tdiv_real s.val (d := 1099511627776) (by norm_num)
    rw [← hi'] at t
    rw [Int.cast_zero, sub_zero, ← Finset.range_eq_Ico, ← Finset.sum_mul] at s2
    have habs : ∑ k ∈ Finset.range 27, |(evN k : ℝ)| ≤ 1300000000000 := by exact_mod_cast even_abs
    have e : ∑ k ∈ Finset.range 27, (evN k : ℝ) * (fourthR b (cen x) (n.val + k - 13) * 2 ^ 32) = lineR b (cen x) n.val * 2 ^ 72 := by
      unfold lineR; rw [Finset.sum_mul]; apply Finset.sum_congr rfl; intro k _; field_simp
    rw [e] at s2
    have s3 : |(s.val : ℝ) / 1099511627776 - lineR b (cen x) n.val * 2 ^ 32| ≤ 1.42 := by
      have : (s.val : ℝ) / 1099511627776 - lineR b (cen x) n.val * 2 ^ 32 = ((s.val : ℝ) - lineR b (cen x) n.val * 2 ^ 72) / 1099511627776 := by
        field_simp; ring
      rw [this, abs_div, abs_of_pos (by norm_num : (0 : ℝ) < 1099511627776), div_le_iff₀ (by norm_num)]
      calc _ ≤ _ := s2
        _ ≤ 1300000000000 * 1.2 := by gcongr
        _ ≤ _ := by norm_num
    have hrR : (r.val : ℝ) = i.val - i2.val := by rw [hr, h1]; push_cast; ring
    unfold offLineR
    rw [hrR, sub_mul]
    push_cast at t
    rw [abs_lt] at t a2 ⊢; rw [abs_le] at s3
    constructor <;> linarith [t.1, t.2, a2.1, a2.2, s3.1, s3.2]

theorem fade_spec (n : Usize) (hn : 22 ≤ n.val ∧ n.val < 63) :
    smooth.fade n ⦃ (r : I64) => r.val = fadeN n.val ∧ 0 ≤ r.val ∧ r.val ≤ 42 ⦄ := by
  unfold smooth.fade
  step as ⟨i, hi⟩
  step as ⟨i1, h1⟩
  step as ⟨a, ha⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨c, hc⟩
  unfold fadeN
  split
  · rename_i h
    have h' : a.val < c.val := by scalar_tac
    simp only [bind_ok]
    split
    · rename_i h4
      have h4' : a.val < 42 := by scalar_tac
      simp only [WP.spec_ok]; omega
    · rename_i h4
      have h4' : 42 ≤ a.val := by scalar_tac
      simp only [WP.spec_ok]; simp; omega
  · rename_i h
    have h' : c.val ≤ a.val := by scalar_tac
    simp only [bind_ok]
    split
    · rename_i h4
      have h4' : c.val < 42 := by scalar_tac
      simp only [WP.spec_ok]; omega
    · rename_i h4
      have h4' : 42 ≤ c.val := by scalar_tac
      simp only [WP.spec_ok]; simp; omega

theorem even_out_loop_spec (b : Array U64 88#usize) (x o : Array I64 88#usize) (mid : I64) (n : Usize) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 2 ^ 44) (hm : smooth.off_line b x 48#usize = ok mid) (hmb : |mid.val| < 2 ^ 50) (hn : 22 ≤ n.val ∧ n.val ≤ 63) :
    smooth.even_out_loop b x o mid n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val ∨ 63 ≤ m → ent y m = ent o m) ∧
      (∀ m, n.val ≤ m → m < 63 → (m = 48 → ent y m = ent x m) ∧
        |(ent y m : ℝ) - (ent x m + (offLineR b (cen x) m * 2 ^ 32 - mid.val) * fadeN m / 42)| < 4.7) ⦄ := by
  unfold smooth.even_out_loop
  have hlx : x.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 63 := by scalar_tac
    step as ⟨i, hi⟩
    have hi' : i.val = ent x n.val := by rw [hi, ent_get]
    have hxn := abs_le.mp (hx n.val (by omega))
    rw [← hi'] at hxn
    have hol : smooth.off_line b x n ⦃ (r : I64) => (|r.val| < 2 ^ 50 ∧ |(r.val : ℝ) - offLineR b (cen x) n.val * 2 ^ 32| < 3.7) ∧ (n.val = 48 → r = mid) ⦄ := by
      by_cases h : n.val = 48
      · have hn48 : n = 48#usize := by apply UScalar.eq_of_val_eq; simpa using h
        have := off_line_spec b x n hb hx (by omega)
        rw [hn48] at this ⊢
        rw [hm] at this ⊢
        simp only [WP.spec_ok] at this ⊢
        exact ⟨this, fun _ => trivial⟩
      · exact WP.spec_mono (off_line_spec b x n hb hx (by omega)) (fun r hr => ⟨hr, fun h2 => absurd h2 h⟩)
    apply WP.spec_bind hol
    intro i1 ⟨⟨a1, a2⟩, a3⟩
    have a1' := abs_lt.mp a1
    have hmb' := abs_lt.mp hmb
    step as ⟨i2, h2⟩
    step with fade_spec as ⟨i3, f1, f2, f3⟩
    have h4b : |i2.val * i3.val| ≤ 2 ^ 51 * 42 := by
      rw [abs_mul]; exact mul_le_mul (abs_le.mpr ⟨by omega, by omega⟩) (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
    have h4b' := abs_le.mp h4b
    step as ⟨i4, h4⟩
    have hd : |(i4.val).tdiv 42| < 2 ^ 51 + 1 := by
      apply tdiv_abs_lt (by norm_num); rw [h4]; exact h4b.trans (by norm_num)
    have hd' := abs_lt.mp hd
    step as ⟨i5, h5⟩
    have h5' : i5.val = (i4.val).tdiv 42 := by simpa using h5
    step as ⟨i6, h6⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hs := set_ent' ha (by omega)
    apply WP.spec_mono (even_out_loop_spec b x a mid n1 hb hx hm hmb (by omega))
    intro y ⟨g1, g2⟩
    refine ⟨fun m hm1 => ?_, fun m hm1 hm2 => ?_⟩
    · rw [g1 m (by omega), hs, ite_eq_right (by omega)]
    · by_cases h : m = n.val
      · subst h
        rw [g1 _ (by omega), hs, ite_eq_left rfl]
        constructor
        · intro h48
          have : i2.val = 0 := by rw [h2, a3 h48]; ring
          have h40 : i4.val = 0 := by rw [h4, this]; ring
          rw [h6, h5', h40, hi']; simp
        · have t := tdiv_real i4.val (d := 42) (by norm_num)
          rw [← h5'] at t
          have hfR : (i3.val : ℝ) = fadeN n.val := by exact_mod_cast f1
          have hf0 : (0 : ℝ) ≤ fadeN n.val := by rw [← hfR]; exact_mod_cast f2
          have hf42 : (fadeN n.val : ℝ) ≤ 42 := by rw [← hfR]; exact_mod_cast f3
          have h4R : (i4.val : ℝ) = (i1.val - mid.val) * fadeN n.val := by rw [h4, h2, ← hfR]; push_cast; ring
          rw [h4R] at t
          have k : |((i1.val : ℝ) - offLineR b (cen x) n.val * 2 ^ 32) * (fadeN n.val / 42)| ≤ 3.7 := by
            rw [abs_mul, abs_of_nonneg (by positivity : (0 : ℝ) ≤ fadeN n.val / 42)]
            have : (fadeN n.val : ℝ) / 42 ≤ 1 := by rw [div_le_one (by norm_num)]; exact hf42
            nlinarith [abs_nonneg ((i1.val : ℝ) - offLineR b (cen x) n.val * 2 ^ 32), (by positivity : (0 : ℝ) ≤ fadeN n.val / 42)]
          rw [h6, hi']; push_cast
          have e : (ent x n.val : ℝ) + i5.val - (ent x n.val + (offLineR b (cen x) n.val * 2 ^ 32 - mid.val) * fadeN n.val / 42)
              = (i5.val - (i1.val - mid.val) * fadeN n.val / (42 : ℤ)) + ((i1.val : ℝ) - offLineR b (cen x) n.val * 2 ^ 32) * (fadeN n.val / 42) := by push_cast; ring
          rw [e]
          rw [abs_lt] at t ⊢; rw [abs_le] at k
          constructor <;> linarith [t.1, t.2, k.1, k.2]
      · exact g2 m (by omega) hm2
  · rename_i hge
    have : n.val = 63 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨by simp, fun m h1 h2 => by omega⟩
termination_by 63 - n.val
decreasing_by omega

/-- `even`: from G2 to B5 each key moves by its share of how far its 4th partial is off the smooth line, less what A4 is off by; A4 and
all other keys stay exactly where they were. Refuses only what every curve refuses. -/
theorem even_spec (b : Array U64 88#usize) (x : Array I64 88#usize) :
    smooth.even b x ⦃ r => (Usable b x → ∃ o, r = some o ∧
        (∀ n < 88, n < 22 ∨ 63 ≤ n ∨ n = 48 → ent o n = ent x n) ∧
        (∀ n, 22 ≤ n → n < 63 → |cen o n - (cen x n + (offLineR b (cen x) n - offLineR b (cen x) 48) * (fadeN n / 42))| < 1 / 10 ^ 8)) ∧
      (¬ Usable b x → r = none) ⦄ := by
  unfold smooth.even
  step as ⟨b1, h1⟩
  split
  · rename_i hb1
    have hb := h1.mp hb1
    step as ⟨b2, h2⟩
    split
    · rename_i hb2
      have hx := h2.mp hb2
      have hol := off_line_spec b x 48#usize hb hx.half (by simp)
      obtain ⟨mid, hm, m1, m2⟩ := spec_get hol
      rw [hm]; simp only [bind_ok]
      unfold smooth.even_out
      apply WP.spec_bind (even_out_loop_spec b x x mid 22#usize hb hx.half hm m1 (by simp))
      intro y ⟨g1, g2⟩
      simp only [WP.spec_ok]
      refine ⟨fun _ => ⟨y, rfl, ?_, ?_⟩, fun h => absurd ⟨hb, hx⟩ h⟩
      · intro n hn h
        by_cases h48 : n = 48
        · exact (g2 n (by simp; omega) (by omega)).1 h48
        · exact g1 n (by simp; omega)
      · intro n hn1 hn2
        have g := (g2 n (by simpa using hn1) hn2).2
        have m2' : |(mid.val : ℝ) - offLineR b (cen x) 48 * 2 ^ 32| < 3.7 := by simpa using m2
        have f0 : (0 : ℝ) ≤ fadeN n / 42 := by
          have : (0 : ℤ) ≤ fadeN n := by unfold fadeN; omega
          have : (0 : ℝ) ≤ fadeN n := by exact_mod_cast this
          positivity
        have f1 : (fadeN n : ℝ) / 42 ≤ 1 := by
          have : fadeN n ≤ 42 := by unfold fadeN; omega
          rw [div_le_one (by norm_num)]; exact_mod_cast this
        have k : |((mid.val : ℝ) - offLineR b (cen x) 48 * 2 ^ 32) * (fadeN n / 42)| ≤ 3.7 := by
          rw [abs_mul, abs_of_nonneg f0]
          nlinarith [abs_nonneg ((mid.val : ℝ) - offLineR b (cen x) 48 * 2 ^ 32)]
        have e : cen y n - (cen x n + (offLineR b (cen x) n - offLineR b (cen x) 48) * (fadeN n / 42)) =
            (((ent y n : ℝ) - (ent x n + (offLineR b (cen x) n * 2 ^ 32 - mid.val) * fadeN n / 42))
              - ((mid.val : ℝ) - offLineR b (cen x) 48 * 2 ^ 32) * (fadeN n / 42)) / 2 ^ 32 := by
          unfold cen; field_simp; ring
        rw [e, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_lt_iff₀ (by positivity)]
        rw [abs_lt] at g ⊢; rw [abs_le] at k
        norm_num at g k ⊢
        constructor <;> linarith [g.1, g.2, k.1, k.2]
    · rename_i hb2
      simp only [WP.spec_ok]
      exact ⟨fun h => absurd (h2.mpr h.2) hb2, fun _ => trivial⟩
  · rename_i hb1
    simp only [WP.spec_ok]
    exact ⟨fun h => absurd (h1.mpr h.1) hb1, fun _ => trivial⟩

/-- A curve whose 4th partials already lie on a parabola from F♯1 to C7 has nothing to even out. -/
theorem off_line_parabola {b : Array U64 88#usize} {x : ℕ → ℝ} {p q r : ℝ}
    (h : ∀ m, 9 ≤ m → m ≤ 75 → fourthR b x m = p + q * m + r * m ^ 2) {n : ℕ} (hn : 22 ≤ n ∧ n < 63) : offLineR b x n = 0 := by
  obtain ⟨m0, m1, m2⟩ := even_moments
  have m0' : ∑ i ∈ Finset.range 27, (evN i : ℝ) = 2 ^ 40 := by exact_mod_cast m0
  have m1' : ∑ i ∈ Finset.range 27, (evN i : ℝ) * i = 13 * 2 ^ 40 := by exact_mod_cast m1
  have m2' : ∑ i ∈ Finset.range 27, (evN i : ℝ) * (i * i) = 169 * 2 ^ 40 := by exact_mod_cast m2
  unfold offLineR lineR
  have e : ∑ i ∈ Finset.range 27, (evN i : ℝ) / 2 ^ 40 * fourthR b x (n + i - 13) =
      ((p + q * (n - 13) + r * (n - 13) ^ 2) * ∑ i ∈ Finset.range 27, (evN i : ℝ) + (q + 2 * r * (n - 13)) * ∑ i ∈ Finset.range 27, (evN i : ℝ) * i
        + r * ∑ i ∈ Finset.range 27, (evN i : ℝ) * (i * i)) / 2 ^ 40 := by
    rw [Finset.mul_sum, Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib, ← Finset.sum_add_distrib, Finset.sum_div]
    apply Finset.sum_congr rfl
    intro i hi
    have hi' := Finset.mem_range.mp hi
    rw [h (n + i - 13) (by omega) (by omega)]
    have : ((n + i - 13 : ℕ) : ℝ) = n + i - 13 := by rw [Nat.cast_sub (by omega)]; push_cast; ring
    rw [this]; ring
  rw [e, m0', m1', m2', h n (by omega) (by omega)]
  field_simp; ring

theorem even_keeps_parabola (b : Array U64 88#usize) (x : Array I64 88#usize) (hb : Fine b) (hx : InRange x) {p q r : ℝ}
    (h : ∀ m, 9 ≤ m → m ≤ 75 → fourthR b (cen x) m = p + q * m + r * m ^ 2) :
    smooth.even b x ⦃ r => ∃ o, r = some o ∧ ∀ n < 88, |cen o n - cen x n| < 1 / 10 ^ 8 ⦄ := by
  apply WP.spec_mono (even_spec b x)
  intro r ⟨h1, _⟩
  obtain ⟨o, ho, k1, k2⟩ := h1 ⟨hb, hx⟩
  refine ⟨o, ho, fun n hn => ?_⟩
  by_cases hc : n < 22 ∨ 63 ≤ n ∨ n = 48
  · unfold cen; rw [k1 n hn hc]; simp
  · have := k2 n (by omega) (by omega)
    rw [off_line_parabola h (by omega), off_line_parabola h (n := 48) (by omega)] at this
    simpa using this

/-! ## Thirds and sixths in order -/

/-- Frequency in Hz of partial k of key n on curve x (cents), with A4's nominal pitch at a4 (2^-32 Hz). -/
def freqR (b : Array U64 88#usize) (x : ℕ → ℝ) (a4 : ℕ) (n k : ℕ) : ℝ :=
  partialR ((a4 : ℝ) / 2 ^ 32 * 2 ^ ((100 * ((n : ℝ) - 48) + x n) / 1200)) (bA b n) k

/-- Beats per second of an interval between partial i of key lo and partial j of key hi, counted so that faster is larger: minor
thirds (three semitones) are narrow, the others wide. -/
def rateR (b : Array U64 88#usize) (x : ℕ → ℝ) (a4 : ℕ) (lo hi i j : ℕ) : ℝ :=
  if hi - lo = 3 then freqR b x a4 lo i - freqR b x a4 hi j else freqR b x a4 hi j - freqR b x a4 lo i

/-- Entry q of row w of the table of windows. -/
def win (w q : ℕ) : ℕ := ((tables.WINDOWS.val[w]!).val[q]!).val

/-- Every pair of thirds and sixths in the table beats in the right order, by more than m beats per second. -/
def InOrder (b : Array U64 88#usize) (x : ℕ → ℝ) (a4 : ℕ) (m : ℝ) : Prop :=
  ∀ w < 30, rateR b x a4 (win w 0) (win w 1) (win w 2) (win w 3) + m < rateR b x a4 (win w 4) (win w 5) (win w 6) (win w 7)

theorem win_table : ∀ w < 30, ∀ s ∈ [0, 4], 32 ≤ win w s ∧ win w s ≤ win w (s + 1) ∧ win w (s + 1) ≤ 48 ∧
    1 ≤ win w (s + 2) ∧ win w (s + 2) ≤ 6 ∧ 1 ≤ win w (s + 3) ∧ win w (s + 3) ≤ 6 := by
  unfold win; simp only [global_simps]; decide

theorem two_rpow_near {t : ℝ} (h : |t| ≤ 1 / 2) : |(2 : ℝ) ^ t - 1| ≤ 2 * |t| := by
  have l : ∀ u : ℝ, 0 ≤ u → u ≤ 1 / 2 → 1 - u ≤ (2 : ℝ) ^ (-u) ∧ (2 : ℝ) ^ u ≤ 1 + 2 * u := by
    intro u h0 h1
    have a := two_rpow_neg_ge h0
    refine ⟨a, ?_⟩
    have p := two_rpow_pos u
    have e : (2 : ℝ) ^ u * (2 : ℝ) ^ (-u) = 1 := by rw [← Real.rpow_add (by norm_num)]; simp
    have : (2 : ℝ) ^ u * (1 - u) ≤ 1 := (mul_le_mul_of_nonneg_left a p.le).trans e.le
    by_contra hc
    push Not at hc
    nlinarith
  rcases le_total 0 t with h0 | h0
  · rw [abs_of_nonneg h0] at h ⊢
    have := (l t h0 h).2
    have h1 : (1 : ℝ) ≤ 2 ^ t := Real.one_le_rpow (by norm_num) h0
    rw [abs_of_nonneg (by linarith)]; linarith
  · rw [abs_of_nonpos h0] at h ⊢
    have := (l (-t) (by linarith) h).1
    rw [neg_neg] at this
    have h1 : (2 : ℝ) ^ t ≤ 1 := Real.rpow_le_one_of_one_le_of_nonpos (by norm_num) h0
    rw [abs_of_nonpos (by linarith)]; linarith

/-- The pitch `partial_freq` aims at is the partial's true frequency. -/
theorem shift_freq (b : Array U64 88#usize) (x : ℕ → ℝ) (a4 n k : ℕ) :
    shiftR ((a4 : ℝ) * k) (100 * ((n : ℝ) - 48) + pOff (bA b n) ((k : ℝ) ^ 2) + x n) = freqR b x a4 n k * 2 ^ 32 := by
  have h1 : (0 : ℝ) < 1 + (k : ℝ) ^ 2 * bA b n := by have := bA_nonneg b n; positivity
  have e : (2 : ℝ) ^ (pOff (bA b n) ((k : ℝ) ^ 2) / 1200) = Real.sqrt (1 + (k : ℝ) ^ 2 * bA b n) := by
    unfold pOff
    rw [Real.sqrt_eq_rpow, show 600 * Real.logb 2 (1 + (k : ℝ) ^ 2 * bA b n) / 1200 = Real.logb 2 (1 + (k : ℝ) ^ 2 * bA b n) * (1 / 2) by ring,
      Real.rpow_mul (by norm_num), Real.rpow_logb (by norm_num) (by norm_num) h1]
  unfold freqR partialR shiftR
  rw [← e, show (100 * ((n : ℝ) - 48) + pOff (bA b n) ((k : ℝ) ^ 2) + x n) / 1200
    = (100 * ((n : ℝ) - 48) + x n) / 1200 + pOff (bA b n) ((k : ℝ) ^ 2) / 1200 by ring, Real.rpow_add (by norm_num)]
  field_simp

theorem freq_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (v : I64) (k a4 : U64) (n : Usize) (bn : U64) (hb : Fine b)
    (hv : v.val = ent x n.val) (hbn : bn = b.val[n.val]!) (hx : |ent x n.val| ≤ 1203 * 2 ^ 32) (hk : 1 ≤ k.val ∧ k.val ≤ 6)
    (ha : 0 < a4.val ∧ a4.val < 2 ^ 42) (hn : 32 ≤ n.val ∧ n.val ≤ 48) :
    curve.partial_freq v k a4 n bn ⦃ r => ∃ o : U64, r = some o ∧ o.val < 2 ^ 60 ∧ |(o.val : ℝ) / 2 ^ 32 - freqR b (cen x) a4.val n.val k.val| < 2 / 10 ^ 6 ⦄ := by
  have hbf : bn.val ≤ 2 ^ 48 := by rw [hbn]; exact hb _ (by omega)
  have hak : a4.val * k.val < 2 ^ 48 := by nlinarith [ha.2, hk.2]
  apply WP.spec_mono (partial_freq_spec v k a4 n bn (by rw [hv]; exact hx.trans (by norm_num)) (by omega) hak (by omega) hbf)
  rintro r ⟨c, c1, c2, _⟩
  have hkR : (1 : ℝ) ≤ k.val ∧ (k.val : ℝ) ≤ 6 := ⟨by exact_mod_cast hk.1, by exact_mod_cast hk.2⟩
  have hnR : (32 : ℝ) ≤ n.val ∧ (n.val : ℝ) ≤ 48 := ⟨by exact_mod_cast hn.1, by exact_mod_cast hn.2⟩
  have haR : (0 : ℝ) < a4.val ∧ (a4.val : ℝ) < 2 ^ 42 := ⟨by exact_mod_cast ha.1, by exact_mod_cast ha.2⟩
  have hB0 : 0 ≤ bR bn := by unfold bR; positivity
  have hB1 : bR bn ≤ 1 := by unfold bR; rw [div_le_one (by positivity)]; exact_mod_cast hbf
  have p0 : 0 ≤ pOff (bR bn) ((k.val : ℝ) ^ 2) := pOff_nonneg hB0 (by positivity)
  have p1 : pOff (bR bn) ((k.val : ℝ) ^ 2) ≤ 3600 := by
    unfold pOff
    have h1 : Real.logb 2 (1 + (k.val : ℝ) ^ 2 * bR bn) ≤ Real.logb 2 ((2 : ℝ) ^ 6) := by
      apply Real.logb_le_logb_of_le (by norm_num) (by positivity)
      nlinarith [hkR.1, hkR.2]
    rw [Real.logb_pow] at h1; norm_num at h1; linarith
  have hxR : |(ent x n.val : ℝ)| ≤ 1203 * 2 ^ 32 := by exact_mod_cast hx
  have hvR : (v.val : ℝ) = cen x n.val * 2 ^ 32 := by unfold cen; rw [hv]; field_simp
  have hcen : |cen x n.val| ≤ 1203 := by
    unfold cen; rw [abs_div, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_le_iff₀ (by positivity)]; exact hxR
  set c0 : ℝ := 100 * ((n.val : ℝ) - 48) + pOff (bA b n.val) ((k.val : ℝ) ^ 2) + cen x n.val with hc0
  have hbA : bA b n.val = bR bn := by unfold bA; rw [hbn]
  have d1 : |(c : ℝ) - c0 * 2 ^ 32| < 1.2 := by
    rw [hc0, hbA]
    rw [hvR] at c1
    have : (100 * ((n.val : ℝ) - 48) + pOff (bR bn) ((k.val : ℝ) ^ 2)) * 2 ^ 32 + cen x n.val * 2 ^ 32 =
      (100 * ((n.val : ℝ) - 48) + pOff (bR bn) ((k.val : ℝ) ^ 2) + cen x n.val) * 2 ^ 32 := by ring
    rwa [this] at c1
  have c0b : -2803 ≤ c0 ∧ c0 ≤ 4803 := by
    rw [abs_le] at hcen
    rw [hc0, hbA]; constructor <;> linarith [hcen.1, hcen.2]
  have hcc : |c| < 12000 * 2 ^ 32 := by
    have : |(c : ℝ)| < 12000 * 2 ^ 32 := by
      rw [abs_lt] at d1 ⊢; norm_num at d1 ⊢
      constructor <;> linarith [d1.1, d1.2, c0b.1, c0b.2]
    exact_mod_cast this
  obtain ⟨o, ho, o1, o2⟩ := c2 hcc
  have hF := shift_freq b (cen x) a4.val n.val k.val
  rw [← hc0] at hF
  set A : ℝ := (a4.val : ℝ) * k.val with hA
  have hA0 : 0 < A := by rw [hA]; nlinarith [haR.1, hkR.1]
  have hA1 : A ≤ 2 ^ 42 * 6 := by rw [hA]; exact mul_le_mul haR.2.le hkR.2 (by linarith [hkR.1]) (by positivity)
  set F : ℝ := shiftR A c0 with hFd
  have hF0 : 0 < F := by rw [hFd]; unfold shiftR; exact mul_pos hA0 (two_rpow_pos _)
  have hF1 : F ≤ 2 ^ 50 := by
    rw [hFd]; unfold shiftR
    have : (2 : ℝ) ^ (c0 / 1200) ≤ (2 : ℝ) ^ (5 : ℝ) := by
      apply Real.rpow_le_rpow_of_exponent_le (by norm_num); rw [div_le_iff₀ (by norm_num)]; linarith [c0b.2]
    have h32 : (2 : ℝ) ^ (5 : ℝ) = 32 := by rw [show (5 : ℝ) = ((5 : ℕ) : ℝ) by norm_num, Real.rpow_natCast]; norm_num
    rw [h32] at this
    calc _ ≤ (2 ^ 42 * 6 : ℝ) * 32 := mul_le_mul hA1 this (two_rpow_pos _).le (by positivity)
      _ ≤ _ := by norm_num
  set t : ℝ := ((c : ℝ) / 2 ^ 32 - c0) / 1200 with ht
  have ht1 : |t| ≤ 1 / 2 ^ 41 := by
    have : t = ((c : ℝ) - c0 * 2 ^ 32) / (1200 * 2 ^ 32) := by rw [ht]; field_simp
    rw [this, abs_div, abs_of_pos (by positivity : (0 : ℝ) < 1200 * 2 ^ 32), div_le_iff₀ (by positivity)]
    refine d1.le.trans ?_; norm_num
  have hG : shiftR A ((c : ℝ) / 2 ^ 32) = F * 2 ^ t := by
    rw [hFd]; unfold shiftR
    rw [show (c : ℝ) / 2 ^ 32 / 1200 = c0 / 1200 + t by rw [ht]; ring, Real.rpow_add (by norm_num)]; ring
  rw [hG] at o1 o2
  have hn := two_rpow_near (ht1.trans (by norm_num))
  have hn2 : |(2 : ℝ) ^ t - 1| ≤ 1 / 2 ^ 40 := hn.trans (by calc _ ≤ 2 * (1 / 2 ^ 41 : ℝ) := by gcongr
                                                        _ = _ := by norm_num)
  rw [abs_le] at hn2
  have g1 : F * 2 ^ t ≤ F + 2 ^ 10 := by nlinarith [hn2.2]
  have g2 : F - 2 ^ 10 ≤ F * 2 ^ t := by nlinarith [hn2.1]
  have g3 : F * 2 ^ t * (1 / 2 ^ 43) ≤ 2 ^ 8 := by norm_num at g1 hF1 ⊢; linarith
  have hup : (o.val : ℝ) ≤ F + 2 ^ 10 := o1.trans g1
  have hlow : F - 2 ^ 10 - 2 ^ 8 - 1 < o.val := by linarith
  refine ⟨o, ho, ?_, ?_⟩
  · have : (o.val : ℝ) < 2 ^ 60 := lt_of_le_of_lt (hup.trans (add_le_add_left hF1 _)) (by norm_num)
    exact_mod_cast this
  · rw [show freqR b (cen x) a4.val n.val k.val = F / 2 ^ 32 by rw [hF]; field_simp, ← sub_div, abs_div,
      abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32), div_lt_iff₀ (by positivity), abs_lt]
    norm_num at hup hlow ⊢
    constructor <;> linarith

theorem rate_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (a4 : U64) (lo hi : Usize) (i j : U64) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 1203 * 2 ^ 32) (ha : 0 < a4.val ∧ a4.val < 2 ^ 42) (hlo : 32 ≤ lo.val) (hlh : lo.val ≤ hi.val) (hhi : hi.val ≤ 48)
    (h1 : 1 ≤ i.val ∧ i.val ≤ 6) (h2 : 1 ≤ j.val ∧ j.val ≤ 6) :
    smooth.rate b x a4 lo hi i j ⦃ r => ∃ v : I64, r = some v ∧ |(v.val : ℝ) / 2 ^ 32 - rateR b (cen x) a4.val lo.val hi.val i.val j.val| < 4 / 10 ^ 6 ⦄ := by
  unfold smooth.rate
  have hlx : x.val.length = 88 := by simp
  have hlb : b.val.length = 88 := by simp
  step as ⟨i1, e1⟩
  step as ⟨i2, e2⟩
  apply WP.spec_bind (freq_spec b x i1 j a4 hi i2 hb (by rw [e1, ent_get]) (by rw [e2, get_eq]) (hx _ (by omega)) h2 ha (by omega))
  rintro r ⟨u, hu, u1, u2⟩
  rw [hu]; simp only
  step as ⟨i3, e3⟩
  step as ⟨i4, e4⟩
  apply WP.spec_bind (freq_spec b x i3 i a4 lo i4 hb (by rw [e3, ent_get]) (by rw [e4, get_eq]) (hx _ (by omega)) h1 ha (by omega))
  rintro r2 ⟨l, hl, l1, l2⟩
  rw [hl]; simp only
  rw [ite_eq_right (by scalar_tac), ite_eq_right (by scalar_tac)]
  step as ⟨i5, e5⟩
  have e5' : i5.val = hi.val - lo.val := by omega
  rw [abs_lt] at u2 l2
  split
  · rename_i h
    have h' : hi.val - lo.val = 3 := by rw [← e5', h]; rfl
    step as ⟨i6, e6⟩
    step as ⟨i7, e7⟩
    step as ⟨i8, e8⟩
    refine ⟨i8, rfl, ?_⟩
    unfold rateR; rw [ite_eq_left h', e8, e6, e7]; push_cast
    rw [sub_div, abs_lt]; constructor <;> linarith [u2.1, u2.2, l2.1, l2.2]
  · rename_i h
    have h' : ¬ hi.val - lo.val = 3 := by
      intro h3; apply h; apply UScalar.eq_of_val_eq; rw [e5', h3]; rfl
    step as ⟨i6, e6⟩
    step as ⟨i7, e7⟩
    step as ⟨i8, e8⟩
    refine ⟨i8, rfl, ?_⟩
    unfold rateR; rw [ite_eq_right h', e8, e6, e7]; push_cast
    rw [sub_div, abs_lt]; constructor <;> linarith [u2.1, u2.2, l2.1, l2.2]

theorem holds_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (a4 : U64) (margin : I64) (w : Usize) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 1203 * 2 ^ 32) (ha : 0 < a4.val ∧ a4.val < 2 ^ 42) (hw : w.val < 30) :
    smooth.holds b x a4 margin w ⦃ (r : Bool) => r = true →
      rateR b (cen x) a4.val (win w.val 0) (win w.val 1) (win w.val 2) (win w.val 3) + (margin.val / 2 ^ 32 - 1 / 10 ^ 5)
        < rateR b (cen x) a4.val (win w.val 4) (win w.val 5) (win w.val 6) (win w.val 7) ⦄ := by
  unfold smooth.holds
  have hlW : tables.WINDOWS.val.length = 30 := by simp
  obtain ⟨t1, t2, t3, t4, t5, t6, t7⟩ := win_table w.val hw 0 (by simp)
  obtain ⟨s1, s2, s3, s4, s5, s6, s7⟩ := win_table w.val hw 4 (by simp)
  simp only [Nat.zero_add] at t2 t3 t4 t5 t6 t7
  norm_num at s2 s3 s4 s5 s6 s7
  step as ⟨v, hv⟩
  have hlv : v.val.length = 8 := by simp
  have hvw : ∀ q, (hq : q < v.val.length) → (v.val[q]).val = win w.val q := by
    intro q hq; unfold win; rw [← get_eq hq, hv, get_eq (by omega : w.val < tables.WINDOWS.val.length)]
  step as ⟨i, h0⟩
  have h0' : i.val = win w.val 0 := by rw [h0]; exact hvw _ _
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  have h2' : i2.val = win w.val 1 := by rw [h2]; exact hvw _ _
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  have h4' : i4.val = win w.val 2 := by rw [h4]; exact hvw _ _
  step as ⟨i5, h5⟩
  have h5' : i5.val = win w.val 3 := by rw [h5]; exact hvw _ _
  step with rate_spec as ⟨o, l, hl, l1⟩
  rw [hl]; simp only
  step as ⟨i6, h6⟩
  have h6' : i6.val = win w.val 4 := by rw [h6]; exact hvw _ _
  step as ⟨i7, h7⟩
  step as ⟨i8, h8⟩
  have h8' : i8.val = win w.val 5 := by rw [h8]; exact hvw _ _
  step as ⟨i9, h9⟩
  step as ⟨i10, h10⟩
  have h10' : i10.val = win w.val 6 := by rw [h10]; exact hvw _ _
  step as ⟨i11, h11⟩
  have h11' : i11.val = win w.val 7 := by rw [h11]; exact hvw _ _
  step with rate_spec as ⟨o2, m, hm, m1⟩
  rw [hm]; simp only
  step as ⟨i12, h12⟩
  step as ⟨i13, h13⟩
  step as ⟨i14, h14⟩
  step as ⟨i15, h15⟩
  intro hr
  have hlt : l.val + margin.val < m.val := by
    have : i15.val < i12.val := by simpa using hr
    rw [h15, h13, h14, h12] at this; exact this
  have hltR : (l.val : ℝ) / 2 ^ 32 + margin.val / 2 ^ 32 < m.val / 2 ^ 32 := by
    rw [← add_div]; gcongr; exact_mod_cast hlt
  rw [h1, h0', h3, h2', h4', h5'] at l1
  rw [h7, h6', h9, h8', h10', h11'] at m1
  rw [abs_lt] at l1 m1
  linarith [l1.1, l1.2, m1.1, m1.2]

theorem ordered_loop_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (a4 : U64) (margin : I64) (w : Usize) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 1203 * 2 ^ 32) (ha : 0 < a4.val ∧ a4.val < 2 ^ 42) (hw : w.val ≤ 30) :
    smooth.ordered_loop b x a4 margin w ⦃ (r : Bool) => r = true → ∀ k, w.val ≤ k → k < 30 →
      rateR b (cen x) a4.val (win k 0) (win k 1) (win k 2) (win k 3) + (margin.val / 2 ^ 32 - 1 / 10 ^ 5)
        < rateR b (cen x) a4.val (win k 4) (win k 5) (win k 6) (win k 7) ⦄ := by
  unfold smooth.ordered_loop
  have hl : (Slice.len (Array.to_slice tables.WINDOWS)).val = 30 := by simp
  step as ⟨s, hs⟩
  split
  · rename_i h
    have h' : w.val < 30 := by scalar_tac
    step with holds_spec as ⟨b1, h1⟩
    split
    · rename_i hb1
      step as ⟨w1, hw1⟩
      have hw1' : w1.val = w.val + 1 := hw1
      apply WP.spec_mono (ordered_loop_spec b x a4 margin w1 hb hx ha (by omega))
      intro r hr hrt k k1 k2
      by_cases hk : k = w.val
      · rw [hk]; exact h1 hb1
      · exact hr hrt k (by omega) k2
    · simp
  · rename_i h
    have h' : 30 ≤ w.val := by scalar_tac
    simp only [WP.spec_ok]
    intro _ k k1 k2; omega
termination_by 30 - w.val
decreasing_by omega

/-- `ordered` says yes only when all thirds and sixths from F3 to A4 really beat in order, by `margin` less a hundred-thousandth of a
beat per second for rounding. It never fails on a usable curve moved by up to 3 cents. -/
theorem ordered_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (a4 : U64) (margin : I64) (hb : Fine b)
    (hx : ∀ n < 88, |ent x n| ≤ 1203 * 2 ^ 32) (ha : 0 < a4.val ∧ a4.val < 2 ^ 42) :
    smooth.ordered b x a4 margin ⦃ (r : Bool) => r = true → InOrder b (cen x) a4.val (margin.val / 2 ^ 32 - 1 / 10 ^ 5) ⦄ := by
  unfold smooth.ordered
  apply WP.spec_mono (ordered_loop_spec b x a4 margin 0#usize hb hx ha (by simp))
  intro r hr hrt w hw
  exact hr hrt w (by simp) hw

theorem NUDGE_val : smooth.NUDGE.val = 3 * 2 ^ 32 := by simp [global_simps]

theorem nudged_loop_spec (x d o : Array I64 88#usize) (n : Usize) (hx : InRange x) (hn : 32 ≤ n.val ∧ n.val ≤ 48) :
    smooth.nudged_loop x d o n ⦃ r => ∀ y, r = some y →
      (∀ m, m < n.val ∨ 48 ≤ m → ent y m = ent o m) ∧ (∀ m, n.val ≤ m → m < 48 → |ent y m - ent x m| ≤ 3 * 2 ^ 32) ⦄ := by
  unfold smooth.nudged_loop
  have hN := NUDGE_val
  have hlx : x.val.length = 88 := by simp
  have hld : d.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 48 := by scalar_tac
    step as ⟨i, hi⟩
    split
    · simp
    · rename_i h1
      have h1' : i.val ≤ 3 * 2 ^ 32 := by scalar_tac
      step as ⟨i1, h2⟩
      split
      · simp
      · rename_i h3
        have h3' : -(3 * 2 ^ 32) ≤ i.val := by scalar_tac
        step as ⟨i2, h4⟩
        have h4' : i2.val = ent x n.val := by rw [h4, ent_get]
        have hxn := abs_le.mp (hx n.val (by omega))
        rw [← h4'] at hxn
        step as ⟨i3, h5⟩
        step as ⟨a, h6⟩
        step as ⟨n1, h7⟩
        have h7' : n1.val = n.val + 1 := h7
        have hs := set_ent' h6 (by omega)
        apply WP.spec_mono (nudged_loop_spec x d a n1 hx (by omega))
        intro r hr y hy
        obtain ⟨g1, g2⟩ := hr y hy
        refine ⟨fun m hm => ?_, fun m m1 m2 => ?_⟩
        · rw [g1 m (by omega), hs, ite_eq_right (by omega)]
        · by_cases h : m = n.val
          · rw [h, g1 _ (by omega), hs, ite_eq_left rfl, ← h4', h5, abs_le]; constructor <;> omega
          · exact g2 m (by omega) m2
  · rename_i hge
    have : n.val = 48 := by scalar_tac
    simp only [WP.spec_ok]
    intro y hy
    rw [Option.some.injEq] at hy
    rw [← hy]
    exact ⟨fun _ _ => rfl, fun m h1 h2 => by omega⟩
termination_by 48 - n.val
decreasing_by omega

/-- `settle`: gives back the curve it was given, or one that differs from it only from F3 to G♯4, by at most 3 cents a key, and has every
third and sixth of the table in order by at least a tenth of a beat per second (less rounding). It refuses only unusable curves
and reference pitches of 0 or from 1024 Hz. -/
theorem settle_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (a4 : U64) (d : Array I64 88#usize) :
    smooth.settle b x a4 d ⦃ r => (r = none ↔ ¬ (Usable b x ∧ 0 < a4.val ∧ a4.val < 2 ^ 42)) ∧ ∀ y, r = some y → y = x ∨
      ((∀ n, n < 32 ∨ 48 ≤ n → ent y n = ent x n) ∧ (∀ n < 88, |ent y n - ent x n| ≤ 3 * 2 ^ 32) ∧
        InOrder b (cen y) a4.val (1 / 10 - 1 / 10 ^ 5)) ⦄ := by
  unfold smooth.settle
  step as ⟨b1, h1⟩
  split
  · rename_i hb1
    have hb := h1.mp hb1
    step as ⟨b2, h2⟩
    split
    · rename_i hb2
      have hx := h2.mp hb2
      split
      · rename_i h0
        have h0' : a4.val = 0 := by rw [h0]; rfl
        simp only [WP.spec_ok]; exact ⟨by simp [h0'], by simp⟩
      · rename_i h0
        have h0' : 0 < a4.val := by scalar_tac
        split
        · rename_i h3
          have h3' : 2 ^ 42 ≤ a4.val := by scalar_tac
          simp only [WP.spec_ok]
          refine ⟨iff_of_true (by trivial) (fun h => ?_), by simp⟩
          have := h.2.2; omega
        · rename_i h3
          have h3' : a4.val < 2 ^ 42 := by scalar_tac
          have hU : ¬ ¬ (Usable b x ∧ 0 < a4.val ∧ a4.val < 2 ^ 42) := not_not.mpr ⟨⟨hb, hx⟩, h0', h3'⟩
          have same : ∀ r, r = some x → (r = none ↔ ¬ (Usable b x ∧ 0 < a4.val ∧ a4.val < 2 ^ 42)) ∧ ∀ y, r = some y → y = x ∨
              ((∀ n, n < 32 ∨ 48 ≤ n → ent y n = ent x n) ∧ (∀ n < 88, |ent y n - ent x n| ≤ 3 * 2 ^ 32) ∧
                InOrder b (cen y) a4.val (1 / 10 - 1 / 10 ^ 5)) := by
            intro r hr
            refine ⟨iff_of_false (by rw [hr]; simp) hU, fun y hy => Or.inl ?_⟩
            rw [hr, Option.some.injEq] at hy; exact hy.symm
          step with ordered_spec as ⟨b3, h4⟩
          · intro n hn; exact (hx n hn).trans (by norm_num)
          split
          · simp only [WP.spec_ok]; exact same _ rfl
          · unfold smooth.nudged
            apply WP.spec_bind (nudged_loop_spec x d x 32#usize hx (by simp))
            intro o ho
            match o, ho with
            | none, _ => simp only [WP.spec_ok]; exact same _ rfl
            | some y, ho =>
              obtain ⟨g1, g2⟩ := ho y rfl
              have g3 : ∀ n < 88, |ent y n - ent x n| ≤ 3 * 2 ^ 32 := by
                intro n hn
                by_cases h : n < 32 ∨ 48 ≤ n
                · rw [g1 n (by simpa using h)]; simp
                · exact g2 n (by simp; omega) (by omega)
              simp only
              step with ordered_spec as ⟨b4, h5⟩
              · intro n hn
                have k1 := abs_le.mp (g3 n hn); have k2 := abs_le.mp (hx n hn)
                rw [abs_le]; constructor <;> omega
              split
              · rename_i hb4
                simp only [WP.spec_ok]
                refine ⟨iff_of_false (by simp) hU, fun z hz => Or.inr ?_⟩
                rw [Option.some.injEq] at hz
                rw [← hz]
                refine ⟨fun n hn => g1 n (by simpa using hn), g3, fun w hw => ?_⟩
                have := h5 hb4 w hw
                have hm : (1 / 10 : ℝ) - 1 / 10 ^ 5 ≤ ((429496730#i64 : I64).val : ℝ) / 2 ^ 32 - 1 / 10 ^ 5 := by norm_num
                linarith
              · simp only [WP.spec_ok]; exact same _ rfl
    · rename_i hb2
      simp only [WP.spec_ok]
      exact ⟨iff_of_true (by trivial) (fun h => absurd (h2.mpr h.1.2) hb2), by simp⟩
  · rename_i hb1
    simp only [WP.spec_ok]
    exact ⟨iff_of_true (by trivial) (fun h => absurd (h1.mpr h.1.1) hb1), by simp⟩

end

end Tuning
