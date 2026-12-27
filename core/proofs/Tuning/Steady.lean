import Tuning.Pile
import Tuning.Span

/-! # "Tightest partials": where the search starts, and how what it finds becomes a curve -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec
attribute [-step] ent_spec ent_set_spec

/-! ## The start: a chain of octaves -/

/-- Cents partial k of key n sits above k times its first partial. -/
def stretchR (b : Array U64 88#usize) (n k : ℕ) : ℝ := pOff (bA b n) ((k : ℝ) ^ 2) - pOff (bA b n) 1

@[step]
theorem stretch_spec (b : Array U64 88#usize) (n : Usize) (k : U64) (hb : Fine b) (hn : n.val < 88) (hk : k.val ≤ 64) :
    pile.stretch b n k ⦃ (r : I64) => |r.val| < 2 ^ 46 ∧ |(r.val : ℝ) - stretchR b n.val k.val * 2 ^ 32| < 2.4 ⦄ := by
  unfold pile.stretch
  have hlen : b.val.length = 88 := by simp
  step as ⟨i, hi⟩
  have hi' : i = b.val[n.val]! := by rw [hi, get_eq]
  have hbi : i.val ≤ 2 ^ 48 := by rw [hi']; exact hb _ hn
  step as ⟨i1, a1, a2⟩
  step as ⟨i2, b1, b2⟩
  rw [abs_lt] at a1 b1
  step as ⟨r, hr⟩
  constructor
  · rw [abs_lt]; constructor <;> omega
  · unfold stretchR bA; rw [← hi', hr]
    have e : ((1 : ℕ) : ℝ) ^ 2 = 1 := by norm_num
    have b2 : |(i2.val : ℝ) - pOff (bR i) 1 * 2 ^ 32| < 1.2 := by simpa using b2
    push_cast
    rw [abs_lt] at a2 b2 ⊢
    constructor <;> linarith [a2.1, a2.2, b2.1, b2.2]

@[step]
theorem step_spec (x i : I64) (hx : |x.val| ≤ 2 ^ 48) (hi0 : 0 ≤ i.val) (hi1 : i.val ≤ 12) :
    pile.step x i ⦃ (r : I64) => r.val = (x.val * i.val).tdiv 12 ∧ |r.val| ≤ 2 ^ 48 ∧ |(r.val : ℝ) - (x.val : ℝ) * i.val / 12| < 1 ⦄ := by
  unfold pile.step
  have hb : |x.val * i.val| ≤ 2 ^ 48 * 12 := by
    rw [abs_mul]; exact mul_le_mul hx (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
  have hb' := abs_le.mp hb
  step as ⟨i1, h1⟩
  step as ⟨r, hr⟩
  have hr' : r.val = (x.val * i.val).tdiv 12 := by rw [← h1]; simpa using hr
  refine ⟨hr', ?_, ?_⟩
  · have h := tdiv_abs_mul_le (x.val * i.val) (d := 12) (by norm_num)
    rw [← hr'] at h; omega
  · have h := tdiv_real (x.val * i.val) (d := 12) (by norm_num)
    rw [← hr'] at h; push_cast at h; exact h

theorem guess_middle_loop_spec (s : Array I64 88#usize) (a3 a5 : I64) (i : Usize) (h3 : |a3.val| ≤ 2 ^ 48) (h5 : |a5.val| ≤ 2 ^ 48)
    (hi : i.val ≤ 12) :
    pile.guess_middle_loop s a3 a5 i ⦃ (y : Array I64 88#usize) =>
      (∀ n, (∀ j, i.val ≤ j → j < 12 → n ≠ 36 + j ∧ n ≠ 49 + j) → ent y n = ent s n) ∧
      (∀ j, i.val ≤ j → j < 12 → ent y (36 + j) = (a3.val * (12 - j)).tdiv 12 ∧ ent y (49 + j) = (a5.val * (j + 1)).tdiv 12) ⦄ := by
  unfold pile.guess_middle_loop
  split
  · rename_i hlt
    have hlt' : i.val < 12 := by scalar_tac
    step as ⟨i1, h1⟩
    step as ⟨i2, h2⟩
    have h2' : i2.val = 12 - (i.val : ℤ) := by rw [h2, h1]
    step as ⟨i3, e3, e3a, e3b⟩
    step as ⟨i4, h4⟩
    have h4' : i4.val = 36 + i.val := h4
    step as ⟨s1, hs1⟩
    step as ⟨i5, g5⟩
    step as ⟨i6, h6⟩
    have h6' : i6.val = (i.val : ℤ) + 1 := by rw [h6, g5]
    step as ⟨i7, e7, e7a, e7b⟩
    step as ⟨i8, h8⟩
    have h8' : i8.val = 49 + i.val := h8
    step as ⟨a, ha⟩
    step as ⟨i9, h9⟩
    have h9' : i9.val = i.val + 1 := h9
    have t1 := set_ent' hs1 (by omega)
    have t2 := set_ent' ha (by omega)
    apply WP.spec_mono (guess_middle_loop_spec a a3 a5 i9 h3 h5 (by omega))
    intro y ⟨p1, p2⟩
    constructor
    · intro n hn
      have := hn i.val le_rfl hlt'
      rw [p1 n (fun j j1 j2 => hn j (by omega) j2), t2, ite_eq_right (by omega), t1, ite_eq_right (by omega)]
    · intro j j1 j2
      by_cases h : j = i.val
      · subst h
        constructor
        · rw [p1 _ (fun j _ _ => by omega), t2, ite_eq_right (by omega), t1, ite_eq_left h4'.symm, e3, h2']
        · rw [p1 _ (fun j _ _ => by omega), t2, ite_eq_left h8'.symm, e7, h6']
      · exact p2 j (by omega) j2
  · rename_i hge
    have : 12 ≤ i.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun j h1 h2 => by omega⟩
termination_by 12 - i.val
decreasing_by omega

/-- One octave up in the start: 0.3 of a pure 4:2 octave and 0.7 of a pure 2:1 octave, first partial to first partial. -/
def upR (b : Array U64 88#usize) (n : ℕ) : ℝ := 0.3 * (stretchR b (n - 12) 4 - stretchR b n 2) + 0.7 * stretchR b (n - 12) 2

/-- One octave down: at the top a pure 6:3 octave, turning into a pure 10:5 octave at the bottom. -/
def downR (b : Array U64 88#usize) (n : ℕ) : ℝ :=
  (n : ℝ) / 36 * (stretchR b (n + 12) 3 - stretchR b n 6) + (1 - (n : ℝ) / 36) * (stretchR b (n + 12) 5 - stretchR b n 10)

theorem guess_up_loop_spec (b : Array U64 88#usize) (s : Array I64 88#usize) (n : Usize) (hb : Fine b) (hn : 61 ≤ n.val ∧ n.val ≤ 88)
    (hs : ∀ m, 48 ≤ m → m < n.val → |ent s m| ≤ 2 ^ 48 + m * 2 ^ 47) :
    pile.guess_up_loop b s n ⦃ (y : Array I64 88#usize) =>
      (∀ m, m < n.val → ent y m = ent s m) ∧ (∀ m, 48 ≤ m → m < 88 → |ent y m| ≤ 2 ^ 48 + m * 2 ^ 47) ∧
      (∀ m, n.val ≤ m → m < 88 → |((ent y m - ent y (m - 12) : ℤ) : ℝ) - upR b m * 2 ^ 32| < 4.2) ⦄ := by
  unfold pile.guess_up_loop
  have hK := KEYS_val
  have hlen : s.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨m, hm, hm'⟩
    have hm2 : m.val = n.val - 12 := by omega
    step as ⟨i, hi⟩
    have hi' : i.val = ent s (n.val - 12) := by unfold ent; rw [hi, get_eq (by omega)]; simp only [hm2]
    step as ⟨i1, a1, a2⟩
    step as ⟨i2, b1, b2⟩
    rw [abs_lt] at a1 b1
    step as ⟨i3, h3⟩
    step as ⟨i4, h4⟩
    step as ⟨i5, c1, c2⟩
    rw [abs_lt] at c1
    step as ⟨i6, h6⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = 3 * (i1.val - i2.val) + 7 * i5.val := by rw [h7, h4, h6, h3]
    step as ⟨i8, h8⟩
    have h8' : i8.val = i7.val.tdiv 10 := by simpa using h8
    have h8b : |i8.val| ≤ 2 ^ 47 := by
      have h := tdiv_abs_mul_le i7.val (d := 10) (by norm_num)
      rw [← h8'] at h
      have : |i7.val| ≤ 10 * 2 ^ 47 := by rw [abs_le]; constructor <;> omega
      omega
    have h8r := tdiv_real i7.val (d := 10) (by norm_num)
    rw [← h8', h7'] at h8r
    have hx1 := hs (n.val - 12) (by omega) (by omega)
    rw [← hi', abs_le] at hx1
    rw [abs_le] at h8b
    step as ⟨i9, h9⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have t := set_ent' ha (by omega)
    apply WP.spec_mono (guess_up_loop_spec b a n1 hb (by omega) (by
      intro m h1 h2
      rw [t]
      by_cases h : m = n.val
      · rw [ite_eq_left h, abs_le]; constructor <;> omega
      · rw [ite_eq_right h]; exact hs m h1 (by omega)))
    intro y ⟨p1, p2, p3⟩
    refine ⟨?_, p2, ?_⟩
    · intro m hm; rw [p1 m (by omega), t, ite_eq_right (by omega)]
    · intro m h1 h2
      by_cases h : m = n.val
      · subst h
        rw [p1 _ (by omega), p1 _ (by omega), t, t, ite_eq_left rfl, ite_eq_right (by omega), ← hi', h9]
        have e : i.val + i8.val - i.val = i8.val := by ring
        rw [e]; unfold upR
        rw [hm2] at a2 c2
        push_cast at h8r
        rw [abs_lt] at a2 b2 c2 h8r ⊢
        constructor <;> linarith [a2.1, a2.2, b2.1, b2.2, c2.1, c2.2, h8r.1, h8r.2]
      · exact p3 m (by omega) h2
  · rename_i hge
    have : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h1 h2 => hs m h1 (by omega), fun m h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

theorem guess_down_loop_spec (b : Array U64 88#usize) (s : Array I64 88#usize) (n : Usize) (hb : Fine b) (hn : n.val ≤ 36)
    (hs : ∀ m, n.val ≤ m → m < 48 → |ent s m| ≤ 2 ^ 48 + (88 - m) * 2 ^ 47) :
    pile.guess_down_loop b s n ⦃ (y : Array I64 88#usize) =>
      (∀ m, n.val ≤ m → ent y m = ent s m) ∧ (∀ m, m < 48 → |ent y m| ≤ 2 ^ 48 + (88 - m) * 2 ^ 47) ∧
      (∀ m, m < n.val → |((ent y m - ent y (m + 12) : ℤ) : ℝ) - downR b m * 2 ^ 32| < 5.8) ⦄ := by
  unfold pile.guess_down_loop
  have hlen : s.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : 0 < n.val := by scalar_tac
    step as ⟨n1, hn1, hn1'⟩
    have hn2 : n1.val = n.val - 1 := by omega
    step as ⟨m, hm⟩
    have hm2 : m.val = n1.val + 12 := hm
    step as ⟨u, hu⟩
    step as ⟨i, hi⟩
    have hi' : i.val = ent s (n1.val + 12) := by unfold ent; rw [hi, get_eq (by omega)]; simp only [hm2]
    step as ⟨i1, a1, a2⟩
    step as ⟨i2, b1, b2⟩
    rw [abs_lt] at a1 b1
    step as ⟨i3, h3⟩
    have q1 : |u.val * i3.val| ≤ 36 * 2 ^ 47 := by
      rw [abs_mul]; exact mul_le_mul (abs_le.mpr ⟨by omega, by omega⟩) (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
    have q1' := abs_le.mp q1
    step as ⟨i4, h4⟩
    step as ⟨i5, h5⟩
    step as ⟨i6, c1, c2⟩
    step as ⟨i7, d1, d2⟩
    rw [abs_lt] at c1 d1
    step as ⟨i8, h8⟩
    have q2 : |i5.val * i8.val| ≤ 36 * 2 ^ 47 := by
      rw [abs_mul]; exact mul_le_mul (abs_le.mpr ⟨by omega, by omega⟩) (abs_le.mpr ⟨by omega, by omega⟩) (abs_nonneg _) (by norm_num)
    have q2' := abs_le.mp q2
    step as ⟨i9, h9⟩
    step as ⟨i10, h10⟩
    have h10' : i10.val = (n1.val : ℤ) * (i1.val - i2.val) + (36 - (n1.val : ℤ)) * (i6.val - i7.val) := by
      rw [h10, h4, h9, h3, h5, h8, hu]
    have q3 : |i10.val| ≤ 36 * 2 ^ 47 := by
      have e1 : |u.val * i3.val| ≤ u.val * 2 ^ 47 := by
        rw [abs_mul, abs_of_nonneg (by omega : 0 ≤ u.val)]
        exact mul_le_mul_of_nonneg_left (abs_le.mpr ⟨by omega, by omega⟩) (by omega)
      have e2 : |i5.val * i8.val| ≤ i5.val * 2 ^ 47 := by
        rw [abs_mul, abs_of_nonneg (by omega : 0 ≤ i5.val)]
        exact mul_le_mul_of_nonneg_left (abs_le.mpr ⟨by omega, by omega⟩) (by omega)
      rw [abs_le] at e1 e2 ⊢
      constructor <;> omega
    step as ⟨i11, h11⟩
    have h11' : i11.val = i10.val.tdiv 36 := by simpa using h11
    have h11b : |i11.val| ≤ 2 ^ 47 := by
      have h := tdiv_abs_mul_le i10.val (d := 36) (by norm_num)
      rw [← h11'] at h; omega
    have h11r := tdiv_real i10.val (d := 36) (by norm_num)
    rw [← h11', h10'] at h11r
    have hx1 := hs (n1.val + 12) (by omega) (by omega)
    rw [← hi', abs_le] at hx1
    push_cast at hx1
    rw [abs_le] at h11b
    step as ⟨i12, h12⟩
    step as ⟨a, ha⟩
    have t := set_ent' ha (by omega)
    apply WP.spec_mono (guess_down_loop_spec b a n1 hb (by omega) (by
      intro m h1 h2
      rw [t]
      by_cases h : m = n1.val
      · rw [ite_eq_left h, abs_le]; constructor <;> omega
      · rw [ite_eq_right h]; exact hs m (by omega) h2))
    intro y ⟨p1, p2, p3⟩
    refine ⟨?_, p2, ?_⟩
    · intro m hm; rw [p1 m (by omega), t, ite_eq_right (by omega)]
    · intro m h1
      by_cases h : m = n1.val
      · subst h
        rw [p1 _ (by omega), p1 _ (by omega), t, t, ite_eq_left rfl, ite_eq_right (by omega), ← hi', h12]
        have e : i.val + i11.val - i.val = i11.val := by ring
        rw [e]; unfold downR
        rw [hm2] at a2 c2
        push_cast at h11r
        have n0 : (0 : ℝ) ≤ n1.val := Nat.cast_nonneg _
        have n36 : (n1.val : ℝ) ≤ 36 := by exact_mod_cast (by omega : n1.val ≤ 36)
        rw [abs_lt] at a2 b2 c2 d2 h11r ⊢
        have A1 : ((i1.val : ℝ) - i2.val) - (stretchR b (n1.val + 12) 3 - stretchR b n1.val 6) * 2 ^ 32 ≤ 4.8 := by linarith [a2.2, b2.1]
        have A2 : -4.8 ≤ ((i1.val : ℝ) - i2.val) - (stretchR b (n1.val + 12) 3 - stretchR b n1.val 6) * 2 ^ 32 := by linarith [a2.1, b2.2]
        have B1 : ((i6.val : ℝ) - i7.val) - (stretchR b (n1.val + 12) 5 - stretchR b n1.val 10) * 2 ^ 32 ≤ 4.8 := by linarith [c2.2, d2.1]
        have B2 : -4.8 ≤ ((i6.val : ℝ) - i7.val) - (stretchR b (n1.val + 12) 5 - stretchR b n1.val 10) * 2 ^ 32 := by linarith [c2.1, d2.2]
        have m1 := mul_le_mul_of_nonneg_left A1 n0
        have m2 := mul_le_mul_of_nonneg_left A2 n0
        have m3 := mul_le_mul_of_nonneg_left B1 (sub_nonneg.mpr n36)
        have m4 := mul_le_mul_of_nonneg_left B2 (sub_nonneg.mpr n36)
        constructor <;> linarith [h11r.1, h11r.2]
      · exact p3 m (by omega)
  · rename_i hge
    have : n.val = 0 := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun _ _ => by trivial, fun m h2 => hs m (by omega) h2, fun m h1 => by omega⟩
termination_by n.val
decreasing_by omega

/-- What the search starts from, first partials, each to within the stated number of 2^-32 cents. -/
structure IsGuess (b : Array U64 88#usize) (s : Array I64 88#usize) : Prop where
  /-- A4 is on pitch. -/
  a4 : ent s 48 = 0
  /-- A5 makes a pure 2:1 octave with it, and A3 a pure 4:2 octave. -/
  a5 : |(ent s 60 : ℝ) - stretchR b 48 2 * 2 ^ 32| < 2.4
  a3 : |(ent s 36 : ℝ) - (stretchR b 48 2 - stretchR b 36 4) * 2 ^ 32| < 4.8
  /-- The keys between them are evenly spaced. -/
  below : ∀ j ≤ 12, |(ent s (36 + j) : ℝ) - ent s 36 * (12 - (j : ℝ)) / 12| < 1
  above : ∀ j ≤ 12, |(ent s (48 + j) : ℝ) - ent s 60 * (j : ℝ) / 12| < 1
  /-- Octave by octave above A5 and below A3. -/
  up : ∀ n, 61 ≤ n → n < 88 → |((ent s n - ent s (n - 12) : ℤ) : ℝ) - upR b n * 2 ^ 32| < 4.2
  down : ∀ n < 36, |((ent s n - ent s (n + 12) : ℤ) : ℝ) - downR b n * 2 ^ 32| < 5.8

/-- `guess`: for any strings, the start is the recipe. -/
@[step]
theorem guess_spec (b : Array U64 88#usize) (hb : Fine b) : pile.guess b ⦃ (s : Array I64 88#usize) => IsGuess b s ⦄ := by
  unfold pile.guess
  step as ⟨a5, a1, a2⟩
  step as ⟨i, b1, b2⟩
  rw [abs_lt] at a1 b1
  step as ⟨a3, h3⟩
  have k5 : |a5.val| ≤ 2 ^ 48 := abs_le.mpr ⟨by omega, by omega⟩
  have k3 : |a3.val| ≤ 2 ^ 48 := abs_le.mpr ⟨by omega, by omega⟩
  unfold pile.guess_middle
  apply WP.spec_bind (guess_middle_loop_spec _ a3 a5 0#usize k3 k5 (by simp))
  intro s1 ⟨p1, p2⟩
  have p2' : ∀ j < 12, ent s1 (36 + j) = (a3.val * (12 - j)).tdiv 12 ∧ ent s1 (49 + j) = (a5.val * (j + 1)).tdiv 12 := fun j hj => p2 j (by simp) hj
  have e48 : ent s1 48 = 0 := by rw [p1 48 (fun j _ _ => by omega)]; simp [ent]
  have e36 : ent s1 36 = a3.val := by
    have := (p2' 0 (by norm_num)).1; simp only [Nat.add_zero, Nat.cast_zero, sub_zero] at this
    rw [this]; exact Int.mul_tdiv_cancel _ (by norm_num)
  have e60 : ent s1 60 = a5.val := by
    have := (p2' 11 (by norm_num)).2; norm_num at this
    rw [this]
  have r3 : ∀ j ≤ 12, |(ent s1 (36 + j) : ℝ) - a3.val * (12 - (j : ℝ)) / 12| < 1 := by
    intro j hj
    by_cases h : j = 12
    · subst h; rw [e48]; norm_num
    · rw [(p2' j (by omega)).1]
      have := tdiv_real (a3.val * (12 - (j : ℤ))) (d := 12) (by norm_num)
      push_cast at this; exact this
  have r5 : ∀ j ≤ 12, |(ent s1 (48 + j) : ℝ) - a5.val * (j : ℝ) / 12| < 1 := by
    intro j hj
    by_cases h : j = 0
    · subst h; rw [Nat.add_zero, e48]; norm_num
    · obtain ⟨l, rfl⟩ : ∃ l, j = l + 1 := ⟨j - 1, by omega⟩
      have e : 48 + (l + 1) = 49 + l := by ring
      rw [e, (p2' l (by omega)).2]
      have := tdiv_real (a5.val * ((l : ℤ) + 1)) (d := 12) (by norm_num)
      push_cast at this ⊢; exact this
  have sz : ∀ j ≤ 12, |ent s1 (36 + j)| ≤ 2 ^ 48 ∧ |ent s1 (48 + j)| ≤ 2 ^ 48 := by
    intro j hj
    have a := r3 j hj
    have c := r5 j hj
    have j0 : (0 : ℝ) ≤ j := Nat.cast_nonneg _
    have j1 : (j : ℝ) ≤ 12 := by exact_mod_cast hj
    have A3 : |(a3.val : ℝ)| ≤ 2 ^ 47 := by rw [← Int.cast_abs]; exact_mod_cast abs_le.mpr ⟨by omega, by omega⟩
    have A5 : |(a5.val : ℝ)| ≤ 2 ^ 47 := by rw [← Int.cast_abs]; exact_mod_cast abs_le.mpr ⟨by omega, by omega⟩
    rw [abs_le] at A3 A5
    rw [abs_lt] at a c
    constructor
    · have : |(ent s1 (36 + j) : ℝ)| ≤ 2 ^ 48 := by
        rw [abs_le]; constructor <;> nlinarith [a.1, a.2, A3.1, A3.2]
      exact_mod_cast this
    · have : |(ent s1 (48 + j) : ℝ)| ≤ 2 ^ 48 := by
        rw [abs_le]; constructor <;> nlinarith [c.1, c.2, A5.1, A5.2]
      exact_mod_cast this
  unfold pile.guess_up
  apply WP.spec_bind (guess_up_loop_spec b s1 61#usize hb (by simp) (by
    intro m h1 h2
    have h2' : m < 61 := by simpa using h2
    obtain ⟨j, rfl⟩ : ∃ j, m = 48 + j := ⟨m - 48, by omega⟩
    have := (sz j (by omega)).2
    rw [abs_le] at this ⊢; constructor <;> omega))
  intro s2 ⟨u1, u2, u3⟩
  have u1' : ∀ m < 61, ent s2 m = ent s1 m := fun m hm => u1 m (by simpa using hm)
  unfold pile.guess_down
  apply WP.spec_mono (guess_down_loop_spec b s2 36#usize hb (by simp) (by
    intro m h1 h2
    have h1' : 36 ≤ m := by simpa using h1
    obtain ⟨j, rfl⟩ : ∃ j, m = 36 + j := ⟨m - 36, by omega⟩
    have := (sz j (by omega)).1
    rw [u1' _ (by omega)]
    rw [abs_le] at this ⊢; constructor <;> omega))
  intro s3 ⟨d1, _, d3⟩
  have d1' : ∀ m, 36 ≤ m → ent s3 m = ent s2 m := fun m hm => d1 m (by simpa using hm)
  have f36 : ent s3 36 = a3.val := by rw [d1' _ le_rfl, u1' _ (by norm_num), e36]
  have f60 : ent s3 60 = a5.val := by rw [d1' _ (by norm_num), u1' _ (by norm_num), e60]
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · rw [d1' _ (by norm_num), u1' _ (by norm_num), e48]
  · rw [f60]; exact a2
  · rw [f36, h3]; push_cast
    rw [abs_lt] at a2 b2 ⊢
    constructor <;> linarith [a2.1, a2.2, b2.1, b2.2]
  · intro j hj; rw [f36, d1' _ (by omega), u1' _ (by omega)]; exact r3 j hj
  · intro j hj; rw [f60, d1' _ (by omega), u1' _ (by omega)]; exact r5 j hj
  · intro n h1 h2
    rw [d1' n (by omega), d1' _ (by omega)]
    exact u3 n (by simpa using h1) h2
  · intro n hn; exact d3 n (by simpa using hn)

/-! ## From three searches to one curve: how far they moved each key, evened out -/

/-- How much a key d keys away counts, times 2^26 (a bell curve four and a half keys wide). -/
def nearW (d : ℤ) : ℤ :=
  [67108864, 65044141, 59223365, 50656428, 40703584, 30724677, 21787058, 14513310, 9082197, 5339148, 2948558, 1529692, 745512].getD d.natAbs 0

theorem nearW_bound (d : ℤ) : 0 ≤ nearW d ∧ nearW d ≤ 2 ^ 26 := by
  unfold nearW
  by_cases h : d.natAbs < 13
  · generalize d.natAbs = k at h ⊢
    interval_cases k <;> simp
  · rw [List.getD_eq_default _ _ (by simp; omega)]; norm_num

theorem NEAR_get (i : Usize) (h : i.val < 13) : (pile.NEAR.val[i.val]!).val = nearW i.val := by
  unfold nearW pile.NEAR
  simp only [Int.natAbs_natCast]
  generalize i.val = k at h ⊢
  interval_cases k <;> rfl

/-- The keys whose movement counts for key n: up to twelve either side. -/
def around (n : ℕ) : Finset ℕ := Finset.Ico (n - 12) (min (n + 13) 88)

/-- A weighted sum over those keys, with the p-th power of the distance. -/
def sumZ (p : ℕ) (v : ℕ → ℤ) (a c n : ℕ) : ℤ := ∑ m ∈ Finset.Ico a c, nearW ((m : ℤ) - n) * ((m : ℤ) - n) ^ p * v m

/-- The same sum for real movements. -/
def sumR (p : ℕ) (v : ℕ → ℝ) (n : ℕ) : ℝ := ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * ((m : ℝ) - n) ^ p * v m

/-- The determinant of the straight-line fit. -/
def detR (n : ℕ) : ℝ := sumR 0 (fun _ => 1) n * sumR 2 (fun _ => 1) n - sumR 1 (fun _ => 1) n ^ 2

/-- What the fitted straight line reads at key n. -/
def fitAt (v : ℕ → ℝ) (n : ℕ) : ℝ := (sumR 2 (fun _ => 1) n * sumR 0 v n - sumR 1 (fun _ => 1) n * sumR 1 v n) / detR n

/-- How steep it is there. -/
def fitSlope (v : ℕ → ℝ) (n : ℕ) : ℝ := (sumR 0 (fun _ => 1) n * sumR 1 v n - sumR 1 (fun _ => 1) n * sumR 0 v n) / detR n

def detZ (n : ℕ) : ℤ := sumZ 0 (fun _ => 1) (n - 12) (min (n + 13) 88) n * sumZ 2 (fun _ => 1) (n - 12) (min (n + 13) 88) n
  - sumZ 1 (fun _ => 1) (n - 12) (min (n + 13) 88) n ^ 2

theorem detZ_pos : ∀ n < 88, 0 < detZ n := by decide +kernel

theorem sumR_cast (p : ℕ) (v : ℕ → ℤ) (n : ℕ) : ((sumZ p v (n - 12) (min (n + 13) 88) n : ℤ) : ℝ) = sumR p (fun m => (v m : ℝ)) n := by
  unfold sumZ sumR around; push_cast; rfl

theorem sumR_one (p n : ℕ) : ((sumZ p (fun _ => 1) (n - 12) (min (n + 13) 88) n : ℤ) : ℝ) = sumR p (fun _ => 1) n := by
  rw [sumR_cast]; simp

theorem detR_pos {n : ℕ} (hn : n < 88) : 0 < detR n := by
  have h : ((detZ n : ℤ) : ℝ) = detR n := by unfold detZ detR; push_cast; rw [sumR_one, sumR_one, sumR_one]
  rw [← h]; exact_mod_cast detZ_pos n hn

theorem sumR_lin (p : ℕ) (α β : ℝ) (v w : ℕ → ℝ) (n : ℕ) : sumR p (fun m => α * v m + β * w m) n = α * sumR p v n + β * sumR p w n := by
  unfold sumR; rw [Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]; exact Finset.sum_congr rfl fun _ _ => by ring

theorem sumR_shift (p : ℕ) (v : ℕ → ℝ) (n : ℕ) : sumR p (fun m => ((m : ℝ) - n) * v m) n = sumR (p + 1) v n := by
  unfold sumR; exact Finset.sum_congr rfl fun _ _ => by ring

/-- `fitAt` and `fitSlope` are the weighted straight-line fit: no other line comes closer to the movements of the keys around n. -/
theorem fitAt_best (v : ℕ → ℝ) {n : ℕ} (hn : n < 88) (α β : ℝ) :
    ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * (v m - (fitAt v n + fitSlope v n * ((m : ℝ) - n))) ^ 2
      ≤ ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * (v m - (α + β * ((m : ℝ) - n))) ^ 2 := by
  have hD := detR_pos hn
  have e1 : fitAt v n * detR n = sumR 2 (fun _ => 1) n * sumR 0 v n - sumR 1 (fun _ => 1) n * sumR 1 v n := div_mul_cancel₀ _ hD.ne'
  have e2 : fitSlope v n * detR n = sumR 0 (fun _ => 1) n * sumR 1 v n - sumR 1 (fun _ => 1) n * sumR 0 v n := div_mul_cancel₀ _ hD.ne'
  generalize fitAt v n = A at e1 ⊢
  generalize fitSlope v n = S at e2 ⊢
  have n0 : A * sumR 0 (fun _ => 1) n + S * sumR 1 (fun _ => 1) n = sumR 0 v n := by
    apply mul_right_cancel₀ hD.ne'
    have : (A * sumR 0 (fun _ => 1) n + S * sumR 1 (fun _ => 1) n) * detR n
        = (A * detR n) * sumR 0 (fun _ => 1) n + (S * detR n) * sumR 1 (fun _ => 1) n := by ring
    rw [this, e1, e2]; unfold detR; ring
  have n1 : A * sumR 1 (fun _ => 1) n + S * sumR 2 (fun _ => 1) n = sumR 1 v n := by
    apply mul_right_cancel₀ hD.ne'
    have : (A * sumR 1 (fun _ => 1) n + S * sumR 2 (fun _ => 1) n) * detR n
        = (A * detR n) * sumR 1 (fun _ => 1) n + (S * detR n) * sumR 2 (fun _ => 1) n := by ring
    rw [this, e1, e2]; unfold detR; ring
  have key : ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * (v m - (α + β * ((m : ℝ) - n))) ^ 2
      - ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * (v m - (A + S * ((m : ℝ) - n))) ^ 2
      = (∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * ((A - α) + (S - β) * ((m : ℝ) - n)) ^ 2)
        + 2 * (A - α) * (sumR 0 v n - (A * sumR 0 (fun _ => 1) n + S * sumR 1 (fun _ => 1) n))
        + 2 * (S - β) * (sumR 1 v n - (A * sumR 1 (fun _ => 1) n + S * sumR 2 (fun _ => 1) n)) := by
    unfold sumR
    simp only [Finset.mul_sum, ← Finset.sum_sub_distrib, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun _ _ => by ring
  rw [n0, n1] at key
  have pos : 0 ≤ ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * ((A - α) + (S - β) * ((m : ℝ) - n)) ^ 2 :=
    Finset.sum_nonneg fun m _ => mul_nonneg (by exact_mod_cast (nearW_bound _).1) (sq_nonneg _)
  linarith

/-- Movements on a straight line come back unchanged. -/
theorem fitAt_line {v : ℕ → ℝ} {n : ℕ} (hn : n < 88) (α β : ℝ) (h : ∀ m ∈ around n, v m = α + β * ((m : ℝ) - n)) : fitAt v n = α := by
  have hD := detR_pos hn
  have s : ∀ p, sumR p v n = α * sumR p (fun _ => 1) n + β * sumR (p + 1) (fun _ => 1) n := by
    intro p
    rw [← sumR_shift, ← sumR_lin]
    unfold sumR; exact Finset.sum_congr rfl fun m hm => by rw [h m hm]; ring
  unfold fitAt; rw [s 0, s 1, div_eq_iff hD.ne']; unfold detR; ring

def pullZ (n : ℕ) : ℤ := ∑ m ∈ Finset.Ico (n - 12) (min (n + 13) 88),
  nearW ((m : ℤ) - n) * |sumZ 2 (fun _ => 1) (n - 12) (min (n + 13) 88) n - sumZ 1 (fun _ => 1) (n - 12) (min (n + 13) 88) n * ((m : ℤ) - n)|

theorem pullZ_le : ∀ n < 88, 5 * pullZ n ≤ 7 * detZ n := by decide +kernel

/-- Movements all within e of a straight line give a result within 1.4 e of it, up to the last keys. -/
theorem fitAt_near {v : ℕ → ℝ} {n : ℕ} (hn : n < 88) {α β e : ℝ} (h : ∀ m ∈ around n, |v m - (α + β * ((m : ℝ) - n))| ≤ e) :
    |fitAt v n - α| ≤ 1.4 * e := by
  have hD := detR_pos hn
  have he : 0 ≤ e := (abs_nonneg _).trans (h n (by unfold around; rw [Finset.mem_Ico]; omega))
  have hl := fitAt_line (v := fun m => α + β * ((m : ℝ) - n)) hn α β fun _ _ => rfl
  have d : fitAt v n - α = (∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * (sumR 2 (fun _ => 1) n - sumR 1 (fun _ => 1) n * ((m : ℝ) - n))
      * (v m - (α + β * ((m : ℝ) - n)))) / detR n := by
    have : fitAt v n - α = fitAt v n - fitAt (fun m => α + β * ((m : ℝ) - n)) n := by rw [hl]
    rw [this]; unfold fitAt; rw [← sub_div]; congr 1
    generalize sumR 2 (fun _ => 1) n = X
    generalize sumR 1 (fun _ => 1) n = Y
    unfold sumR
    simp only [Finset.mul_sum, ← Finset.sum_sub_distrib]
    exact Finset.sum_congr rfl fun _ _ => by ring
  rw [d, abs_div, abs_of_pos hD, div_le_iff₀ hD]
  have p1 : ((pullZ n : ℤ) : ℝ) = ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * |sumR 2 (fun _ => 1) n - sumR 1 (fun _ => 1) n * ((m : ℝ) - n)| := by
    unfold pullZ around; push_cast; rw [sumR_one, sumR_one]
  have p2 : ((detZ n : ℤ) : ℝ) = detR n := by unfold detZ detR; push_cast; rw [sumR_one, sumR_one, sumR_one]
  have p3 : (5 : ℝ) * pullZ n ≤ 7 * detZ n := by exact_mod_cast pullZ_le n hn
  calc _ ≤ ∑ m ∈ around n, |(nearW ((m : ℤ) - n) : ℝ) * (sumR 2 (fun _ => 1) n - sumR 1 (fun _ => 1) n * ((m : ℝ) - n)) * (v m - (α + β * ((m : ℝ) - n)))| :=
        Finset.abs_sum_le_sum_abs _ _
    _ ≤ ∑ m ∈ around n, (nearW ((m : ℤ) - n) : ℝ) * |sumR 2 (fun _ => 1) n - sumR 1 (fun _ => 1) n * ((m : ℝ) - n)| * e := by
        apply Finset.sum_le_sum; intro m hm
        have w0 : (0 : ℝ) ≤ nearW ((m : ℤ) - n) := by exact_mod_cast (nearW_bound _).1
        rw [abs_mul, abs_mul, abs_of_nonneg w0]
        exact mul_le_mul_of_nonneg_left (h m hm) (mul_nonneg w0 (abs_nonneg _))
    _ = pullZ n * e := by rw [← Finset.sum_mul, p1]
    _ ≤ _ := by rw [p2] at p3; nlinarith

theorem sumZ_first (p : ℕ) (v : ℕ → ℤ) {a c : ℕ} (n : ℕ) (h : a < c) :
    sumZ p v a c n = nearW ((a : ℤ) - n) * ((a : ℤ) - n) ^ p * v a + sumZ p v (a + 1) c n := Finset.sum_eq_sum_Ico_succ_bot h _

theorem mul_abs_le {a b A B : ℤ} (h1 : |a| ≤ A) (h2 : |b| ≤ B) : |a * b| ≤ A * B := by
  rw [abs_mul]; exact mul_le_mul h1 h2 (abs_nonneg _) ((abs_nonneg _).trans h1)

theorem steadied_loop_spec (v : Array I64 88#usize) (n : Usize) (w x y xx xy : I128) (m last : Usize) (c : ℕ)
    (hn : n.val < 88) (hm : n.val ≤ m.val + 12) (hl : last.val ≤ n.val + 12) (hl' : last.val < 88) (hml : m.val ≤ last.val + 1)
    (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) (hc : c + last.val + 1 ≤ m.val + 25)
    (hw : |w.val| ≤ c * 2 ^ 26) (hx : |x.val| ≤ c * 2 ^ 30) (hy : |y.val| ≤ c * 2 ^ 70) (hxx : |xx.val| ≤ c * 2 ^ 34) (hxy : |xy.val| ≤ c * 2 ^ 74) :
    pile.steadied_loop v n w x y xx xy m last ⦃ (r : I128 × I128 × I128 × I128 × I128) =>
      r.1.val = w.val + sumZ 0 (fun _ => 1) m.val (last.val + 1) n.val ∧ r.2.1.val = x.val + sumZ 1 (fun _ => 1) m.val (last.val + 1) n.val ∧
      r.2.2.1.val = y.val + sumZ 0 (ent v) m.val (last.val + 1) n.val ∧ r.2.2.2.1.val = xx.val + sumZ 2 (fun _ => 1) m.val (last.val + 1) n.val ∧
      r.2.2.2.2.val = xy.val + sumZ 1 (ent v) m.val (last.val + 1) n.val ∧
      |r.1.val| ≤ 25 * 2 ^ 26 ∧ |r.2.1.val| ≤ 25 * 2 ^ 30 ∧ |r.2.2.1.val| ≤ 25 * 2 ^ 70 ∧ |r.2.2.2.1.val| ≤ 25 * 2 ^ 34 ∧
      |r.2.2.2.2.val| ≤ 25 * 2 ^ 74 ⦄ := by
  unfold pile.steadied_loop
  have hlen : v.val.length = 88 := by simp
  have hN : pile.NEAR.val.length = 13 := by simp
  have hcb : (c : ℤ) ≤ 25 := by omega
  split
  · rename_i hlt
    have hlt' : m.val ≤ last.val := by scalar_tac
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨d, hd⟩
    have hd' : d.val = (m.val : ℤ) - n.val := by rw [hd, hi, hi1]
    have hd1 : (if d < 0#i64 then -. d else ok d) ⦃ (r : I64) => r.val = |d.val| ⦄ := by
      split
      · rename_i h
        have h' : d.val < 0 := by scalar_tac
        step as ⟨r, hr⟩
        rw [hr, abs_of_neg h']
      · rename_i h
        have h' : 0 ≤ d.val := by scalar_tac
        simp only [WP.spec_ok]; rw [abs_of_nonneg h']
    apply WP.spec_bind hd1
    intro d1 hd1
    have hda : |d.val| ≤ 12 := by rw [abs_le]; constructor <;> omega
    have hd0 := abs_nonneg d.val
    step as ⟨i2, hi2⟩
    have hi2' : (i2.val : ℤ) = |d.val| := by rw [hi2, hd1]
    step as ⟨i3, hi3⟩
    have q0 : i3.val = nearW ((m.val : ℤ) - n.val) := by
      rw [hi3]
      have := NEAR_get i2 (by omega)
      rw [getElem!_pos pile.NEAR.val i2.val (by omega)] at this
      rw [this, hi2', ← hd']; unfold nearW; rw [Int.natAbs_abs]
    have q1 := nearW_bound ((m.val : ℤ) - n.val)
    rw [← q0] at q1
    step as ⟨q, hq⟩
    step as ⟨e, he⟩
    step as ⟨i4, hi4⟩
    have hi4' : i4.val = ent v m.val := by unfold ent; rw [hi4, get_eq]
    step as ⟨z, hz⟩
    have zb : |z.val| ≤ 2 ^ 44 := by rw [hz, hi4']; exact hv _ (by omega)
    have qb : |q.val| ≤ 2 ^ 26 := by rw [hq, abs_of_nonneg q1.1]; exact q1.2
    have eb : |e.val| ≤ 12 := by rw [he]; exact hda
    have b1 := mul_abs_le qb eb
    have b2 := mul_abs_le qb zb
    have b3 := mul_abs_le b1 eb
    have b4 := mul_abs_le b1 zb
    rw [abs_le] at hw hx hy hxx hxy qb b1 b2 b3 b4
    step as ⟨w1, hw1⟩
    step as ⟨i5, hi5⟩
    step as ⟨x1, hx1⟩
    step as ⟨i6, hi6⟩
    step as ⟨y1, hy1⟩
    rw [← hi5] at b3 b4
    step as ⟨i7, hi7⟩
    step as ⟨xx1, hxx1⟩
    step as ⟨i8, hi8⟩
    step as ⟨xy1, hxy1⟩
    step as ⟨m1, hm1⟩
    have hm1' : m1.val = m.val + 1 := hm1
    apply WP.spec_mono (steadied_loop_spec v n w1 x1 y1 xx1 xy1 m1 last (c + 1) hn (by omega) hl hl' (by omega) hv (by omega)
      (by rw [abs_le]; push_cast; constructor <;> omega) (by rw [abs_le]; push_cast; constructor <;> omega)
      (by rw [abs_le]; push_cast; constructor <;> omega) (by rw [abs_le]; push_cast; constructor <;> omega)
      (by rw [abs_le]; push_cast; constructor <;> omega))
    intro r ⟨r1, r2, r3, r4, r5, r6⟩
    rw [hm1'] at r1 r2 r3 r4 r5
    have hE : e.val = (m.val : ℤ) - n.val := by rw [he, hd']
    have hQ : q.val = nearW ((m.val : ℤ) - n.val) := by rw [hq, q0]
    have hZ : z.val = ent v m.val := by rw [hz, hi4']
    refine ⟨?_, ?_, ?_, ?_, ?_, r6⟩
    · rw [r1, sumZ_first _ _ _ (by omega : m.val < last.val + 1), hw1, hQ]; ring
    · rw [r2, sumZ_first _ _ _ (by omega : m.val < last.val + 1), hx1, hi5, hQ, hE]; ring
    · rw [r3, sumZ_first _ _ _ (by omega : m.val < last.val + 1), hy1, hi6, hQ, hZ]; ring
    · rw [r4, sumZ_first _ _ _ (by omega : m.val < last.val + 1), hxx1, hi7, hi5, hQ, hE]; ring
    · rw [r5, sumZ_first _ _ _ (by omega : m.val < last.val + 1), hxy1, hi8, hi5, hQ, hE, hZ]; ring
  · rename_i hge
    have : last.val + 1 ≤ m.val := by scalar_tac
    simp only [WP.spec_ok]
    have z0 : ∀ p f, sumZ p f m.val (last.val + 1) n.val = 0 := fun p f => by unfold sumZ; rw [Finset.Ico_eq_empty (by omega)]; rfl
    simp only [z0, add_zero, true_and]
    exact ⟨hw.trans (by omega), hx.trans (by omega), hy.trans (by omega), hxx.trans (by omega), hxy.trans (by omega)⟩
termination_by last.val + 1 - m.val
decreasing_by omega

/-- `steadied`: what the weighted straight-line fit to the keys up to twelve either side reads at key n, to one unit. -/
@[step]
theorem steadied_spec (v : Array I64 88#usize) (n : Usize) (hn : n.val < 88) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) :
    pile.steadied v n ⦃ (r : I64) => |(r.val : ℝ) - fitAt (fun m => (ent v m : ℝ)) n.val| < 1 ∧ |r.val| ≤ 2 ^ 45 ⦄ := by
  unfold pile.steadied
  have hK := KEYS_val
  have s1 : (if n < 12#usize then ok 0#usize else n - 12#usize) ⦃ (r : Usize) => r.val = n.val - 12 ⦄ := by
    split
    · rename_i h
      have h' : n.val < 12 := by scalar_tac
      simp only [WP.spec_ok]; simp; omega
    · rename_i h
      have h' : 12 ≤ n.val := by scalar_tac
      step as ⟨r, hr⟩
      omega
  apply WP.spec_bind s1
  intro m hm
  step as ⟨i, hi⟩
  have s2 : (if i < KEYS then ok i else KEYS - 1#usize) ⦃ (r : Usize) => r.val + 1 = min (n.val + 13) 88 ⦄ := by
    split
    · rename_i h
      have h' : i.val < 88 := by scalar_tac
      simp only [WP.spec_ok]; omega
    · rename_i h
      have h' : 88 ≤ i.val := by scalar_tac
      step as ⟨r, hr⟩
      omega
  apply WP.spec_bind s2
  intro last hl
  apply WP.spec_bind (steadied_loop_spec v n 0#i128 0#i128 0#i128 0#i128 0#i128 m last 0 hn (by omega) (by omega) (by omega) (by omega) hv
    (by omega) (by simp) (by simp) (by simp) (by simp) (by simp))
  rintro ⟨w, x, y, xx, xy⟩ ⟨r1, r2, r3, r4, r5, b1, b2, b3, b4, b5⟩
  have z0 : (0#i128 : I128).val = 0 := by simp
  simp only [hl, hm, z0, zero_add] at r1 r2 r3 r4 r5 b1 b2 b3 b4 b5 ⊢
  have c1 := mul_abs_le b4 b3
  have c2 := mul_abs_le b2 b5
  have c3 := mul_abs_le b1 b4
  have c4 := mul_abs_le b2 b2
  have hdet : w.val * xx.val - x.val * x.val = detZ n.val := by rw [r1, r2, r4]; unfold detZ; ring
  have hpos := detZ_pos n.val hn
  rw [abs_le] at c1 c2 c3 c4
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  step as ⟨i3, h3⟩
  step as ⟨i4, h4⟩
  step as ⟨i5, h5⟩
  step as ⟨i6, h6⟩
  have h6' : i6.val = detZ n.val := by rw [h6, h4, h5, hdet]
  step as ⟨i7, h7⟩
  have h7' : i7.val = i3.val.tdiv (detZ n.val) := by rw [← h6']; simpa using h7
  have t := tdiv_real i3.val hpos
  have hD : ((detZ n.val : ℤ) : ℝ) = detR n.val := by unfold detZ detR; push_cast; rw [sumR_one, sumR_one, sumR_one]
  have e : (i3.val : ℝ) / (detZ n.val : ℤ) = fitAt (fun m => (ent v m : ℝ)) n.val := by
    unfold fitAt; rw [hD, h3, h1, h2, r2, r3, r4, r5]; push_cast; rw [sumR_one, sumR_one, sumR_cast, sumR_cast]
  rw [← h7', e] at t
  have f := fitAt_near (v := fun m => (ent v m : ℝ)) (α := 0) (β := 0) (e := 2 ^ 44) hn (by
    intro m hm
    have : m < 88 := by unfold around at hm; rw [Finset.mem_Ico] at hm; omega
    simp only [zero_mul, add_zero, sub_zero]
    rw [← Int.cast_abs]; exact_mod_cast hv m this)
  have bnd : |i7.val| ≤ 2 ^ 45 := by
    have : |(i7.val : ℝ)| ≤ 2 ^ 45 := by
      rw [abs_lt] at t; rw [sub_zero, abs_le] at f; rw [abs_le]
      constructor <;> linarith [t.1, t.2, f.1, f.2]
    exact_mod_cast this
  have cst : (IScalar.cast .I64 i7).val = i7.val := by
    rw [abs_le] at bnd
    have := cast_ii .I64 i7 (by constructor <;> scalar_tac)
    simpa [lift] using this
  rw [cst]; exact ⟨t, bnd⟩

/-- Movements on a straight line across those keys come back unchanged, to a unit. -/
theorem steadied_line (v : Array I64 88#usize) (n : Usize) (hn : n.val < 88) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) (α β : ℝ)
    (h : ∀ m ∈ around n.val, (ent v m : ℝ) = α + β * ((m : ℝ) - n.val)) :
    pile.steadied v n ⦃ (r : I64) => |(r.val : ℝ) - α| < 1 ⦄ := by
  apply WP.spec_mono (steadied_spec v n hn hv)
  intro r ⟨h1, _⟩; rwa [fitAt_line hn α β h] at h1

/-- And movements within e of a straight line come back within 1.4 e of it. -/
theorem steadied_near (v : Array I64 88#usize) (n : Usize) (hn : n.val < 88) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) (α β e : ℝ)
    (h : ∀ m ∈ around n.val, |(ent v m : ℝ) - (α + β * ((m : ℝ) - n.val))| ≤ e) :
    pile.steadied v n ⦃ (r : I64) => |(r.val : ℝ) - α| < 1.4 * e + 1 ⦄ := by
  apply WP.spec_mono (steadied_spec v n hn hv)
  intro r ⟨h1, _⟩
  have h2 := fitAt_near (v := fun m => (ent v m : ℝ)) hn h
  rw [abs_lt] at h1 ⊢; rw [abs_le] at h2
  constructor <;> linarith [h1.1, h1.2, h2.1, h2.2]

/-- `averaged`: how far, on average over the three searches, each key moved against A4, from the start; to one unit. The searches
place keys on whole cents. -/
theorem averaged_loop_spec (p q r start o : Array I64 88#usize) (n : Usize) (hn : n.val ≤ 88)
    (hp : ∀ k < 88, |ent p k| ≤ 1000) (hq : ∀ k < 88, |ent q k| ≤ 1000) (hr : ∀ k < 88, |ent r k| ≤ 1000)
    (hs : ∀ k < 88, |ent start k| ≤ 600 * 2 ^ 32) :
    pile.averaged_loop p q r start o n ⦃ (y : Array I64 88#usize) => (∀ k < n.val, ent y k = ent o k) ∧
      ∀ k, n.val ≤ k → k < 88 → |ent y k| ≤ 2 ^ 44 ∧
        |(ent y k : ℝ) - (((ent p k - ent p 48 + (ent q k - ent q 48) + (ent r k - ent r 48) : ℤ) : ℝ) / 3 * 2 ^ 32 - ent start k)| < 1 ⦄ := by
  unfold pile.averaged_loop
  have hK := KEYS_val
  have hC := CENT_val
  have l1 : p.val.length = 88 := by simp
  have l2 : q.val.length = 88 := by simp
  have l3 : r.val.length = 88 := by simp
  have l4 : start.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    have p1 := abs_le.mp (hp _ hlt'); have p2 := abs_le.mp (hp 48 (by norm_num))
    have q1 := abs_le.mp (hq _ hlt'); have q2 := abs_le.mp (hq 48 (by norm_num))
    have r1 := abs_le.mp (hr _ hlt'); have r2 := abs_le.mp (hr 48 (by norm_num))
    have s1 := abs_le.mp (hs _ hlt')
    step as ⟨i, hi⟩
    have hi : i.val = ent p n.val := by unfold ent; rw [hi, get_eq]
    step as ⟨i1, hi1⟩
    have hi1 : i1.val = ent p 48 := by unfold ent; rw [hi1, get_eq (by omega)]
    step as ⟨i2, h2⟩
    step as ⟨i3, hi3⟩
    have hi3 : i3.val = ent q n.val := by unfold ent; rw [hi3, get_eq]
    step as ⟨i4, h4⟩
    step as ⟨i5, hi5⟩
    have hi5 : i5.val = ent q 48 := by unfold ent; rw [hi5, get_eq (by omega)]
    step as ⟨i6, h6⟩
    step as ⟨i7, hi7⟩
    have hi7 : i7.val = ent r n.val := by unfold ent; rw [hi7, get_eq]
    step as ⟨i8, h8⟩
    step as ⟨i9, hi9⟩
    have hi9 : i9.val = ent r 48 := by unfold ent; rw [hi9, get_eq (by omega)]
    step as ⟨i10, h10⟩
    have h10' : i10.val = ent p n.val - ent p 48 + (ent q n.val - ent q 48) + (ent r n.val - ent r 48) := by omega
    have b10 : -6000 ≤ i10.val ∧ i10.val ≤ 6000 := by omega
    step as ⟨i11, h11⟩
    have h11' : i11.val = i10.val * 2 ^ 32 := by rw [h11, hC]
    step as ⟨i12, h12⟩
    have h12' : i12.val = i11.val.tdiv 3 := by simpa using h12
    have b12 := tdiv_abs_mul_le i11.val (d := 3) (by norm_num)
    have t := tdiv_real i11.val (d := 3) (by norm_num)
    have b11 : |i11.val| ≤ 6000 * 2 ^ 32 := by rw [abs_le]; constructor <;> omega
    rw [← h12'] at b12 t
    have b12' : |i12.val| ≤ 2000 * 2 ^ 32 := by omega
    rw [abs_le] at b12'
    step as ⟨i13, hi13⟩
    have hi13 : i13.val = ent start n.val := by unfold ent; rw [hi13, get_eq]
    step as ⟨i14, h14⟩
    step as ⟨a, ha⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hset := set_ent' ha (by omega)
    apply WP.spec_mono (averaged_loop_spec p q r start a n1 (by omega) hp hq hr hs)
    intro y ⟨y1, y2⟩
    refine ⟨fun k hk => by rw [y1 k (by omega), hset, ite_eq_right (by omega)], fun k k1 k2 => ?_⟩
    by_cases h : k = n.val
    · subst h
      rw [y1 _ (by omega), hset, ite_eq_left rfl]
      constructor
      · rw [abs_le]; constructor <;> omega
      · rw [← h10', h14, hi13]; rw [h11'] at t; push_cast at t ⊢
        rw [abs_lt] at t ⊢; constructor <;> linarith [t.1, t.2]
    · exact y2 k (by omega) k2
  · rename_i hge
    have : 88 ≤ n.val := by scalar_tac
    rw [WP.spec_ok]
    exact ⟨fun _ _ => rfl, fun k h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

@[step]
theorem averaged_spec (p q r start : Array I64 88#usize)
    (hp : ∀ k < 88, |ent p k| ≤ 1000) (hq : ∀ k < 88, |ent q k| ≤ 1000) (hr : ∀ k < 88, |ent r k| ≤ 1000)
    (hs : ∀ k < 88, |ent start k| ≤ 600 * 2 ^ 32) :
    pile.averaged p q r start ⦃ (y : Array I64 88#usize) => ∀ k < 88, |ent y k| ≤ 2 ^ 44 ∧
        |(ent y k : ℝ) - (((ent p k - ent p 48 + (ent q k - ent q 48) + (ent r k - ent r 48) : ℤ) : ℝ) / 3 * 2 ^ 32 - ent start k)| < 1 ⦄ := by
  unfold pile.averaged
  apply WP.spec_mono (averaged_loop_spec p q r start _ 0#usize (by simp) hp hq hr hs)
  intro y ⟨_, h⟩ k hk; exact h k (by simp) hk

theorem finished_loop_spec (b : Array U64 88#usize) (start v : Array I64 88#usize) (a4 : I64) (o : Array I64 88#usize) (n : Usize)
    (hb : Fine b) (hn : n.val ≤ 88) (hs : ∀ k < 88, |ent start k| ≤ 600 * 2 ^ 32) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) (ha : |a4.val| ≤ 2 ^ 46) :
    pile.finished_loop b start v a4 o n ⦃ (y : Array I64 88#usize) => (∀ k < n.val, ent y k = ent o k) ∧
      ∀ k, n.val ≤ k → k < 88 →
        |(ent y k : ℝ) - (ent start k + fitAt (fun m => (ent v m : ℝ)) k - a4.val - pOff (bA b k) 1 * 2 ^ 32)| < 2.2 ⦄ := by
  unfold pile.finished_loop
  have hK := KEYS_val
  have l4 : start.val.length = 88 := by simp
  have l5 : b.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    have s1 := abs_le.mp (hs _ hlt')
    have a1 := abs_le.mp ha
    step as ⟨i, hi⟩
    have hi : i.val = ent start n.val := by unfold ent; rw [hi, get_eq]
    step as ⟨i1, t1, t2⟩
    rw [abs_le] at t2
    step as ⟨i2, h2⟩
    step as ⟨i3, h3⟩
    step as ⟨i4, hi4⟩
    have hi4 : i4 = b.val[n.val]! := by rw [hi4, get_eq]
    have hbi : i4.val ≤ 2 ^ 48 := by rw [hi4]; exact hb _ hlt'
    step as ⟨i5, u1, u2⟩
    rw [abs_lt] at u1
    have u2 : |(i5.val : ℝ) - pOff (bA b n.val) 1 * 2 ^ 32| < 1.2 := by unfold bA; rw [← hi4]; simpa using u2
    step as ⟨i6, h6⟩
    step as ⟨a, ha'⟩
    step as ⟨n1, hn1⟩
    have hn1' : n1.val = n.val + 1 := hn1
    have hset := set_ent' ha' (by omega)
    apply WP.spec_mono (finished_loop_spec b start v a4 a n1 hb (by omega) hs hv ha)
    intro y ⟨y1, y2⟩
    refine ⟨fun k hk => by rw [y1 k (by omega), hset, ite_eq_right (by omega)], fun k k1 k2 => ?_⟩
    by_cases h : k = n.val
    · subst h
      rw [y1 _ (by omega), hset, ite_eq_left rfl, h6, h3, h2, hi]; push_cast
      rw [abs_lt] at t1 u2 ⊢; constructor <;> linarith [t1.1, t1.2, u2.1, u2.2]
    · exact y2 k (by omega) k2
  · rename_i hge
    have : 88 ≤ n.val := by scalar_tac
    rw [WP.spec_ok]
    exact ⟨fun _ _ => rfl, fun k h1 h2 => by omega⟩
termination_by 88 - n.val
decreasing_by omega

/-- `finished`: the start plus the evened-out movements, against A4, less what stiffness adds to each key's own first partial; to
3.2 units. -/
@[step]
theorem finished_spec (b : Array U64 88#usize) (start v : Array I64 88#usize)
    (hb : Fine b) (hs : ∀ k < 88, |ent start k| ≤ 600 * 2 ^ 32) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44) :
    pile.finished b start v ⦃ (y : Array I64 88#usize) => ∀ k < 88,
        |(ent y k : ℝ) - ((ent start k + fitAt (fun m => (ent v m : ℝ)) k) - (ent start 48 + fitAt (fun m => (ent v m : ℝ)) 48)
          - pOff (bA b k) 1 * 2 ^ 32)| < 3.2 ⦄ := by
  unfold pile.finished
  have l4 : start.val.length = 88 := by simp
  have s1 := abs_le.mp (hs 48 (by norm_num))
  step as ⟨i, hi⟩
  have hi : i.val = ent start 48 := by unfold ent; rw [hi, get_eq (by omega)]
  step as ⟨i1, t1, t2⟩
  rw [abs_le] at t2
  step as ⟨a4, h4⟩
  apply WP.spec_mono (finished_loop_spec b start v a4 _ 0#usize hb (by simp) hs hv (by rw [abs_le]; constructor <;> omega))
  intro y ⟨_, h⟩ k hk
  have := h k (by simp) hk
  rw [h4, hi] at this; push_cast at this
  rw [abs_lt] at t1 this ⊢; constructor <;> linarith [t1.1, t1.2, this.1, this.2]

/-! ## The whole curve -/

theorem energy_loop_some (bins : Slice pile.Bin) («to» : Usize) (s : U64) (low i : Usize) (ht : «to».val ≤ bins.val.length)
    (g : ∀ k, i.val ≤ k → k < «to».val → low.val ≤ atN bins k ∧ atN bins k < 12100)
    (r : ∀ k l, i.val ≤ k → k < l → l < «to».val → atN bins k < atN bins l)
    (h : s.val + ∑ k ∈ Finset.Ico i.val «to».val, enN bins k ≤ 2 ^ 47) :
    pile.energy_loop bins «to» s low i ⦃ (o : Option U64) => ∃ e, o = some e ∧ e.val = s.val + ∑ k ∈ Finset.Ico i.val «to».val, enN bins k ⦄ := by
  have hB := BINS_val
  have hM := MOST_val
  unfold pile.energy_loop
  split
  · rename_i hlt
    have hlt' : i.val < «to».val := by scalar_tac
    rw [Finset.sum_eq_sum_Ico_succ_bot hlt'] at h ⊢
    obtain ⟨g1, g2⟩ := g i.val le_rfl hlt'
    step as ⟨b, hb1, hb2⟩
    split
    · rename_i c; exfalso; have : b.at.val < low.val := by scalar_tac
      omega
    step as ⟨i1, hi1⟩
    split
    · rename_i c; exfalso; have : i1.val ≤ b.at.val := by scalar_tac
      omega
    split
    · rename_i c; exfalso; have : pile.MOST.val < b.energy.val := by scalar_tac
      omega
    step as ⟨low1, hl1⟩
    step as ⟨s1, hs1⟩
    split
    · rename_i c; exfalso; have : pile.MOST.val < s1.val := by scalar_tac
      omega
    step as ⟨i2, hi2⟩
    have hi2' : i2.val = i.val + 1 := hi2
    apply WP.spec_mono (energy_loop_some bins «to» s1 low1 i2 ht
      (fun k k1 k2 => by have := r i.val k le_rfl (by omega) k2; have := g k (by omega) k2; omega)
      (fun k l k1 k2 k3 => r k l (by omega) k2 k3) (by rw [hi2']; omega))
    rintro o ⟨e, e1, e2⟩
    exact ⟨e, e1, by rw [e2, hi2', hs1, hb2]; ring⟩
  · rename_i hge
    have hge' : «to».val ≤ i.val := by scalar_tac
    rw [WP.spec_ok]; exact ⟨s, rfl, by rw [Finset.Ico_eq_empty (by omega)]; simp⟩
termination_by «to».val - i.val
decreasing_by omega

theorem total_loop_some (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (s : U64) (n : Usize) (hn : n.val ≤ 88) {all : ℕ}
    (G : Good bins ends all) (h : s.val = ∑ m ∈ Finset.range n.val, ∑ i ∈ Finset.Ico (eN ends m) (eN ends (m + 1)), enN bins i) :
    pile.total_loop bins ends s n ⦃ (o : Option U64) => ∃ v, o = some v ∧ v.val = all ⦄ := by
  have hM := MOST_val
  have hK := KEYS_val
  unfold pile.total_loop
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    have part : s.val + ∑ i ∈ Finset.Ico (eN ends n.val) (eN ends (n.val + 1)), enN bins i ≤ all := by
      rw [h, ← Finset.sum_range_succ (fun m => ∑ i ∈ Finset.Ico (eN ends m) (eN ends (m + 1)), enN bins i), ← G.sum]
      exact Finset.sum_le_sum_of_subset (Finset.range_mono (by omega))
    have most := G.most
    step as ⟨i, hi⟩
    step as ⟨i1, hi1⟩
    step as ⟨i2, hi2⟩
    have hi1' : i1.val = n.val + 1 := hi1
    rw [hi1'] at hi2
    have hle : i2.val ≤ bins.val.length := by rw [hi2]; exact (mono_le G.mono (by omega) (le_refl _)).trans G.len
    have z0 : (0#u64 : U64).val = 0 := by simp
    have z7 : (700#usize : Usize).val = 700 := by simp
    step with energy_loop_some as ⟨o, e, e1, e2⟩
    · intro k k1 k2; rw [z7]; exact G.grid _ hlt' k (by omega) (by omega)
    · intro k l k1 k2 k3; exact G.rise _ hlt' k l (by omega) k2 (by omega)
    rw [hi, hi2, zero_add] at e2
    rw [e1]; simp only
    step as ⟨s1, hs1⟩
    split
    · rename_i c; exfalso; have : pile.MOST.val < s1.val := by scalar_tac
      omega
    apply total_loop_some bins ends s1 i1 (by omega) G
    rw [hi1', Finset.sum_range_succ, ← h, hs1, e2]
  · rename_i hge
    have hn' : n.val = 88 := by scalar_tac
    rw [WP.spec_ok]; exact ⟨s, rfl, by rw [h, hn', G.sum]⟩
termination_by 88 - n.val
decreasing_by omega

/-- `total` gives a number exactly when the bins are good, and then it is all their energy. -/
theorem total_exact (bins : Slice pile.Bin) (ends : Array Usize 89#usize) (hm : ∀ m < 88, eN ends m ≤ eN ends (m + 1))
    (hl : eN ends 88 ≤ bins.val.length) :
    pile.total bins ends ⦃ (o : Option U64) => match o with | some all => Good bins ends all.val | none => ¬ ∃ all, Good bins ends all ⦄ := by
  by_cases h : ∃ all, Good bins ends all
  · obtain ⟨all, G⟩ := h
    unfold pile.total
    apply WP.spec_mono (total_loop_some bins ends 0#u64 0#usize (by simp) G (by simp))
    rintro o ⟨v, rfl, rfl⟩; exact G
  · apply WP.spec_mono (total_spec bins ends hm hl)
    intro o ho
    cases o with
    | none => exact h
    | some a => exact ho a rfl

/-- How far three searches that ended at p, q and r moved each key, on average, from the start s; in units of 2^-32 cents. -/
def moved (s p q r : Array I64 88#usize) (k : ℕ) : ℝ := (ent p k + ent q k + ent r k : ℝ) / 3 * 2 ^ 32 - ent s k

/-- The curve three such searches give: every key where the start has it, plus the movements around it evened out by a straight-line fit,
less the same at A4 (where the start is 0), less what stiffness adds to the key's own first partial; to 6.1 units. -/
def IsTight (b : Array U64 88#usize) (s p q r x : Array I64 88#usize) : Prop :=
  ∀ k < 88, |(ent x k : ℝ) - (ent s k + fitAt (moved s p q r) k - fitAt (moved s p q r) 48 - pOff (bA b k) 1 * 2 ^ 32)| < 6.1

theorem fitAt_close {v w : ℕ → ℝ} {e : ℝ} (h : ∀ k < 88, |v k - w k| ≤ e) {n : ℕ} (hn : n < 88) : |fitAt v n - fitAt w n| ≤ 1.4 * e := by
  have d : fitAt v n - fitAt w n = fitAt (fun k => 1 * v k + (-1) * w k) n := by
    unfold fitAt; rw [sumR_lin, sumR_lin, ← sub_div]; congr 1; ring
  have := fitAt_near (v := fun k => 1 * v k + (-1) * w k) hn (α := 0) (β := 0) (e := e) (by
    intro m hm
    have : m < 88 := by unfold around at hm; rw [Finset.mem_Ico] at hm; omega
    have := h m this
    simpa [sub_eq_add_neg] using this)
  rw [d]; simpa using this

/-- From where the searches end to the curve. -/
theorem curve_of_searches (b : Array U64 88#usize) (s p q r v : Array I64 88#usize) (hb : Fine b) (hs : ∀ k < 88, |ent s k| ≤ 600 * 2 ^ 32)
    (s0 : ent s 48 = 0) (hv : ∀ k < 88, |ent v k| ≤ 2 ^ 44 ∧ |(ent v k : ℝ) - moved s p q r k| < 1) :
    pile.finished b s v ⦃ x => IsTight b s p q r x ⦄ := by
  apply WP.spec_mono (finished_spec b s v hb hs fun k hk => (hv k hk).1)
  intro x hx k hk
  have c := fun n (hn : n < 88) => fitAt_close (v := fun m => (ent v m : ℝ)) (w := moved s p q r) (e := 1) (fun m hm => (hv m hm).2.le) hn
  have c1 := c k hk
  have c2 := c 48 (by norm_num)
  have hx := hx k hk
  rw [s0, Int.cast_zero] at hx
  rw [abs_lt] at hx ⊢; rw [abs_le] at c1 c2
  constructor <;> linarith [hx.1, hx.2, c1.1, c1.2, c2.1, c2.2]

/-- However the movements lie, the curve stays within 56 cents (and the rounding) of the start, less each key's own stiffness: a key moves
at most 30 cents, and those near A4 at most 10. -/
theorem IsTight.near {b : Array U64 88#usize} {bins : Slice pile.Bin} {ends : Array Usize 89#usize} {s p q r x : Array I64 88#usize}
    (h : IsTight b s p q r x) (hp : Searched bins ends (ent s) (ent p)) (hq : Searched bins ends (ent s) (ent q))
    (hr : Searched bins ends (ent s) (ent r)) : ∀ k < 88, |(ent x k : ℝ) - (ent s k - pOff (bA b k) 1 * 2 ^ 32)| ≤ 56 * 2 ^ 32 + 6.1 := by
  have m : ∀ k < 88, |moved s p q r k| ≤ (leashN k : ℝ) / 24 * 2 ^ 32 := by
    intro k hk
    have g : ∀ {y : Array I64 88#usize}, Searched bins ends (ent s) (ent y) → |(ent y k : ℝ) * 2 ^ 32 - ent s k| ≤ (leashN k : ℝ) / 24 * 2 ^ 32 := by
      intro y hy
      have := hy.leash k hk
      unfold OnLeash at this
      have : (24 : ℝ) * |(ent y k : ℝ) * 2 ^ 32 - ent s k| ≤ leashN k * 2 ^ 32 := by exact_mod_cast this
      rw [mul_comm, ← le_div_iff₀ (by norm_num)] at this
      exact this.trans (le_of_eq (by ring))
    have a := g hp; have c := g hq; have d := g hr
    unfold moved
    rw [abs_le] at a c d ⊢
    constructor <;> linarith [a.1, a.2, c.1, c.2, d.1, d.2]
  have f : ∀ n < 88, ∀ L : ℕ, (∀ k ∈ around n, leashN k ≤ L) → |fitAt (moved s p q r) n| ≤ 1.4 * ((L : ℝ) / 24 * 2 ^ 32) := by
    intro n hn L hL
    have := fitAt_near (v := moved s p q r) hn (α := 0) (β := 0) (e := (L : ℝ) / 24 * 2 ^ 32) (by
      intro k hk
      have k8 : k < 88 := by unfold around at hk; rw [Finset.mem_Ico] at hk; omega
      have l : (leashN k : ℝ) ≤ L := by exact_mod_cast hL k hk
      have := m k k8
      simp only [zero_mul, add_zero, sub_zero]
      linarith)
    simpa using this
  intro k hk
  have f1 := f k hk 720 (fun j hj => (leashN_range (by unfold around at hj; rw [Finset.mem_Ico] at hj; omega)).2)
  have f2 := f 48 (by norm_num) 240 (fun j hj => by
    unfold around at hj; rw [Finset.mem_Ico] at hj; unfold leashN; split_ifs <;> omega)
  have h := h k hk
  push_cast at f1 f2
  rw [abs_lt] at h; rw [abs_le] at f1 f2 ⊢
  constructor <;> linarith [h.1, h.2, f1.1, f1.2, f2.1, f2.2]

/-- **"Tightest partials", from start to end, for any strings and any bins.** It never fails.

When it gives a curve, the strings were fine and the bins good, and with s the chain of octaves of `IsGuess` there are three positions p, q
and r of the keys, each left by a search as `Searched` says (every key on its leash, A4 still, and the pile really tighter than at the start
unless no key moved), from which the curve follows as `IsTight` says. A4's first partial is then on pitch, and no key is further than 1200
cents from equal temperament.

When it gives none, the strings or the bins weren't good, or the start leaves 600 cents, or the curve leaves 1200. -/
theorem tightest_spec (b : Array U64 88#usize) (bins : Slice pile.Bin) (ends : Array Usize 89#usize) :
    pile.tightest b bins ends ⦃ (o : Option (Array I64 88#usize)) =>
      (∀ x, o = some x → Fine b ∧ (∃ all, Good bins ends all) ∧ ∃ s p q r, IsGuess b s ∧ (∀ k < 88, |ent s k| ≤ 600 * 2 ^ 32) ∧
        Searched bins ends (ent s) (ent p) ∧ Searched bins ends (ent s) (ent q) ∧ Searched bins ends (ent s) (ent r) ∧
        IsTight b s p q r x ∧ |(ent x 48 : ℝ) + pOff (bA b 48) 1 * 2 ^ 32| < 6.1 ∧ InRange x) ∧
      (o = none → ¬ Fine b ∨ (¬ ∃ all, Good bins ends all) ∨ ∃ s, IsGuess b s ∧ ((∃ k < 88, 600 * 2 ^ 32 < |ent s k|) ∨
        ∃ p q r x, Searched bins ends (ent s) (ent p) ∧ Searched bins ends (ent s) (ent q) ∧ Searched bins ends (ent s) (ent r) ∧
          IsTight b s p q r x ∧ ¬ InRange x)) ⦄ := by
  unfold pile.tightest
  apply WP.spec_bind (valid_spec b)
  intro b1 h1
  split
  swap
  · rename_i c; rw [WP.spec_ok]; exact ⟨fun x h => (by cases h), fun _ => Or.inl fun hb => c (h1.mpr hb)⟩
  rename_i c
  have hb := h1.mp c
  simp only
  apply WP.spec_bind (in_order_spec ends (Slice.len bins))
  intro b2 h2
  have hlen : (Slice.len bins).val = bins.val.length := by simp
  rw [hlen] at h2
  split
  swap
  · rename_i c; rw [WP.spec_ok]
    exact ⟨fun x h => (by cases h), fun _ => Or.inr (Or.inl fun ⟨all, G⟩ => c (h2.mpr ⟨G.mono, G.len⟩))⟩
  rename_i c2
  obtain ⟨m1, m2⟩ := h2.mp c2
  apply WP.spec_bind (total_exact bins ends m1 m2)
  rintro (_ | s) h3
  · simp only; rw [WP.spec_ok]; exact ⟨fun x h => (by cases h), fun _ => Or.inr (Or.inl h3)⟩
  simp only at h3 ⊢
  have most := h3.most
  apply WP.spec_bind (guess_spec b hb)
  intro start G
  apply WP.spec_bind (all_near_spec start)
  intro b3 h4
  split
  swap
  · rename_i c; rw [WP.spec_ok]
    refine ⟨fun x h => (by cases h), fun _ => Or.inr (Or.inr ⟨start, G, Or.inl ?_⟩)⟩
    by_contra c'; push Not at c'; exact c (h4.mpr c')
  rename_i c3
  have hs := h4.mp c3
  step as ⟨i1, hi1⟩
  step as ⟨i2, hi2⟩
  step as ⟨margin, hm⟩
  have hm' : (margin.val : ℤ) = ((s.val : ℕ) : ℤ) / 2 ^ 28 + 2 ^ 16 := by rw [hm, hi2, hi1]; push_cast; norm_num
  have hm2 : margin.val = marginN s.val := by rw [hm']; unfold marginN; push_cast; norm_num
  have s0 := G.a4
  have small : ∀ y, Searched bins ends (ent start) (ent y) → (∀ k < 88, |ent y k| ≤ 1000) ∧ ent y 48 = 0 := fun y hy =>
    ⟨fun k hk => ((hy.leash k hk).near hk (hs k hk)).trans (by norm_num), by rw [hy.a4, s0]; rfl⟩
  apply WP.spec_bind logs_spec
  intro t ht
  apply WP.spec_bind (settled_spec t bins ends start 0#usize margin s.val ht h3 hs hm2)
  rintro ⟨p, _⟩ ⟨p1, -⟩
  apply WP.spec_bind (settled_spec t bins ends start 1#usize margin s.val ht h3 hs hm2)
  rintro ⟨q, _⟩ ⟨q1, -⟩
  apply WP.spec_bind (settled_spec t bins ends start 2#usize margin s.val ht h3 hs hm2)
  rintro ⟨r, _⟩ ⟨r1, -⟩
  simp only at p1 q1 r1 ⊢
  obtain ⟨p2, p0⟩ := small p p1
  obtain ⟨q2, q0⟩ := small q q1
  obtain ⟨r2, r0⟩ := small r r1
  apply WP.spec_bind (averaged_spec p q r start p2 q2 r2 hs)
  intro v hv
  have hv' : ∀ k < 88, |ent v k| ≤ 2 ^ 44 ∧ |(ent v k : ℝ) - moved start p q r k| < 1 := by
    intro k hk
    have := hv k hk
    rw [p0, q0, r0] at this; unfold moved; push_cast at this; simpa using this
  apply WP.spec_bind (curve_of_searches b start p q r v hb hs s0 hv')
  intro x T
  apply WP.spec_bind (in_range_spec x)
  intro b4 h5
  split
  · rename_i c; rw [WP.spec_ok]
    refine ⟨fun x' h => ?_, fun h => by cases h⟩
    cases h
    refine ⟨hb, ⟨_, h3⟩, start, p, q, r, G, hs, p1, q1, r1, T, ?_, h5.mp c⟩
    have := T 48 (by norm_num)
    rw [s0] at this; push_cast at this
    have e : (ent x 48 : ℝ) - (0 + fitAt (moved start p q r) 48 - fitAt (moved start p q r) 48 - pOff (bA b 48) 1 * 2 ^ 32)
        = ent x 48 + pOff (bA b 48) 1 * 2 ^ 32 := by ring
    rwa [e] at this
  · rename_i c; rw [WP.spec_ok]
    exact ⟨fun x h => (by cases h), fun _ => Or.inr (Or.inr ⟨start, G, Or.inr ⟨p, q, r, x, p1, q1, r1, T, fun h => c (h5.mpr h)⟩⟩)⟩

end

end Tuning
