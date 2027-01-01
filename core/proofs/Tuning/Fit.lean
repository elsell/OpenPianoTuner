import Tuning.Width

/-! # The best-fit curves
"Interval-weighted", "Pure twelfths", "Two intervals" and "Reblitz's octaves" each have a list of intervals they want beatless (or, for the
fifths and fourths of the first, as wide as equal temperament's), with weights, and the others also want neighbouring keys to change smoothly. A solver that is not proven
proposes a curve, and `best_fit` accepts it or not. What is proven is what an accepted curve is worth: no other curve does better on that
list by more than a hair, whatever the strings. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

@[step] private theorem cast_ii {s : IScalarTy} (t : IScalarTy) (x : IScalar s) (h : IScalar.min t ≤ x.val ∧ x.val ≤ IScalar.max t) :
    lift (IScalar.cast t x) ⦃ y => y.val = x.val ⦄ := IScalar.cast_inBounds_spec t x h

theorem WEIGHTED_val : fit.WEIGHTED.val = 0 := by simp [global_simps]
theorem TWELFTHS_val : fit.TWELFTHS.val = 1 := by simp [global_simps]
theorem TWO_val : fit.TWO.val = 2 := by simp [global_simps]
theorem BOOK_val : fit.BOOK.val = 3 := by simp [global_simps]
theorem FLAT_val : fit.FLAT.val = 2147483648 := by simp [global_simps]

/-! ## What each curve wants -/

/-- Interval r of the list of curve `kind`: its semitones (c = 0), the partial of the lower key (1) and of the upper (2). -/
def ivl (kind r c : ℕ) : ℕ :=
  if kind = 3 then (((book.BOOK_INTERVALS.val[r]!).val)[c]!).val else (((tables.INTERVALS.val[r]!).val)[c]!).val

private theorem ivl_others : ∀ r < 9, ∀ k ∈ [0, 1], ivl (3 * k) r 0 ≤ 24 ∧ (1 ≤ ivl (3 * k) r 1 ∧ ivl (3 * k) r 1 ≤ 64) ∧
    (1 ≤ ivl (3 * k) r 2 ∧ ivl (3 * k) r 2 ≤ 64) := by
  unfold ivl; simp only [global_simps]; decide

theorem ivl_table (kind r : ℕ) (hr : r < 9) : ivl kind r 0 ≤ 24 ∧ (1 ≤ ivl kind r 1 ∧ ivl kind r 1 ≤ 64) ∧
    (1 ≤ ivl kind r 2 ∧ ivl kind r 2 ≤ 64) := by
  by_cases h : kind = 3
  · rw [h]; exact ivl_others r hr 1 (by simp)
  · have e : ∀ c, ivl kind r c = ivl (3 * 0) r c := fun c => by unfold ivl; rw [ite_eq_right h, ite_eq_right (by norm_num)]
    rw [e, e, e]; exact ivl_others r hr 0 (by simp)

/-- The interval the code looks up. -/
@[step]
theorem interval_spec (kind r : Usize) (hr : r.val < 9) :
    fit.interval kind r ⦃ (v : Array U64 3#usize) => ∀ c, (v.val[c]!).val = ivl kind.val r.val c ⦄ := by
  unfold fit.interval
  have k3 := BOOK_val
  have l1 : tables.INTERVALS.val.length = 9 := by simp
  have l2 : book.BOOK_INTERVALS.val.length = 9 := by simp
  split
  · rename_i h
    have h' : kind.val = 3 := by rw [h, k3]
    step as ⟨v, hv⟩
    unfold ivl; rw [ite_eq_left h', hv, get_eq (by omega : r.val < book.BOOK_INTERVALS.val.length)]
  · rename_i h
    have h' : kind.val ≠ 3 := by intro e; exact h (by scalar_tac)
    step as ⟨v, hv⟩
    unfold ivl; rw [ite_eq_right h', hv, get_eq (by omega : r.val < tables.INTERVALS.val.length)]

@[step]
theorem tempered_spec (kind r : Usize) :
    fit.tempered kind r ⦃ (t : Bool) => t = true ↔ 7 ≤ r.val ∧ kind.val ≠ 3 ⦄ := by
  unfold fit.tempered
  have k3 := BOOK_val
  split
  · rename_i h; have h' : 7 ≤ r.val := by scalar_tac
    simp only [WP.spec_ok]
    have : kind = fit.BOOK ↔ kind.val = 3 := ⟨fun e => by rw [e, k3], fun e => by scalar_tac⟩
    simp [h', this]
  · rename_i h; have h' : ¬ 7 ≤ r.val := by scalar_tac
    simp [h']

/-- Table of the interval-weighted curve. -/
def widthsW (n r : ℕ) : ℤ := (((tables.WIDTHS.val[n]!).val)[r]!).val

theorem widthsW_table : ∀ n < 88, ∀ r < 9, 0 ≤ widthsW n r ∧ widthsW n r ≤ 3000000 := by
  unfold widthsW; simp only [global_simps]; decide +kernel

/-- The section of the keyboard that key n is in. -/
def sectionN (n : ℕ) : ℕ :=
  if n < 21 then 0 else if n < 27 then 1 else if n < 32 then 2 else if n < 37 then 3 else if n < 42 then 4 else if n < 44 then 5
  else if n < 49 then 6 else if n < 51 then 7 else if n < 56 then 8 else if n < 63 then 9 else if n < 76 then 10 else 11

theorem section_spec (n : Usize) : book.section n ⦃ (s : Usize) => s.val = sectionN n.val ∧ s.val < 12 ⦄ := by
  unfold book.section sectionN
  by_cases h0 : n.val < 21
  · rw [ite_eq_left h0, ite_eq_left (show n < 21#usize by scalar_tac)]; simp
  rw [ite_eq_right h0, ite_eq_right (show ¬ n < 21#usize by scalar_tac)]
  by_cases h1 : n.val < 27
  · rw [ite_eq_left h1, ite_eq_left (show n < 27#usize by scalar_tac)]; simp
  rw [ite_eq_right h1, ite_eq_right (show ¬ n < 27#usize by scalar_tac)]
  by_cases h2 : n.val < 32
  · rw [ite_eq_left h2, ite_eq_left (show n < 32#usize by scalar_tac)]; simp
  rw [ite_eq_right h2, ite_eq_right (show ¬ n < 32#usize by scalar_tac)]
  by_cases h3 : n.val < 37
  · rw [ite_eq_left h3, ite_eq_left (show n < 37#usize by scalar_tac)]; simp
  rw [ite_eq_right h3, ite_eq_right (show ¬ n < 37#usize by scalar_tac)]
  by_cases h4 : n.val < 42
  · rw [ite_eq_left h4, ite_eq_left (show n < 42#usize by scalar_tac)]; simp
  rw [ite_eq_right h4, ite_eq_right (show ¬ n < 42#usize by scalar_tac)]
  by_cases h5 : n.val < 44
  · rw [ite_eq_left h5, ite_eq_left (show n < 44#usize by scalar_tac)]; simp
  rw [ite_eq_right h5, ite_eq_right (show ¬ n < 44#usize by scalar_tac)]
  by_cases h6 : n.val < 49
  · rw [ite_eq_left h6, ite_eq_left (show n < 49#usize by scalar_tac)]; simp
  rw [ite_eq_right h6, ite_eq_right (show ¬ n < 49#usize by scalar_tac)]
  by_cases h7 : n.val < 51
  · rw [ite_eq_left h7, ite_eq_left (show n < 51#usize by scalar_tac)]; simp
  rw [ite_eq_right h7, ite_eq_right (show ¬ n < 51#usize by scalar_tac)]
  by_cases h8 : n.val < 56
  · rw [ite_eq_left h8, ite_eq_left (show n < 56#usize by scalar_tac)]; simp
  rw [ite_eq_right h8, ite_eq_right (show ¬ n < 56#usize by scalar_tac)]
  by_cases h9 : n.val < 63
  · rw [ite_eq_left h9, ite_eq_left (show n < 63#usize by scalar_tac)]; simp
  rw [ite_eq_right h9, ite_eq_right (show ¬ n < 63#usize by scalar_tac)]
  by_cases h10 : n.val < 76
  · rw [ite_eq_left h10, ite_eq_left (show n < 76#usize by scalar_tac)]; simp
  rw [ite_eq_right h10, ite_eq_right (show ¬ n < 76#usize by scalar_tac)]
  simp

/-- Table of "Reblitz's octaves". -/
def bookW (n r : ℕ) : ℤ := (((book.BOOK_WEIGHTS.val[sectionN n]!).val)[r]!).val

/-- What key n stands for where this interval is above it: nothing, or its section of the keyboard. -/
def within (n a b : ℕ) (w : ℤ) : ℤ := if a ≤ n ∧ n ≤ b then w else 0

/-- **The recipe of "Reblitz's octaves"**, in thousands of three-millionths, by the lower key of each interval (A0 is 0, so F3 is 32, A3 36,
A4 48, C6 63). In the order of the list: 2:1, 4:2 and 6:3 octaves; 3:1 and 6:2 twelfths; 4:1 and 8:2 double octaves; 3:2 fifths; 4:3 fourths. -/
def bookRecipe (n : ℕ) : List ℤ :=
  [within n 44 62 100 + within n 63 75 3000,
   within n 21 26 100 + within n 27 31 200 + within n 32 36 3000 + within n 37 43 200,
   within n 0 20 25,
   within n 37 55 200,
   within n 0 20 50,
   within n 32 50 100,
   within n 0 20 25,
   within n 21 26 200 + within n 27 31 400 + within n 32 41 200 + within n 42 48 400,
   within n 21 26 100 + within n 27 31 200 + within n 32 43 100 + within n 44 50 200]

/-- The table the code reads is that recipe. -/
theorem book_recipe : ∀ n < 88, ∀ r < 9, bookW n r = 1000 * (bookRecipe n)[r]! := by
  unfold bookW bookRecipe within sectionN; simp only [global_simps]; decide +kernel

theorem bookW_table : ∀ n < 88, ∀ r < 9, 0 ≤ bookW n r ∧ bookW n r ≤ 3000000 := by
  unfold bookW sectionN; simp only [global_simps]; decide +kernel

/-- x held between 0 and hi. -/
def holdZ (x hi : ℤ) : ℤ := if x < 0 then 0 else if x > hi then hi else x

/-- How much interval r above key n counts, in three-millionths, for curve `kind` (0 interval-weighted, 1 pure twelfths, 2 two
intervals, 3 Reblitz's octaves). -/
def fitW (kind n r : ℕ) : ℤ :=
  if 88 ≤ n + ivl kind r 0 then 0
  else if kind = 0 then widthsW n r
  else if kind = 3 then bookW n r
  else if kind = 1 then
    if r = 5 then 150000 + 190000 * holdZ ((n : ℤ) - 12) 15 else if r = 2 then 200000 * (15 - holdZ ((n : ℤ) - 12) 15) else 0
  else if r = 2 ∧ n < 24 then 187500 * holdZ (27 - (n : ℤ)) 16
  else if r = 6 ∧ 36 ≤ n then 187500 * holdZ ((n : ℤ) - 32) 16
  else 0

theorem holdZ_bounds {x hi : ℤ} (h : 0 ≤ hi) : 0 ≤ holdZ x hi ∧ holdZ x hi ≤ hi := by unfold holdZ; split <;> [skip; split] <;> omega

theorem fitW_bounds (kind : ℕ) {n r : ℕ} (hn : n < 88) (hr : r < 9) : 0 ≤ fitW kind n r ∧ fitW kind n r ≤ 3000000 := by
  unfold fitW
  have h1 := holdZ_bounds (x := (n : ℤ) - 12) (hi := 15) (by norm_num)
  have h2 := holdZ_bounds (x := 27 - (n : ℤ)) (hi := 16) (by norm_num)
  have h3 := holdZ_bounds (x := (n : ℤ) - 32) (hi := 16) (by norm_num)
  have h4 := widthsW_table n hn r hr
  have h5 := bookW_table n hn r hr
  split
  · omega
  split
  · exact h4
  split
  · exact h5
  split
  · split
    · omega
    · split <;> omega
  split
  · omega
  split <;> omega

theorem fitW_out {kind n r : ℕ} (h : 88 ≤ n + ivl kind r 0) : fitW kind n r = 0 := by unfold fitW; rw [ite_eq_left h]

/-- How much smoothness counts at keys i to i + 3. It is let go across the break, where the strings really do jump. -/
def smoothW (kind mb i : ℕ) : ℤ :=
  if kind = 0 ∨ 88 ≤ i + 3 then 0
  else if i + 1 ≤ mb ∧ mb ≤ i + 4 then (if kind = 1 ∨ kind = 3 then 300 else 30000)
  else if kind = 2 then 15000000
  else if i + 1 < mb then 300000
  else 1500000

theorem smoothW_bounds (kind mb i : ℕ) : 0 ≤ smoothW kind mb i ∧ smoothW kind mb i ≤ 15000000 := by
  unfold smoothW; repeat' split
  all_goals omega

/-- How far interval r above key n is from what the curve wants, in cents, on curve x: its width from beatless, or for the last two
(a fifth and a fourth) of every curve but "Reblitz's octaves" how much wider it is than in equal temperament, partial against partial. -/
def missR (kind : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) (n r : ℕ) : ℝ :=
  if r < 7 ∨ kind = 3 then widthR b x n (n + ivl kind r 0) (ivl kind r 1) (ivl kind r 2)
  else x (n + ivl kind r 0) - x n + pOff (bA b (n + ivl kind r 0)) ((ivl kind r 2 : ℝ) ^ 2) - pOff (bA b n) ((ivl kind r 1 : ℝ) ^ 2)

/-- The third difference of the first partials of keys i to i + 3: 0 when they lie on a smooth line (a parabola). -/
def bendR (b : Array U64 88#usize) (x : ℕ → ℝ) (i : ℕ) : ℝ :=
  (x (i + 3) + pOff (bA b (i + 3)) 1) - 3 * (x (i + 2) + pOff (bA b (i + 2)) 1) + 3 * (x (i + 1) + pOff (bA b (i + 1)) 1)
    - (x i + pOff (bA b i) 1)

/-- **How badly curve x misses the whole list**: the weighted squares of all the misses, in three-millionths of a square cent. The curve
this method asks for is the one with the lowest score. -/
def score (kind : ℕ) (b : Array U64 88#usize) (mb : ℕ) (x : ℕ → ℝ) : ℝ :=
  ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, (fitW kind n r : ℝ) * missR kind b x n r ^ 2 +
    ∑ i ∈ Finset.range 85, (smoothW kind mb i : ℝ) * bendR b x i ^ 2

/-- How different two curves are where it counts: the same sum over the changes in width and in smoothness between them. -/
def apart (kind mb : ℕ) (x y : ℕ → ℝ) : ℝ :=
  ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, (fitW kind n r : ℝ) * ((y (n + ivl kind r 0) - y n) - (x (n + ivl kind r 0) - x n)) ^ 2 +
    ∑ i ∈ Finset.range 85, (smoothW kind mb i : ℝ) *
      ((y (i + 3) - 3 * y (i + 2) + 3 * y (i + 1) - y i) - (x (i + 3) - 3 * x (i + 2) + 3 * x (i + 1) - x i)) ^ 2

/-! ## The code computes the slope of the score -/

@[step]
theorem hold_spec (x hi : I64) : fit.hold x hi ⦃ (r : I64) => r.val = holdZ x.val hi.val ⦄ := by
  unfold fit.hold holdZ
  split
  · rename_i h; have : x.val < 0 := by scalar_tac
    simp [this]
  · rename_i h; have h' : ¬ x.val < 0 := by scalar_tac
    split
    · rename_i g; have : x.val > hi.val := by scalar_tac
      simp only [WP.spec_ok, ite_eq_left this]
    · rename_i g; have : ¬ x.val > hi.val := by scalar_tac
      simp only [WP.spec_ok, ite_eq_right this]

@[step]
theorem weight_spec (kind n r : Usize) (hn : n.val < 88) (hr : r.val < 9) :
    fit.weight kind n r ⦃ (w : I64) => w.val = fitW kind.val n.val r.val ⦄ := by
  unfold fit.weight
  have hK := KEYS_val
  have k0 := WEIGHTED_val
  have k1 := TWELFTHS_val
  have k3 := BOOK_val
  have l2 : tables.WIDTHS.val.length = 88 := by simp
  have l2' : book.BOOK_WEIGHTS.val.length = 12 := by simp
  step as ⟨a, ha⟩
  have l3 : a.val.length = 3 := by simp
  step as ⟨i, hi⟩
  have hi' : i.val = ivl kind.val r.val 0 := by rw [← ha, hi, get_eq (by omega)]
  have hb := (ivl_table kind.val r.val hr).1
  step as ⟨i1, h1⟩
  step as ⟨i2, h2⟩
  have h2' : i2.val = n.val + ivl kind.val r.val 0 := by rw [h2, h1, hi']
  have o1 := holdZ_bounds (x := (n.val : ℤ) - 12) (hi := 15) (by norm_num)
  have o2 := holdZ_bounds (x := 27 - (n.val : ℤ)) (hi := 16) (by norm_num)
  have o3 := holdZ_bounds (x := (n.val : ℤ) - 32) (hi := 16) (by norm_num)
  unfold fitW
  split
  · rename_i g; have : 88 ≤ n.val + ivl kind.val r.val 0 := by scalar_tac
    simp [this]
  rename_i g
  have g' : ¬ 88 ≤ n.val + ivl kind.val r.val 0 := by scalar_tac
  rw [ite_eq_right g']
  split
  · rename_i q
    have q' : kind.val = 0 := by rw [q, k0]
    rw [ite_eq_left q']
    step as ⟨a1, ha1⟩
    have l4 : a1.val.length = 9 := by simp
    step as ⟨w, hw⟩
    unfold widthsW
    rw [get_eq (by omega : n.val < tables.WIDTHS.val.length), ← ha1, get_eq (by omega), hw]
  rename_i q
  have q' : kind.val ≠ 0 := by intro h; exact q (by scalar_tac)
  rw [ite_eq_right q']
  split
  · rename_i p
    have p' : kind.val = 3 := by rw [p, k3]
    rw [ite_eq_left p']
    apply WP.spec_bind (section_spec n)
    intro s ⟨hs, hs'⟩
    step as ⟨a1, ha1⟩
    have l4 : a1.val.length = 9 := by simp
    step as ⟨w, hw⟩
    unfold bookW
    rw [← hs, get_eq (by omega : s.val < book.BOOK_WEIGHTS.val.length), ← ha1, get_eq (by omega), hw]
  rename_i p0
  have p0' : kind.val ≠ 3 := by intro h; exact p0 (by scalar_tac)
  rw [ite_eq_right p0']
  split
  · rename_i p
    have p' : kind.val = 1 := by rw [p, k1]
    rw [ite_eq_left p']
    step as ⟨i3, h3⟩
    step as ⟨i4, h4⟩
    step as ⟨u, hu⟩
    have hu' : u.val = holdZ ((n.val : ℤ) - 12) 15 := by rw [hu, h4, h3]
    rw [← hu'] at o1 ⊢
    split
    · rename_i e; have e' : r.val = 5 := by rw [e]; simp
      rw [ite_eq_left e']
      step as ⟨i5, h5⟩
      step as ⟨w, hw⟩
      rw [hw, h5]
    · rename_i e; have e' : r.val ≠ 5 := by intro h; exact e (by scalar_tac)
      rw [ite_eq_right e']
      split
      · rename_i f; have f' : r.val = 2 := by rw [f]; simp
        rw [ite_eq_left f']
        step as ⟨i5, h5⟩
        step as ⟨w, hw⟩
        rw [hw, h5]
      · rename_i f; have f' : r.val ≠ 2 := by intro h; exact f (by scalar_tac)
        rw [ite_eq_right f']; simp
  rename_i p
  have p' : kind.val ≠ 1 := by intro h; exact p (by scalar_tac)
  rw [ite_eq_right p']
  split
  · rename_i f; have f' : r.val = 2 := by rw [f]; simp
    split
    · rename_i s; have s' : n.val < 24 := by scalar_tac
      rw [ite_eq_left ⟨f', s'⟩]
      step as ⟨i3, h3⟩
      step as ⟨i4, h4⟩
      step as ⟨u, hu⟩
      have hu' : u.val = holdZ (27 - (n.val : ℤ)) 16 := by rw [hu, h4, h3]
      rw [← hu'] at o2 ⊢
      step as ⟨w, hw⟩
      rw [hw]
    · rename_i s; have s' : ¬ n.val < 24 := by scalar_tac
      rw [ite_eq_right (show ¬ (r.val = 2 ∧ n.val < 24) by tauto), ite_eq_right (show ¬ (r.val = 6 ∧ 36 ≤ n.val) by omega),
        ite_eq_right (show ¬ r = 6#usize by scalar_tac)]
      simp
  · rename_i f; have f' : r.val ≠ 2 := by intro h; exact f (by scalar_tac)
    rw [ite_eq_right (show ¬ (r.val = 2 ∧ n.val < 24) by tauto)]
    split
    · rename_i e; have e' : r.val = 6 := by rw [e]; simp
      split
      · rename_i s; have s' : 36 ≤ n.val := by scalar_tac
        rw [ite_eq_left ⟨e', s'⟩]
        step as ⟨i3, h3⟩
        step as ⟨i4, h4⟩
        step as ⟨u, hu⟩
        have hu' : u.val = holdZ ((n.val : ℤ) - 32) 16 := by rw [hu, h4, h3]
        rw [← hu'] at o3 ⊢
        step as ⟨w, hw⟩
        rw [hw]
      · rename_i s; have s' : ¬ 36 ≤ n.val := by scalar_tac
        rw [ite_eq_right (show ¬ (r.val = 6 ∧ 36 ≤ n.val) by tauto)]; simp
    · rename_i e; have e' : r.val ≠ 6 := by intro h; exact e (by scalar_tac)
      rw [ite_eq_right (show ¬ (r.val = 6 ∧ 36 ≤ n.val) by tauto)]; simp

@[step]
theorem miss_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (n r : Usize) (hb : Fine b) (hx : InRange x)
    (hr : r.val < 9) (hn : n.val + ivl kind.val r.val 0 < 88) :
    fit.miss kind b x n r ⦃ (m : I64) => |m.val| < 2 ^ 47 ∧ |(m.val : ℝ) - missR kind.val b (cen x) n.val r.val * 2 ^ 32| < 3.7 ⦄ := by
  unfold fit.miss
  have lx : x.val.length = 88 := by simp
  have lb : b.val.length = 88 := by simp
  step as ⟨v, hv⟩
  have l3 : v.val.length = 3 := by simp
  obtain ⟨t0, t1, t2⟩ := ivl_table kind.val r.val hr
  step as ⟨i, hi⟩
  have hi' : i.val = ivl kind.val r.val 0 := by rw [← hv, hi, get_eq (by omega)]
  step as ⟨i1, h1⟩
  step as ⟨m, hm⟩
  have hm' : m.val = n.val + ivl kind.val r.val 0 := by rw [hm, h1, hi']
  unfold missR
  step as ⟨t, ht⟩
  split
  · rename_i g
    have g' : ¬ (r.val < 7 ∨ kind.val = 3) := by have := ht.mp g; omega
    rw [ite_eq_right g']
    step as ⟨i2, h2⟩
    have h2' : i2.val = ent x m.val := by rw [h2, ent_get]
    step as ⟨i3, h3⟩
    have h3' : i3 = b.val[m.val]! := by rw [h3, get_eq (by omega)]
    have b3 : i3.val ≤ 2 ^ 48 := by rw [h3']; exact hb _ (by omega)
    step as ⟨i4, h4⟩
    have h4' : i4.val = ivl kind.val r.val 2 := by rw [← hv, h4, get_eq (by omega)]
    step as ⟨i5, a1, a2⟩
    have x1 := hx m.val (by omega)
    have x2 := hx n.val (by omega)
    rw [abs_le] at x1 x2
    rw [abs_lt] at a1
    step as ⟨i6, h6⟩
    step as ⟨i7, h7⟩
    have h7' : i7.val = ent x n.val := by rw [h7, ent_get]
    step as ⟨i8, h8⟩
    step as ⟨i9, h9⟩
    have h9' : i9 = b.val[n.val]! := by rw [h9, get_eq (by omega)]
    have b9 : i9.val ≤ 2 ^ 48 := by rw [h9']; exact hb _ (by omega)
    step as ⟨i10, h10⟩
    have h10' : i10.val = ivl kind.val r.val 1 := by rw [← hv, h10, get_eq (by omega)]
    step as ⟨i11, c1, c2⟩
    rw [abs_lt] at c1
    step as ⟨z, hz⟩
    have hz' : z.val = ent x m.val + i5.val - ent x n.val - i11.val := by rw [hz, h8, h6, h2', h7']
    constructor
    · rw [abs_lt]; norm_num at *; omega
    · rw [hz', ← hm']; push_cast
      rw [h4', h3'] at a2; rw [h10', h9'] at c2
      unfold cen bA
      rw [abs_lt] at a2 c2 ⊢
      have e : ((ent x m.val : ℝ) / 2 ^ 32 - (ent x n.val : ℝ) / 2 ^ 32 + pOff (bR (b.val[m.val]!)) ((ivl kind.val r.val 2 : ℝ) ^ 2)
          - pOff (bR (b.val[n.val]!)) ((ivl kind.val r.val 1 : ℝ) ^ 2)) * 2 ^ 32 = ent x m.val - ent x n.val
          + pOff (bR (b.val[m.val]!)) ((ivl kind.val r.val 2 : ℝ) ^ 2) * 2 ^ 32 - pOff (bR (b.val[n.val]!)) ((ivl kind.val r.val 1 : ℝ) ^ 2) * 2 ^ 32 := by
        field_simp
      rw [e]
      constructor <;> linarith [a2.1, a2.2, c2.1, c2.2]
  · rename_i g
    have g' : r.val < 7 ∨ kind.val = 3 := by by_contra h; exact g (ht.mpr (by omega))
    rw [ite_eq_left g']
    step as ⟨i2, h2⟩
    have h2' : i2.val = ivl kind.val r.val 1 := by rw [← hv, h2, get_eq (by omega)]
    step as ⟨i3, h3⟩
    have h3' : i3.val = ivl kind.val r.val 2 := by rw [← hv, h3, get_eq (by omega)]
    apply WP.spec_mono (interval_width_range x b n m i2 i3 hb hx (by omega) (by omega) (by omega) (by omega))
    intro z hz
    rw [h2', h3', hm'] at hz; exact hz

/-- One interval's weighted miss. -/
def pullR (kind : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) (n r : ℕ) : ℝ := (fitW kind n r : ℝ) * missR kind b x n r

@[step]
theorem pull_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (n r : Usize) (hb : Fine b) (hx : InRange x)
    (hr : r.val < 9) (hn : n.val < 88) :
    fit.pull kind b x n r ⦃ (p : I128) => |p.val| ≤ 2 ^ 69 ∧ |(p.val : ℝ) - pullR kind.val b (cen x) n.val r.val * 2 ^ 32| ≤ 11100000 ⦄ := by
  unfold fit.pull
  step as ⟨w, hw⟩
  have hwb := fitW_bounds kind.val hn hr
  rw [← hw] at hwb
  unfold pullR
  split
  · rename_i g
    have g' : w.val = 0 := by rw [g]; simp
    simp only [WP.spec_ok]
    rw [← hw, g']; norm_num
  · rename_i g
    have g' : w.val ≠ 0 := by intro h; exact g (by scalar_tac)
    have hin : n.val + ivl kind.val r.val 0 < 88 := by
      by_contra h; exact g' (by rw [hw]; exact fitW_out (by omega))
    step as ⟨i, hi⟩
    step as ⟨i1, m1, m2⟩
    have m1' := abs_lt.mp m1
    step as ⟨i2, h2⟩
    have hp : |w.val * i1.val| ≤ 3000000 * 2 ^ 47 := by
      rw [abs_mul, abs_of_nonneg hwb.1]
      exact mul_le_mul hwb.2 m1.le (abs_nonneg _) (by norm_num)
    have hp' := abs_le.mp hp
    have e1 : i.val * i2.val = w.val * i1.val := by rw [hi, h2]
    step as ⟨p, h3⟩
    rw [h3, e1]
    refine ⟨hp.trans (by norm_num), ?_⟩
    rw [← hw]
    push_cast
    have : (w.val : ℝ) * i1.val - w.val * missR kind.val b (cen x) n.val r.val * 2 ^ 32
        = w.val * (i1.val - missR kind.val b (cen x) n.val r.val * 2 ^ 32) := by ring
    rw [this, abs_mul]
    have w1 : |(w.val : ℝ)| ≤ 3000000 := by
      rw [abs_of_nonneg (by exact_mod_cast hwb.1)]; exact_mod_cast hwb.2
    calc _ ≤ 3000000 * 3.7 := mul_le_mul w1 m2.le (abs_nonneg _) (by norm_num)
      _ = _ := by norm_num

/-- What interval r does to key n. -/
def bothR (kind : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) (n r : ℕ) : ℝ :=
  (if ivl kind r 0 ≤ n then pullR kind b x (n - ivl kind r 0) r else 0) - pullR kind b x n r

@[step]
theorem both_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (n r : Usize) (hb : Fine b) (hx : InRange x)
    (hr : r.val < 9) (hn : n.val < 88) :
    fit.both kind b x n r ⦃ (p : I128) => |p.val| ≤ 2 ^ 70 ∧ |(p.val : ℝ) - bothR kind.val b (cen x) n.val r.val * 2 ^ 32| ≤ 22200000 ⦄ := by
  unfold fit.both
  step as ⟨v, hv⟩
  have l3 : v.val.length = 3 := by simp
  obtain ⟨t0, _, _⟩ := ivl_table kind.val r.val hr
  step as ⟨i, hi⟩
  have hi' : i.val = ivl kind.val r.val 0 := by rw [← hv, hi, get_eq (by omega)]
  step as ⟨j, hj⟩
  have hj' : j.val = ivl kind.val r.val 0 := by rw [hj, hi']
  unfold bothR
  apply WP.spec_bind (Pₘ := fun (p : I128) => |p.val| ≤ 2 ^ 69 ∧
    |(p.val : ℝ) - (if ivl kind.val r.val 0 ≤ n.val then pullR kind.val b (cen x) (n.val - ivl kind.val r.val 0) r.val else 0) * 2 ^ 32| ≤ 11100000)
  · split
    · rename_i g; have g' : ivl kind.val r.val 0 ≤ n.val := by scalar_tac
      step as ⟨i1, h1, h1'⟩
      have e : i1.val = n.val - ivl kind.val r.val 0 := by omega
      apply WP.spec_mono (pull_spec kind b x i1 r hb hx hr (by omega))
      intro p hp
      rw [ite_eq_left g', ← e]; exact hp
    · rename_i g; have g' : ¬ ivl kind.val r.val 0 ≤ n.val := by scalar_tac
      simp only [WP.spec_ok]
      rw [ite_eq_right g']; norm_num
  · intro p ⟨p1, p2⟩
    step as ⟨q, q1, q2⟩
    rw [abs_le] at p1 q1
    step as ⟨z, hz⟩
    rw [hz]
    refine ⟨by rw [abs_le]; norm_num at *; omega, ?_⟩
    push_cast
    rw [abs_le] at p2 q2 ⊢
    constructor <;> linarith [p2.1, p2.2, q2.1, q2.2]

theorem pulls_loop_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (s : I128) (r : Usize)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) (hr : r.val ≤ 9) (hs : |s.val| ≤ (r.val : ℤ) * 2 ^ 70)
    (hs2 : |(s.val : ℝ) - (∑ q ∈ Finset.range r.val, bothR kind.val b (cen x) n.val q) * 2 ^ 32| ≤ (r.val : ℝ) * 22200000) :
    fit.pulls_loop kind b x n s r ⦃ (p : I128) => |p.val| ≤ 9 * 2 ^ 70 ∧
      |(p.val : ℝ) - (∑ q ∈ Finset.range 9, bothR kind.val b (cen x) n.val q) * 2 ^ 32| ≤ 9 * 22200000 ⦄ := by
  unfold fit.pulls_loop
  split
  · rename_i g
    have g' : r.val < 9 := by scalar_tac
    step as ⟨i, i1, i2⟩
    have hsb : |s.val| ≤ 9 * 2 ^ 70 := hs.trans (by have : (r.val : ℤ) ≤ 9 := by omega
                                                    nlinarith)
    have hs' := abs_le.mp hsb
    have i1' := abs_le.mp i1
    step as ⟨s1, h1⟩
    step as ⟨r1, h2⟩
    have h2' : r1.val = r.val + 1 := h2
    apply pulls_loop_spec kind b x n s1 r1 hb hx hn (by omega)
    · rw [h1, h2']; push_cast; rw [add_mul, one_mul]
      exact (abs_add_le _ _).trans (add_le_add hs i1)
    · rw [h1, h2', Finset.sum_range_succ]; push_cast
      have e : (s.val : ℝ) + i.val - (∑ q ∈ Finset.range r.val, bothR kind.val b (cen x) n.val q + bothR kind.val b (cen x) n.val r.val) * 2 ^ 32
        = (s.val - (∑ q ∈ Finset.range r.val, bothR kind.val b (cen x) n.val q) * 2 ^ 32) + (i.val - bothR kind.val b (cen x) n.val r.val * 2 ^ 32) := by ring
      rw [e, add_mul, one_mul]
      exact (abs_add_le _ _).trans (add_le_add hs2 i2)
  · rename_i g
    have g' : r.val = 9 := by scalar_tac
    rw [g'] at hs hs2
    simp only [WP.spec_ok]
    exact ⟨by exact_mod_cast hs, by exact_mod_cast hs2⟩
termination_by 9 - r.val
decreasing_by omega

@[step]
theorem pulls_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize)
    (hb : Fine b) (hx : InRange x) (hn : n.val < 88) :
    fit.pulls kind b x n ⦃ (p : I128) => |p.val| ≤ 9 * 2 ^ 70 ∧
      |(p.val : ℝ) - (∑ q ∈ Finset.range 9, bothR kind.val b (cen x) n.val q) * 2 ^ 32| ≤ 9 * 22200000 ⦄ := by
  unfold fit.pulls
  exact pulls_loop_spec kind b x n 0#i128 0#usize hb hx hn (by simp) (by simp) (by simp)

@[step]
theorem smoothness_spec (kind i mb : Usize) (hi : i.val + 3 < 88) (hk : kind.val ≤ 3) :
    fit.smoothness kind i mb ⦃ (w : I64) => w.val = smoothW kind.val mb.val i.val ⦄ := by
  unfold fit.smoothness smoothW
  have k0 := WEIGHTED_val
  have k1 := TWELFTHS_val
  have k2 := TWO_val
  have k3 := BOOK_val
  by_cases c0 : kind = fit.WEIGHTED
  · have : kind.val = 0 := by rw [c0, k0]
    simp [c0, k0]
  have c0' : kind.val ≠ 0 := by intro h; exact c0 (by scalar_tac)
  rw [ite_eq_right c0, ite_eq_right (by omega : ¬ (kind.val = 0 ∨ 88 ≤ i.val + 3))]
  have e1 : (kind = fit.TWELFTHS) ↔ kind.val = 1 := ⟨fun h => by rw [h, k1], fun h => by scalar_tac⟩
  have e2 : (kind = fit.TWO) ↔ kind.val = 2 := ⟨fun h => by rw [h, k2], fun h => by scalar_tac⟩
  step as ⟨i1, h1⟩
  have h1' : i1.val = i.val + 1 := h1
  have e3 : (i1 ≤ mb) ↔ i.val + 1 ≤ mb.val := by rw [← h1']; scalar_tac
  have e4 : (i1 < mb) ↔ i.val + 1 < mb.val := by rw [← h1']; scalar_tac
  by_cases g1 : i.val + 1 ≤ mb.val
  · rw [ite_eq_left (e3.mpr g1)]
    step as ⟨i2, h2⟩
    have h2' : i2.val = i.val + 4 := h2
    have e5 : (i2 ≥ mb) ↔ mb.val ≤ i.val + 4 := by rw [← h2']; scalar_tac
    by_cases g2 : mb.val ≤ i.val + 4
    · rw [ite_eq_left (e5.mpr g2), ite_eq_left (show i.val + 1 ≤ mb.val ∧ mb.val ≤ i.val + 4 from ⟨g1, g2⟩)]
      have e6 : (kind = fit.BOOK) ↔ kind.val = 3 := ⟨fun h => by rw [h, k3], fun h => by scalar_tac⟩
      by_cases c1 : kind.val = 1
      · rw [ite_eq_left (e1.mpr c1), ite_eq_left (Or.inl c1)]; simp
      · rw [ite_eq_right (mt e1.mp c1)]
        by_cases c3 : kind.val = 3
        · rw [ite_eq_left (e6.mpr c3), ite_eq_left (Or.inr c3)]; simp
        · rw [ite_eq_right (mt e6.mp c3), ite_eq_right (show ¬ (kind.val = 1 ∨ kind.val = 3) by tauto)]; simp
    · rw [ite_eq_right (mt e5.mp g2), ite_eq_right (show ¬ (i.val + 1 ≤ mb.val ∧ mb.val ≤ i.val + 4) by tauto)]
      by_cases c2 : kind.val = 2
      · rw [ite_eq_left (e2.mpr c2), ite_eq_left c2]; simp
      · rw [ite_eq_right (mt e2.mp c2), ite_eq_right c2]
        by_cases g3 : i.val + 1 < mb.val
        · rw [ite_eq_left (e4.mpr g3), ite_eq_left g3]; simp
        · rw [ite_eq_right (mt e4.mp g3), ite_eq_right g3]; simp
  · rw [ite_eq_right (mt e3.mp g1), ite_eq_right (show ¬ (i.val + 1 ≤ mb.val ∧ mb.val ≤ i.val + 4) by tauto)]
    by_cases c2 : kind.val = 2
    · rw [ite_eq_left (e2.mpr c2), ite_eq_left c2]; simp
    · rw [ite_eq_right (mt e2.mp c2), ite_eq_right c2]
      by_cases g3 : i.val + 1 < mb.val
      · rw [ite_eq_left (e4.mpr g3), ite_eq_left g3]; simp
      · rw [ite_eq_right (mt e4.mp g3), ite_eq_right g3]; simp

@[step]
theorem first_spec (b : Array U64 88#usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b) (hx : InRange x) (hn : n.val < 88) :
    fit.first b x n ⦃ (r : I64) => |r.val| < 2 ^ 46 ∧ |(r.val : ℝ) - (cen x n.val + pOff (bA b n.val) 1) * 2 ^ 32| < 1.2 ⦄ := by
  unfold fit.first
  have lx : x.val.length = 88 := by simp
  have lb : b.val.length = 88 := by simp
  step as ⟨i, hi⟩
  have hi' : i.val = ent x n.val := by rw [hi, ent_get]
  step as ⟨i1, h1⟩
  have h1' : i1 = b.val[n.val]! := by rw [h1, get_eq (by omega)]
  have b1 : i1.val ≤ 2 ^ 48 := by rw [h1']; exact hb _ hn
  step as ⟨i2, a1, a2⟩
  have x1 := hx n.val hn
  rw [abs_le] at x1
  rw [abs_lt] at a1
  step as ⟨r, hr⟩
  have hr' : r.val = ent x n.val + i2.val := by rw [hr, hi']
  constructor
  · rw [abs_lt]; norm_num at *; omega
  · rw [hr']; push_cast
    rw [h1'] at a2
    norm_num only [Nat.cast_one, one_pow] at a2
    have e : (cen x n.val + pOff (bA b n.val) 1) * 2 ^ 32 = ent x n.val + pOff (bR (b.val[n.val]!)) 1 * 2 ^ 32 := by
      unfold cen bA; field_simp
    rw [e]
    rw [abs_lt] at a2 ⊢
    constructor <;> linarith [a2.1, a2.2]

/-- The weighted third difference. -/
def bendW (kind mb : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) (i : ℕ) : ℝ := (smoothW kind mb i : ℝ) * bendR b x i

@[step]
theorem bend_spec (kind : Usize) (b : Array U64 88#usize) (x : Array I64 88#usize) (mb i : Usize) (hb : Fine b) (hx : InRange x)
    (hk : kind.val ≤ 3) (hi : i.val < 88) :
    fit.bend kind b x mb i ⦃ (r : I128) => |r.val| ≤ 2 ^ 74 ∧ |(r.val : ℝ) - bendW kind.val mb.val b (cen x) i.val * 2 ^ 32| ≤ 144000000 ⦄ := by
  unfold fit.bend bendW
  have hK := KEYS_val
  have k0 := WEIGHTED_val
  split
  · rename_i g
    have : kind.val = 0 := by rw [g, k0]
    have e : smoothW kind.val mb.val i.val = 0 := by unfold smoothW; rw [ite_eq_left (Or.inl this)]
    simp only [WP.spec_ok]; rw [e]; norm_num
  step as ⟨i1, h1⟩
  have h1' : i1.val = i.val + 3 := h1
  split
  · rename_i g
    have : 88 ≤ i.val + 3 := by scalar_tac
    have e : smoothW kind.val mb.val i.val = 0 := by unfold smoothW; rw [ite_eq_left (Or.inr this)]
    simp only [WP.spec_ok]; rw [e]; norm_num
  rename_i g
  have g' : i.val + 3 < 88 := by scalar_tac
  step as ⟨f3, a1, a2⟩
  step as ⟨i3, h3⟩
  have h3' : i3.val = i.val + 2 := h3
  step as ⟨f2, b1, b2⟩
  rw [abs_lt] at a1 b1
  step as ⟨i5, h5⟩
  step as ⟨i6, h6⟩
  step as ⟨i7, h7⟩
  have h7' : i7.val = i.val + 1 := h7
  step as ⟨f1, c1, c2⟩
  rw [abs_lt] at c1
  step as ⟨i9, h9⟩
  step as ⟨i10, h10⟩
  step as ⟨f0, d1, d2⟩
  rw [abs_lt] at d1
  step as ⟨d, hd⟩
  have hd' : d.val = f3.val - 3 * f2.val + 3 * f1.val - f0.val := by rw [hd, h10, h9, h6, h5]
  have hdb : |d.val| ≤ 2 ^ 49 := by rw [abs_le, hd']; norm_num at *; omega
  step as ⟨w, hw⟩
  have hwb := smoothW_bounds kind.val mb.val i.val
  rw [← hw] at hwb
  step as ⟨w', hw'⟩
  step as ⟨d', hd2⟩
  have e1 : w'.val * d'.val = w.val * d.val := by rw [hw', hd2]
  have hp : |w.val * d.val| ≤ 15000000 * 2 ^ 49 := by
    rw [abs_mul, abs_of_nonneg hwb.1]
    exact mul_le_mul hwb.2 hdb (abs_nonneg _) (by norm_num)
  have hp' := abs_le.mp hp
  step as ⟨r, hr⟩
  rw [hr, e1]
  refine ⟨hp.trans (by norm_num), ?_⟩
  rw [← hw]
  push_cast
  have e2 : (w.val : ℝ) * d.val - w.val * bendR b (cen x) i.val * 2 ^ 32 = w.val * (d.val - bendR b (cen x) i.val * 2 ^ 32) := by ring
  rw [e2, abs_mul]
  have w1 : |(w.val : ℝ)| ≤ 15000000 := by rw [abs_of_nonneg (by exact_mod_cast hwb.1)]; exact_mod_cast hwb.2
  have hm : |(d.val : ℝ) - bendR b (cen x) i.val * 2 ^ 32| ≤ 9.6 := by
    rw [hd']; unfold bendR; push_cast
    rw [h1'] at a2; rw [h3'] at b2; rw [h7'] at c2
    rw [abs_lt] at a2 b2 c2 d2
    rw [abs_le]
    constructor <;> linarith [a2.1, a2.2, b2.1, b2.2, c2.1, c2.2, d2.1, d2.2]
  calc _ ≤ 15000000 * 9.6 := mul_le_mul w1 hm (abs_nonneg _) (by norm_num)
    _ = _ := by norm_num

/-- Value k keys below n, or 0 off the end of the keyboard. -/
def back (f : ℕ → ℝ) (k n : ℕ) : ℝ := if k ≤ n then f (n - k) else 0

/-- Which way, and how strongly, the whole list pulls key n of curve x: half the slope of `score`. -/
def slopeR (kind mb : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) (n : ℕ) : ℝ :=
  ∑ r ∈ Finset.range 9, bothR kind b x n r - bendW kind mb b x n + 3 * back (bendW kind mb b x) 1 n
    - 3 * back (bendW kind mb b x) 2 n + back (bendW kind mb b x) 3 n

theorem slope_spec (kind : Usize) (b : Array U64 88#usize) (mb : Usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hx : InRange x) (hk : kind.val ≤ 3) (hn : n.val < 88) :
    fit.slope kind b mb x n ⦃ (s : I128) => |(s.val : ℝ) - slopeR kind.val mb.val b (cen x) n.val * 2 ^ 32| ≤ 1351800000 ⦄ := by
  unfold fit.slope
  set B := bendW kind.val mb.val b (cen x) with hB
  step as ⟨i, i1, i2⟩
  step as ⟨j, j1, j2⟩
  rw [← hB] at j2
  rw [abs_le] at i1 j1
  step as ⟨s, hs⟩
  have part : ∀ (k : Usize), k.val ≤ 3 → k.val ≤ n.val → ∀ m : Usize, m.val = n.val - k.val →
      fit.bend kind b x mb m ⦃ (r : I128) => |r.val| ≤ 2 ^ 74 ∧ |(r.val : ℝ) - back B k.val n.val * 2 ^ 32| ≤ 144000000 ⦄ := by
    intro k h1 h2 m hm
    apply WP.spec_mono (bend_spec kind b x mb m hb hx hk (by omega))
    intro r hr
    unfold back; rw [ite_eq_left h2, ← hm]; exact hr
  have none' : ∀ k : ℕ, ¬ k ≤ n.val → back B k n.val = 0 := fun k h => by unfold back; rw [ite_eq_right h]
  apply WP.spec_bind (Pₘ := fun (s1 : I128) => |s1.val| ≤ 2 ^ 78 ∧
    |(s1.val : ℝ) - (s.val + 3 * back B 1 n.val * 2 ^ 32)| ≤ 432000000)
  · split
    · rename_i g; have g' : 1 ≤ n.val := by scalar_tac
      step as ⟨m, hm, hm'⟩
      apply WP.spec_bind (part 1#usize (by simp) (by simpa using g') m (by simp; omega))
      intro r ⟨r1, r2⟩
      rw [abs_le] at r1
      step as ⟨t, ht⟩
      step as ⟨z, hz⟩
      refine ⟨by rw [abs_le]; norm_num at *; omega, ?_⟩
      rw [hz, ht]; push_cast
      have r2' : |(r.val : ℝ) - back B 1 n.val * 2 ^ 32| ≤ 144000000 := by simpa using r2
      rw [abs_le] at r2' ⊢
      constructor <;> linarith [r2'.1, r2'.2]
    · rename_i g; have g' : ¬ 1 ≤ n.val := by scalar_tac
      simp only [WP.spec_ok]
      rw [none' 1 g']
      refine ⟨by rw [abs_le]; norm_num at *; omega, by norm_num⟩
  intro s1 ⟨u1, u2⟩
  rw [abs_le] at u1
  apply WP.spec_bind (Pₘ := fun (s2 : I128) => |s2.val| ≤ 2 ^ 79 ∧
    |(s2.val : ℝ) - (s1.val - 3 * back B 2 n.val * 2 ^ 32)| ≤ 432000000)
  · split
    · rename_i g; have g' : 2 ≤ n.val := by scalar_tac
      step as ⟨m, hm, hm'⟩
      apply WP.spec_bind (part 2#usize (by simp) (by simpa using g') m (by simp; omega))
      intro r ⟨r1, r2⟩
      rw [abs_le] at r1
      step as ⟨t, ht⟩
      step as ⟨z, hz⟩
      refine ⟨by rw [abs_le]; norm_num at *; omega, ?_⟩
      rw [hz, ht]; push_cast
      have r2' : |(r.val : ℝ) - back B 2 n.val * 2 ^ 32| ≤ 144000000 := by simpa using r2
      rw [abs_le] at r2' ⊢
      constructor <;> linarith [r2'.1, r2'.2]
    · rename_i g; have g' : ¬ 2 ≤ n.val := by scalar_tac
      simp only [WP.spec_ok]
      rw [none' 2 g']
      refine ⟨by rw [abs_le]; norm_num at *; omega, by norm_num⟩
  intro s2 ⟨v1, v2⟩
  rw [abs_le] at v1
  have hsR : (s.val : ℝ) = i.val - j.val := by rw [hs]; push_cast; ring
  unfold slopeR
  rw [← hB]
  rw [abs_le] at i2 j2 u2 v2
  split
  · rename_i g; have g' : 3 ≤ n.val := by scalar_tac
    step as ⟨m, hm, hm'⟩
    apply WP.spec_bind (part 3#usize (by simp) (by simpa using g') m (by simp; omega))
    intro r ⟨r1, r2⟩
    rw [abs_le] at r1
    step as ⟨z, hz⟩
    rw [hz]; push_cast
    have r2' : |(r.val : ℝ) - back B 3 n.val * 2 ^ 32| ≤ 144000000 := by simpa using r2
    rw [abs_le] at r2' ⊢
    constructor <;> linarith [r2'.1, r2'.2, i2.1, i2.2, j2.1, j2.2, u2.1, u2.2, v2.1, v2.2]
  · rename_i g; have g' : ¬ 3 ≤ n.val := by scalar_tac
    simp only [WP.spec_ok]
    rw [none' 3 g', abs_le]
    constructor <;> linarith [i2.1, i2.2, j2.1, j2.2, u2.1, u2.2, v2.1, v2.2]

/-- Nothing pulls on any key but A4 (by more than 0.815 three-millionths of a cent). -/
def Still (kind mb : ℕ) (b : Array U64 88#usize) (x : ℕ → ℝ) : Prop := ∀ n < 88, n ≠ 48 → |slopeR kind mb b x n| ≤ 0.815

theorem best_fit_loop_spec (kind : Usize) (b : Array U64 88#usize) (mb : Usize) (x : Array I64 88#usize) (n : Usize) (hb : Fine b)
    (hx : InRange x) (hk : kind.val ≤ 3) (hn : n.val ≤ 88)
    (h : ∀ m < n.val, m ≠ 48 → |slopeR kind.val mb.val b (cen x) m| ≤ 0.815) :
    fit.best_fit_loop kind b mb x n ⦃ (r : Bool) => r = true → Still kind.val mb.val b (cen x) ⦄ := by
  unfold fit.best_fit_loop
  have hK := KEYS_val
  have hA := A4_val
  have hF := FLAT_val
  split
  · rename_i g
    have g' : n.val < 88 := by scalar_tac
    split
    · rename_i e
      apply WP.spec_bind (slope_spec kind b mb x n hb hx hk g')
      intro s hs
      split
      · simp
      rename_i s1
      have s1' : s.val ≤ 2147483648 := by scalar_tac
      step as ⟨i, hi⟩
      split
      · simp
      rename_i s2
      have s2' : -2147483648 ≤ s.val := by scalar_tac
      step as ⟨n1, hn1⟩
      have hn1' : n1.val = n.val + 1 := hn1
      apply best_fit_loop_spec kind b mb x n1 hb hx hk (by omega)
      intro m hm hm2
      by_cases c : m = n.val
      · rw [c]
        have a1 : (s.val : ℝ) ≤ 2147483648 := by exact_mod_cast s1'
        have a2 : (-2147483648 : ℝ) ≤ s.val := by exact_mod_cast s2'
        rw [abs_le] at hs ⊢
        norm_num at hs ⊢
        constructor <;> linarith [hs.1, hs.2]
      · exact h m (by omega) hm2
    · rename_i e
      have e' : n.val = 48 := by simp at e; rw [e, hA]
      step as ⟨n1, hn1⟩
      have hn1' : n1.val = n.val + 1 := hn1
      apply best_fit_loop_spec kind b mb x n1 hb hx hk (by omega)
      intro m hm hm2
      exact h m (by omega) hm2
  · rename_i g
    have g' : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    intro _ m hm; exact h m (by omega)
termination_by 88 - n.val
decreasing_by all_goals omega

/-! ## A curve that nothing pulls on is the best one -/

/-- Summing over the lower keys of an interval is summing over its upper keys. -/
theorem sum_back (P v : ℕ → ℝ) {s : ℕ} (hs : s ≤ 88) (hP : ∀ n, 88 ≤ n + s → P n = 0) :
    ∑ n ∈ Finset.range 88, P n * v (n + s) = ∑ n ∈ Finset.range 88, back P s n * v n := by
  obtain ⟨m, hm⟩ : ∃ m, 88 = m + s := ⟨88 - s, by omega⟩
  have e1 : ∑ n ∈ Finset.range 88, P n * v (n + s) = ∑ n ∈ Finset.range m, P n * v (n + s) := by
    rw [hm, Finset.sum_range_add, add_eq_left]
    exact Finset.sum_eq_zero fun i _ => by rw [hP (m + i) (by omega)]; ring
  have e2 : ∑ n ∈ Finset.range 88, back P s n * v n = ∑ n ∈ Finset.range m, P n * v (n + s) := by
    rw [hm, add_comm m s, Finset.sum_range_add]
    have : ∑ i ∈ Finset.range s, back P s i * v i = 0 :=
      Finset.sum_eq_zero fun i hi => by
        have := Finset.mem_range.mp hi
        unfold back; rw [ite_eq_right (by omega)]; ring
    rw [this, zero_add]
    refine Finset.sum_congr rfl fun i _ => ?_
    unfold back; rw [ite_eq_left (by omega), Nat.add_sub_cancel_left, add_comm s i]
  rw [e1, e2]

theorem missR_diff (kind : ℕ) (b : Array U64 88#usize) (x y : ℕ → ℝ) (n r : ℕ) :
    missR kind b y n r = missR kind b x n r + ((y (n + ivl kind r 0) - y n) - (x (n + ivl kind r 0) - x n)) := by
  unfold missR widthR; split <;> ring

theorem bendR_diff (b : Array U64 88#usize) (x y : ℕ → ℝ) (i : ℕ) :
    bendR b y i = bendR b x i + ((y (i + 3) - 3 * y (i + 2) + 3 * y (i + 1) - y i) - (x (i + 3) - 3 * x (i + 2) + 3 * x (i + 1) - x i)) := by
  unfold bendR; ring

/-- The first-order change in the score from curve x to curve y is the slope at each key times how far the key moves. -/
theorem slope_sum (kind mb : ℕ) (b : Array U64 88#usize) (x v : ℕ → ℝ) :
    ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, pullR kind b x n r * (v (n + ivl kind r 0) - v n) +
      ∑ i ∈ Finset.range 85, bendW kind mb b x i * (v (i + 3) - 3 * v (i + 2) + 3 * v (i + 1) - v i) =
    ∑ n ∈ Finset.range 88, slopeR kind mb b x n * v n := by
  have hB : ∀ n, 88 ≤ n + 3 → bendW kind mb b x n = 0 := by
    intro n hn; unfold bendW smoothW; rw [ite_eq_left (Or.inr hn)]; simp
  set B := bendW kind mb b x with hBd
  have e1 : ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, pullR kind b x n r * (v (n + ivl kind r 0) - v n) =
      ∑ n ∈ Finset.range 88, (∑ r ∈ Finset.range 9, bothR kind b x n r) * v n := by
    simp only [Finset.sum_mul]
    rw [Finset.sum_comm, Finset.sum_comm (s := Finset.range 88)]
    refine Finset.sum_congr rfl fun r hr => ?_
    have t := (ivl_table kind r (Finset.mem_range.mp hr)).1
    have := sum_back (fun n => pullR kind b x n r) v (s := ivl kind r 0) (by omega) (fun n hn => by
      unfold pullR; rw [fitW_out hn]; simp)
    simp only [mul_sub, Finset.sum_sub_distrib, this]
    unfold bothR back
    simp only [sub_mul, Finset.sum_sub_distrib]
  have e2 : ∑ i ∈ Finset.range 85, B i * (v (i + 3) - 3 * v (i + 2) + 3 * v (i + 1) - v i) =
      ∑ i ∈ Finset.range 88, B i * (v (i + 3) - 3 * v (i + 2) + 3 * v (i + 1) - v i) := by
    rw [show (88 : ℕ) = 85 + 3 from rfl, Finset.sum_range_add, left_eq_add]
    exact Finset.sum_eq_zero fun i _ => by rw [hB (85 + i) (by omega)]; ring
  have s3 := sum_back B v (s := 3) (by norm_num) hB
  have s2 := sum_back B v (s := 2) (by norm_num) (fun n hn => hB n (by omega))
  have s1 := sum_back B v (s := 1) (by norm_num) (fun n hn => hB n (by omega))
  have e3 : ∑ i ∈ Finset.range 88, B i * (v (i + 3) - 3 * v (i + 2) + 3 * v (i + 1) - v i) =
      ∑ i ∈ Finset.range 88, B i * v (i + 3) - 3 * ∑ i ∈ Finset.range 88, B i * v (i + 2) + 3 * ∑ i ∈ Finset.range 88, B i * v (i + 1)
        - ∑ i ∈ Finset.range 88, B i * v i := by
    rw [Finset.mul_sum, Finset.mul_sum, ← Finset.sum_sub_distrib, ← Finset.sum_add_distrib, ← Finset.sum_sub_distrib]
    exact Finset.sum_congr rfl fun i _ => by ring
  rw [e1, e2, e3, s1, s2, s3, Finset.mul_sum, Finset.mul_sum, ← Finset.sum_sub_distrib, ← Finset.sum_add_distrib, ← Finset.sum_sub_distrib,
    ← Finset.sum_add_distrib]
  refine Finset.sum_congr rfl fun n _ => ?_
  unfold slopeR; rw [← hBd]; ring

/-- The score of any other curve y, exactly: that of x, plus the pull at x along the way to y, plus how far apart they are. -/
theorem score_expand (kind mb : ℕ) (b : Array U64 88#usize) (x y : ℕ → ℝ) :
    score kind b mb y = score kind b mb x + 2 * ∑ n ∈ Finset.range 88, slopeR kind mb b x n * (y n - x n) + apart kind mb x y := by
  rw [← slope_sum kind mb b x (fun n => y n - x n)]
  unfold score apart
  rw [mul_add, Finset.mul_sum, Finset.mul_sum]
  simp only [Finset.mul_sum]
  have h1 : ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, (fitW kind n r : ℝ) * missR kind b y n r ^ 2 =
      ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, (fitW kind n r : ℝ) * missR kind b x n r ^ 2 +
      ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, 2 * (pullR kind b x n r * (y (n + ivl kind r 0) - x (n + ivl kind r 0) - (y n - x n))) +
      ∑ n ∈ Finset.range 88, ∑ r ∈ Finset.range 9, (fitW kind n r : ℝ) * ((y (n + ivl kind r 0) - y n) - (x (n + ivl kind r 0) - x n)) ^ 2 := by
    rw [← Finset.sum_add_distrib, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun n _ => ?_
    rw [← Finset.sum_add_distrib, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun r _ => ?_
    rw [missR_diff kind b x y]; unfold pullR; ring
  have h2 : ∑ i ∈ Finset.range 85, (smoothW kind mb i : ℝ) * bendR b y i ^ 2 =
      ∑ i ∈ Finset.range 85, (smoothW kind mb i : ℝ) * bendR b x i ^ 2 +
      ∑ i ∈ Finset.range 85, 2 * (bendW kind mb b x i * (y (i + 3) - x (i + 3) - 3 * (y (i + 2) - x (i + 2)) + 3 * (y (i + 1) - x (i + 1)) - (y i - x i))) +
      ∑ i ∈ Finset.range 85, (smoothW kind mb i : ℝ) *
        ((y (i + 3) - 3 * y (i + 2) + 3 * y (i + 1) - y i) - (x (i + 3) - 3 * x (i + 2) + 3 * x (i + 1) - x i)) ^ 2 := by
    rw [← Finset.sum_add_distrib, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [bendR_diff b x y]; unfold bendW; ring
  rw [h1, h2]; ring

theorem still_best {kind mb : ℕ} {b : Array U64 88#usize} {x : ℕ → ℝ} (h : Still kind mb b x) (y : ℕ → ℝ) (hy : y 48 = x 48) :
    score kind b mb x + apart kind mb x y ≤ score kind b mb y + 1.63 * ∑ n ∈ Finset.range 88, |y n - x n| := by
  rw [score_expand kind mb b x y]
  have h1 : |∑ n ∈ Finset.range 88, slopeR kind mb b x n * (y n - x n)| ≤ 0.815 * ∑ n ∈ Finset.range 88, |y n - x n| := by
    rw [Finset.mul_sum]
    refine (Finset.abs_sum_le_sum_abs _ _).trans (Finset.sum_le_sum fun n hn => ?_)
    rw [abs_mul]
    by_cases c : n = 48
    · rw [c, hy]; simp
    · exact mul_le_mul_of_nonneg_right (h n (Finset.mem_range.mp hn) c) (abs_nonneg _)
  rw [abs_le] at h1
  linarith [h1.1]

theorem apart_nonneg (kind mb : ℕ) (x y : ℕ → ℝ) : 0 ≤ apart kind mb x y := by
  unfold apart
  refine add_nonneg (Finset.sum_nonneg fun n hn => Finset.sum_nonneg fun r hr => ?_) (Finset.sum_nonneg fun i _ => ?_)
  · exact mul_nonneg (by exact_mod_cast (fitW_bounds kind (Finset.mem_range.mp hn) (Finset.mem_range.mp hr)).1) (sq_nonneg _)
  · exact mul_nonneg (by exact_mod_cast (smoothW_bounds kind mb i).1) (sq_nonneg _)

/-- **An accepted curve is the best fit**, for any strings, any break and any proposal: `best_fit` always answers, and when it says yes,
A4's first partial is on the reference pitch and every other curve y with the same A4 scores at least as badly, but for 1.63 (three-
millionths of a cent) times how far y is from x in all, and then worse still by how far apart the two are where it counts. -/
theorem best_fit_spec (kind : Usize) (b : Array U64 88#usize) (mb : Usize) (x : Array I64 88#usize) :
    fit.best_fit kind b mb x ⦃ (r : Bool) => r = true → kind.val ≤ 3 ∧ Fine b ∧ InRange x ∧
      |cen x 48 + pOff (bA b 48) 1| < 1.2 / 2 ^ 32 ∧
      ∀ y : ℕ → ℝ, y 48 = cen x 48 → score kind.val b mb.val (cen x) + apart kind.val mb.val (cen x) y ≤
        score kind.val b mb.val y + 1.63 * ∑ n ∈ Finset.range 88, |y n - cen x n| ⦄ := by
  unfold fit.best_fit
  have k3 := BOOK_val
  have hA := A4_val
  split
  · simp
  rename_i g
  have hk : kind.val ≤ 3 := by scalar_tac
  split
  · simp
  step as ⟨v, hv⟩
  split
  swap
  · simp
  rename_i g1
  have hb := hv.mp g1
  step as ⟨w, hw⟩
  split
  swap
  · simp
  rename_i g2
  have hx := hw.mp g2
  step as ⟨i, i1, i2⟩
  split
  · simp
  rename_i g3
  have g3' : i.val = 0 := by simp at g3; rw [g3]
  apply WP.spec_mono (best_fit_loop_spec kind b mb x 0#usize hb hx hk (by simp) (by simp))
  intro r hr h
  refine ⟨hk, hb, hx, ?_, fun y hy => still_best (hr h) y hy⟩
  rw [g3', hA] at i2
  rw [lt_div_iff₀ (by positivity)]
  have : |((0 : ℤ) : ℝ) - (cen x 48 + pOff (bA b 48) 1) * 2 ^ 32| = |cen x 48 + pOff (bA b 48) 1| * 2 ^ 32 := by
    rw [Int.cast_zero, zero_sub, abs_neg, abs_mul, abs_of_pos (by positivity : (0 : ℝ) < 2 ^ 32)]
  rw [← this]; exact i2

/-- In plain numbers: no curve with the same A4 and within 100 cents of an accepted one at every key beats its score by as much as five
thousandths of a square cent, over all the intervals of the piano together. -/
theorem best_fit_best (kind : Usize) (b : Array U64 88#usize) (mb : Usize) (x : Array I64 88#usize) :
    fit.best_fit kind b mb x ⦃ (r : Bool) => r = true → ∀ y : ℕ → ℝ, y 48 = cen x 48 → (∀ n < 88, |y n - cen x n| ≤ 100) →
      score kind.val b mb.val (cen x) / 3000000 ≤ score kind.val b mb.val y / 3000000 + 0.005 ⦄ := by
  apply WP.spec_mono (best_fit_spec kind b mb x)
  intro r hr h y hy hy2
  have h1 := (hr h).2.2.2.2 y hy
  have h2 := apart_nonneg kind.val mb.val (cen x) y
  have h3 : ∑ n ∈ Finset.range 88, |y n - cen x n| ≤ 8800 := by
    calc _ ≤ ∑ _n ∈ Finset.range 88, (100 : ℝ) := Finset.sum_le_sum fun n hn => hy2 n (Finset.mem_range.mp hn)
      _ = _ := by simp; norm_num
  rw [← sub_le_iff_le_add', ← sub_div, div_le_iff₀ (by norm_num)]
  linarith

/-- And any curve y that does score as well has very nearly the same widths: each interval's difference from x, squared and weighted, is at
most 1.63 times how far the two curves are apart in all. -/
theorem best_fit_close (kind : Usize) (b : Array U64 88#usize) (mb : Usize) (x : Array I64 88#usize) :
    fit.best_fit kind b mb x ⦃ (r : Bool) => r = true → ∀ y : ℕ → ℝ, y 48 = cen x 48 → score kind.val b mb.val y ≤ score kind.val b mb.val (cen x) →
      ∀ n < 88, ∀ r < 9, (fitW kind.val n r : ℝ) * ((y (n + ivl kind.val r 0) - y n) - (cen x (n + ivl kind.val r 0) - cen x n)) ^ 2 ≤
        1.63 * ∑ n ∈ Finset.range 88, |y n - cen x n| ⦄ := by
  apply WP.spec_mono (best_fit_spec kind b mb x)
  intro r hr h y hy hy2 n hn q hq
  have h1 := (hr h).2.2.2.2 y hy
  have p1 : ∀ n ∈ Finset.range 88, ∀ r ∈ Finset.range 9,
      0 ≤ (fitW kind.val n r : ℝ) * ((y (n + ivl kind.val r 0) - y n) - (cen x (n + ivl kind.val r 0) - cen x n)) ^ 2 := fun n hn r hr =>
    mul_nonneg (by exact_mod_cast (fitW_bounds kind.val (Finset.mem_range.mp hn) (Finset.mem_range.mp hr)).1) (sq_nonneg _)
  have h2 : (fitW kind.val n q : ℝ) * ((y (n + ivl kind.val q 0) - y n) - (cen x (n + ivl kind.val q 0) - cen x n)) ^ 2 ≤ apart kind.val mb.val (cen x) y := by
    unfold apart
    have a1 := Finset.single_le_sum (f := fun r => (fitW kind.val n r : ℝ) * ((y (n + ivl kind.val r 0) - y n) - (cen x (n + ivl kind.val r 0) - cen x n)) ^ 2)
      (p1 n (Finset.mem_range.mpr hn)) (Finset.mem_range.mpr hq)
    have a2 := Finset.single_le_sum (f := fun n => ∑ r ∈ Finset.range 9, (fitW kind.val n r : ℝ) *
      ((y (n + ivl kind.val r 0) - y n) - (cen x (n + ivl kind.val r 0) - cen x n)) ^ 2) (fun n hn => Finset.sum_nonneg (p1 n hn)) (Finset.mem_range.mpr hn)
    have a3 : 0 ≤ ∑ i ∈ Finset.range 85, (smoothW kind.val mb.val i : ℝ) *
        ((y (i + 3) - 3 * y (i + 2) + 3 * y (i + 1) - y i) - (cen x (i + 3) - 3 * cen x (i + 2) + 3 * cen x (i + 1) - cen x i)) ^ 2 :=
      Finset.sum_nonneg fun i _ => mul_nonneg (by exact_mod_cast (smoothW_bounds kind.val mb.val i).1) (sq_nonneg _)
    linarith
  linarith

end

end Tuning
