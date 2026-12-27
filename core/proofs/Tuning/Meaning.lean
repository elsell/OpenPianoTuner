import Tuning.Curve

/-! # What the numbers mean
Facts about real numbers, with no code in them: the law of a stiff string, and why the curve's equations say what a tuner wants. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section


/-- Frequency of partial k of a stiff string (Fletcher 1964): f fundamental, B inharmonicity. -/
def partialR (f B k : ℝ) : ℝ := k * f * Real.sqrt (1 + k ^ 2 * B)

/-- Partial k sits `pOff` cents above k times the fundamental. -/
theorem partial_cents {f B k : ℝ} (hf : 0 < f) (hB : 0 ≤ B) (hk : 0 < k) :
    centsR (partialR f B k) (k * f) = pOff B (k ^ 2) := by
  have h1 : (0 : ℝ) < 1 + k ^ 2 * B := by positivity
  unfold centsR partialR pOff
  rw [mul_div_cancel_left₀ _ (by positivity : k * f ≠ 0), Real.sqrt_eq_rpow, Real.logb_rpow_eq_mul_logb_of_pos h1]
  ring

/-- Partials rise with their number and with B: never flat of the harmonic. -/
theorem pOff_nonneg {B k2 : ℝ} (hB : 0 ≤ B) (hk : 0 ≤ k2) : 0 ≤ pOff B k2 := by
  unfold pOff
  have : 0 ≤ Real.logb 2 (1 + k2 * B) := Real.logb_nonneg (by norm_num) (by nlinarith [mul_nonneg hk hB])
  linarith

theorem pOff_mono {B B' k2 k2' : ℝ} (hB : 0 ≤ B) (hk : 0 ≤ k2) (h1 : B ≤ B') (h2 : k2 ≤ k2') : pOff B k2 ≤ pOff B' k2' := by
  unfold pOff
  have : k2 * B ≤ k2' * B' := mul_le_mul h2 h1 hB (le_trans hk h2)
  have h0 := mul_nonneg hk hB
  have := Real.logb_le_logb_of_le (b := 2) (by norm_num) (by linarith) (by linarith : 1 + k2 * B ≤ 1 + k2' * B')
  linarith

/-- Two sounding partials are the same pitch exactly when the interval's width, as the code computes it, is zero; wide means the upper
one is sharp, and the beat between them has the sign of the width. -/
theorem width_eq {f g B C a b : ℝ} (hf : 0 < f) (hg : 0 < g) (hB : 0 ≤ B) (hC : 0 ≤ C) (ha : 0 < a) (hb : 0 < b) :
    centsR (partialR g C b) (partialR f B a) = centsR g f + pOff C (b ^ 2) - pOff B (a ^ 2) - centsR a b := by
  have h1 : (0 : ℝ) < 1 + a ^ 2 * B := by positivity
  have h2 : (0 : ℝ) < 1 + b ^ 2 * C := by positivity
  have s1 := Real.sqrt_pos.mpr h1
  have s2 := Real.sqrt_pos.mpr h2
  have e1 : Real.logb 2 (Real.sqrt (1 + a ^ 2 * B)) = Real.logb 2 (1 + a ^ 2 * B) / 2 := by
    rw [Real.sqrt_eq_rpow, Real.logb_rpow_eq_mul_logb_of_pos h1]; ring
  have e2 : Real.logb 2 (Real.sqrt (1 + b ^ 2 * C)) = Real.logb 2 (1 + b ^ 2 * C) / 2 := by
    rw [Real.sqrt_eq_rpow, Real.logb_rpow_eq_mul_logb_of_pos h2]; ring
  unfold centsR partialR pOff
  rw [Real.logb_div (by positivity) (by positivity), Real.logb_mul (by positivity) s2.ne', Real.logb_mul hb.ne' hg.ne',
    Real.logb_mul (by positivity) s1.ne', Real.logb_mul ha.ne' hf.ne', Real.logb_div hg.ne' hf.ne', Real.logb_div ha.ne' hb.ne', e1, e2]
  ring

theorem centsR_pos_iff {a b : ℝ} (ha : 0 < a) (hb : 0 < b) : 0 < centsR a b ↔ b < a := by
  unfold centsR
  rw [mul_pos_iff_of_pos_left (by norm_num), Real.logb_pos_iff (by norm_num) (by positivity), one_lt_div hb]

theorem centsR_eq_zero_iff {a b : ℝ} (ha : 0 < a) (hb : 0 < b) : centsR a b = 0 ↔ a = b := by
  constructor
  · intro h
    rcases lt_trichotomy a b with h1 | h1 | h1
    · have h2 := (centsR_pos_iff hb ha).mpr h1
      have : centsR b a = -centsR a b := by unfold centsR; rw [Real.logb_div hb.ne' ha.ne', Real.logb_div ha.ne' hb.ne']; ring
      linarith
    · exact h1
    · have h2 := (centsR_pos_iff ha hb).mpr h1; linarith
  · intro h; unfold centsR; rw [h, div_self hb.ne']; simp

/-- Two partials of one string give its inharmonicity exactly (the formula used on the first two partials found). -/
theorem two_partials {f B j k : ℝ} (hf : 0 < f) (hB : 0 < B) (hj : 0 < j) (hjk : j < k) :
    let r := ((j * partialR f B k) / (k * partialR f B j)) ^ 2
    (1 - r) / (r * j ^ 2 - k ^ 2) = B := by
  intro r
  have hk : 0 < k := lt_trans hj hjk
  have h1 : (0 : ℝ) < 1 + j ^ 2 * B := by positivity
  have h2 : (0 : ℝ) < 1 + k ^ 2 * B := by positivity
  have hr : r = (1 + k ^ 2 * B) / (1 + j ^ 2 * B) := by
    show ((j * partialR f B k) / (k * partialR f B j)) ^ 2 = _
    unfold partialR
    have e : j * (k * f * Real.sqrt (1 + k ^ 2 * B)) / (k * (j * f * Real.sqrt (1 + j ^ 2 * B))) =
        Real.sqrt (1 + k ^ 2 * B) / Real.sqrt (1 + j ^ 2 * B) := by
      have := (Real.sqrt_pos.mpr h1).ne'; field_simp
    rw [e, div_pow, Real.sq_sqrt h1.le, Real.sq_sqrt h2.le]
  have hsq : j ^ 2 < k ^ 2 := by nlinarith
  have hne : r * j ^ 2 - k ^ 2 ≠ 0 := by
    rw [hr]; intro h
    have : (1 + k ^ 2 * B) * j ^ 2 = k ^ 2 * (1 + j ^ 2 * B) := by field_simp at h; linarith
    nlinarith
  rw [div_eq_iff hne, hr]; field_simp; ring

/-- The straight line behind the inharmonicity fit: (f_k / k)^2 = f^2 + f^2 B k^2. -/
theorem partial_line {f B k : ℝ} (hB : 0 ≤ B) (hk : 0 < k) : (partialR f B k / k) ^ 2 = f ^ 2 + f ^ 2 * B * k ^ 2 := by
  unfold partialR
  have e : k * f * Real.sqrt (1 + k ^ 2 * B) / k = f * Real.sqrt (1 + k ^ 2 * B) := by field_simp
  rw [e, mul_pow, Real.sq_sqrt (by positivity)]; ring

/-- The weighted straight-line formulas give back the line that the points lie on, whatever the weights, as long as two points
with weight differ. So on clean partials the fit gives the string's true f and B. -/
theorem line_fit_exact {ι : Type*} (s : Finset ι) (w x y : ι → ℝ) (a b : ℝ) (h : ∀ i ∈ s, y i = a + b * x i)
    (hD : (∑ i ∈ s, w i) * (∑ i ∈ s, w i * x i * x i) - (∑ i ∈ s, w i * x i) * (∑ i ∈ s, w i * x i) ≠ 0) :
    let S := ∑ i ∈ s, w i; let Sx := ∑ i ∈ s, w i * x i; let Sy := ∑ i ∈ s, w i * y i
    let Sxx := ∑ i ∈ s, w i * x i * x i; let Sxy := ∑ i ∈ s, w i * x i * y i
    (S * Sxy - Sx * Sy) / (S * Sxx - Sx * Sx) = b ∧ S * a = Sy - b * Sx := by
  intro S Sx Sy Sxx Sxy
  have e1 : Sy = a * S + b * Sx := by
    show ∑ i ∈ s, w i * y i = a * ∑ i ∈ s, w i + b * ∑ i ∈ s, w i * x i
    rw [Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i hi => by rw [h i hi]; ring
  have e2 : Sxy = a * Sx + b * Sxx := by
    show ∑ i ∈ s, w i * x i * y i = a * ∑ i ∈ s, w i * x i + b * ∑ i ∈ s, w i * x i * x i
    rw [Finset.mul_sum, Finset.mul_sum, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i hi => by rw [h i hi]; ring
  constructor
  · rw [div_eq_iff hD, e1, e2]; ring
  · rw [e1]; ring

/-- Why the interval-weighted, pure-twelfth and two-interval curves are best fits: their residuals are straight-line functions of the
targets, so targets x at which no small change helps (the normal equations) cannot be beaten by any other targets y. L i is how residual
i changes with the targets, c i its value with every target at zero. About the method; `best_fit_spec` says it of the code, rounding included. -/
theorem least_squares_best {ι V : Type*} [AddCommGroup V] [Module ℝ V] (s : Finset ι) (w c : ι → ℝ) (L : ι → V →ₗ[ℝ] ℝ)
    (hw : ∀ i ∈ s, 0 ≤ w i) (x : V) (h : ∀ v : V, ∑ i ∈ s, w i * (L i x + c i) * L i v = 0) (y : V) :
    ∑ i ∈ s, w i * (L i x + c i) ^ 2 ≤ ∑ i ∈ s, w i * (L i y + c i) ^ 2 := by
  have e : ∑ i ∈ s, w i * (L i y + c i) ^ 2 = ∑ i ∈ s, w i * (L i x + c i) ^ 2 +
      2 * ∑ i ∈ s, w i * (L i x + c i) * L i (y - x) + ∑ i ∈ s, w i * (L i (y - x)) ^ 2 := by
    rw [Finset.mul_sum, ← Finset.sum_add_distrib, ← Finset.sum_add_distrib]
    refine Finset.sum_congr rfl fun i _ => ?_
    rw [map_sub]; ring
  rw [e, h (y - x)]
  have : 0 ≤ ∑ i ∈ s, w i * (L i (y - x)) ^ 2 := Finset.sum_nonneg fun i hi => mul_nonneg (hw i hi) (sq_nonneg _)
  linarith

/-- Tension T moves a string's pitch and its inharmonicity together so that B f^2 stays put (steel of stiffness E, core d, length l,
mass per length m): the check for "is this the same piano?" ignores drift for this reason. -/
theorem same_string {T T' E d l m : ℝ} (hT : 0 < T) (hT' : 0 < T') (hl : 0 < l) (hm : 0 < m) :
    let B := fun T : ℝ => Real.pi ^ 3 * E * d ^ 4 / (64 * T * l ^ 2)
    let f := fun T : ℝ => Real.sqrt (T / m) / (2 * l)
    B T * f T ^ 2 = B T' * f T' ^ 2 := by
  simp only [div_pow]
  rw [Real.sq_sqrt (by positivity), Real.sq_sqrt (by positivity)]
  field_simp

/-! ## The octave blend, exactly -/

/-- The exact octave blend for strings b: y n is key n's fundamental in cents from equal temperament. -/
structure Exact (b : Array U64 88#usize) (y : ℕ → ℝ) : Prop where
  pitch : y 48 = -pOff (bA b 48) 1
  octave : ∀ n < 76, y (n + 12) - y n = octR b n
  even : ∀ n, 36 ≤ n → n ≤ 48 → y n = y 36 + (y 48 - y 36) * ((n : ℝ) - 36) / 12

/-- **The curve the code returns is the exact octave blend to within 15 units of 2^-32 cent (3.5 billionths of a cent) on every
key**, for any strings the code accepts. -/
theorem blend_close {b : Array U64 88#usize} {x : Array I64 88#usize} {y : ℕ → ℝ} (hx : IsBlend b x) (hy : Exact b y) :
    ∀ n < 88, |(ent x n : ℝ) - y n * 2 ^ 32| < 15 := by
  have h48 : |(ent x 48 : ℝ) - y 48 * 2 ^ 32| < 1.2 := by
    have := hx.pitch; rw [hy.pitch]; convert this using 2; ring
  have step1 : ∀ n < 76, |((ent x (n + 12) : ℝ) - y (n + 12) * 2 ^ 32) - ((ent x n : ℝ) - y n * 2 ^ 32)| < 2.4 := by
    intro n hn
    have h1 := hx.octave n hn
    have h2 := hy.octave n hn
    rw [← h2] at h1; push_cast at h1
    convert h1 using 2; ring
  have h36 : |(ent x 36 : ℝ) - y 36 * 2 ^ 32| < 3.6 := by
    have := step1 36 (by norm_num)
    norm_num at this
    rw [abs_lt] at this h48 ⊢
    constructor <;> linarith [this.1, this.2, h48.1, h48.2]
  have hmid : ∀ n, 36 ≤ n → n ≤ 48 → |(ent x n : ℝ) - y n * 2 ^ 32| < 4.6 := by
    intro n h1 h2
    have e1 := hx.even n h1 h2
    have e2 := hy.even n h1 h2
    have h1R : (36 : ℝ) ≤ n := by exact_mod_cast h1
    have h2R : (n : ℝ) ≤ 48 := by exact_mod_cast h2
    set u : ℝ := ((n : ℝ) - 36) / 12 with hu
    have hu0 : 0 ≤ u := by rw [hu]; apply div_nonneg <;> linarith
    have hu1 : u ≤ 1 := by rw [hu, div_le_one (by norm_num)]; linarith
    rw [mul_div_assoc, ← hu] at e1 e2
    rw [abs_lt] at e1 h36 h48 ⊢
    constructor <;> nlinarith [e1.1, e1.2, h36.1, h36.2, h48.1, h48.2]
  have hup : ∀ k n : ℕ, 36 ≤ n → n ≤ 48 → n + 12 * k < 88 → |(ent x (n + 12 * k) : ℝ) - y (n + 12 * k) * 2 ^ 32| < (4.6 : ℝ) + 2.4 * (k : ℝ) := by
    intro k
    induction k with
    | zero => intro n h1 h2 _; simpa using hmid n h1 h2
    | succ k ih =>
      intro n h1 h2 h3
      have a := ih n h1 h2 (by omega)
      have b := step1 (n + 12 * k) (by omega)
      have e : n + 12 * k + 12 = n + 12 * (k + 1) := by ring
      rw [e] at b
      push_cast
      rw [abs_lt] at a b ⊢
      constructor <;> linarith [a.1, a.2, b.1, b.2]
  have hdn : ∀ k n : ℕ, 36 ≤ n + 12 * k → n + 12 * k ≤ 48 → |(ent x n : ℝ) - y n * 2 ^ 32| < (4.6 : ℝ) + 2.4 * (k : ℝ) := by
    intro k
    induction k with
    | zero => intro n h1 h2; simpa using hmid n (by omega) (by omega)
    | succ k ih =>
      intro n h1 h2
      have a := ih (n + 12) (by omega) (by omega)
      have b := step1 n (by omega)
      push_cast
      rw [abs_lt] at a b ⊢
      constructor <;> linarith [a.1, a.2, b.1, b.2]
  intro n hn
  by_cases h : 36 ≤ n
  · obtain ⟨k, m, hm1, hm2, hm3, hk⟩ : ∃ k m : ℕ, 36 ≤ m ∧ m ≤ 48 ∧ n = m + 12 * k ∧ k ≤ 4 :=
      ⟨(n - 36) / 12, 36 + (n - 36) % 12, by omega, by omega, by omega, by omega⟩
    have := hup k m hm1 hm2 (by omega)
    rw [← hm3] at this
    have hkR : (k : ℝ) ≤ 4 := by exact_mod_cast hk
    refine lt_of_lt_of_le this ?_
    norm_num; linarith
  · obtain ⟨k, h1, h2, hk⟩ : ∃ k : ℕ, 36 ≤ n + 12 * k ∧ n + 12 * k ≤ 48 ∧ k ≤ 3 :=
      ⟨(47 - n) / 12, by omega, by omega, by omega⟩
    have := hdn k n h1 h2
    have hkR : (k : ℝ) ≤ 3 := by exact_mod_cast hk
    refine lt_of_lt_of_le this ?_
    norm_num; linarith

/-- The published recipe, as the prototype computes it: f n is key n's fundamental in hertz. A4's first partial is a4; each octave is
2 f sqrt((1 + 4 q^2 B) / (1 + q^2 B')); A3 to A4 is evenly spaced in pitch. -/
structure Recipe (b : Array U64 88#usize) (a4 : ℝ) (f : ℕ → ℝ) : Prop where
  pos : ∀ n, 0 < f n
  pitch : f 48 = a4 / Real.sqrt (1 + bA b 48)
  octave : ∀ n < 76, f (n + 12) = 2 * f n * Real.sqrt ((1 + 4 * q2R n * bA b n) / (1 + q2R n * bA b (n + 12)))
  even : ∀ n, 36 ≤ n → n ≤ 48 → f n = f 36 * (f 48 / f 36) ^ (((n : ℝ) - 36) / 12)

theorem bA_nonneg (b : Array U64 88#usize) (n : ℕ) : 0 ≤ bA b n := by unfold bA bR; positivity
theorem q2R_nonneg (n : ℕ) : 0 ≤ q2R n := by unfold q2R; positivity

/-- The recipe's frequencies, read in cents from equal temperament, are the exact blend. -/
theorem recipe_exact {b : Array U64 88#usize} {a4 : ℝ} {f : ℕ → ℝ} (ha : 0 < a4) (h : Recipe b a4 f) :
    Exact b (fun n => centsR (f n) a4 - 100 * ((n : ℝ) - 48)) := by
  have lf : ∀ n, centsR (f n) a4 = 1200 * (Real.logb 2 (f n) - Real.logb 2 a4) := fun n => by
    unfold centsR; rw [Real.logb_div (h.pos n).ne' ha.ne']
  have hs : ∀ x : ℝ, 0 < x → Real.logb 2 (Real.sqrt x) = Real.logb 2 x / 2 := fun x hx => by
    rw [Real.sqrt_eq_rpow, Real.logb_rpow_eq_mul_logb_of_pos hx]; ring
  refine ⟨?_, ?_, ?_⟩
  · show centsR (f 48) a4 - 100 * (((48 : ℕ) : ℝ) - 48) = _
    have h1 : (0 : ℝ) < 1 + bA b 48 := by have := bA_nonneg b 48; linarith
    rw [lf, h.pitch, Real.logb_div ha.ne' (Real.sqrt_pos.mpr h1).ne', hs _ h1]
    unfold pOff; push_cast; ring_nf
  · intro n hn
    show centsR (f (n + 12)) a4 - 100 * (((n + 12 : ℕ) : ℝ) - 48) - (centsR (f n) a4 - 100 * ((n : ℝ) - 48)) = _
    have h1 : (0 : ℝ) < 1 + 4 * q2R n * bA b n := by have := mul_nonneg (q2R_nonneg n) (bA_nonneg b n); nlinarith
    have h2 : (0 : ℝ) < 1 + q2R n * bA b (n + 12) := by have := mul_nonneg (q2R_nonneg n) (bA_nonneg b (n + 12)); linarith
    have hfn := h.pos n
    rw [lf, lf, h.octave n hn, Real.logb_mul (by positivity) (Real.sqrt_pos.mpr (div_pos h1 h2)).ne', Real.logb_mul (by norm_num) hfn.ne',
      hs _ (div_pos h1 h2), Real.logb_div h1.ne' h2.ne', Real.logb_self_eq_one (by norm_num)]
    unfold octR pOff; push_cast; ring
  · intro n h1 h2
    show centsR (f n) a4 - 100 * ((n : ℝ) - 48) = centsR (f 36) a4 - 100 * (((36 : ℕ) : ℝ) - 48) +
      (centsR (f 48) a4 - 100 * (((48 : ℕ) : ℝ) - 48) - (centsR (f 36) a4 - 100 * (((36 : ℕ) : ℝ) - 48))) * ((n : ℝ) - 36) / 12
    have p36 := h.pos 36
    have p48 := h.pos 48
    have hr : 0 < f 48 / f 36 := div_pos p48 p36
    rw [lf, lf, lf, h.even n h1 h2, Real.logb_mul p36.ne' (Real.rpow_pos_of_pos hr _).ne', Real.logb_rpow_eq_mul_logb_of_pos hr,
      Real.logb_div p48.ne' p36.ne']
    push_cast; ring

/-- On the exact blend, partial 2q of a key and partial q of the key an octave up are the same pitch: the octave does not beat there. -/
theorem recipe_octave_beatless {b : Array U64 88#usize} {a4 : ℝ} {f : ℕ → ℝ} (h : Recipe b a4 f) {n : ℕ} (hn : n < 76) :
    partialR (f (n + 12)) (bA b (n + 12)) (Real.sqrt (q2R n)) = partialR (f n) (bA b n) (2 * Real.sqrt (q2R n)) := by
  have hq := q2R_nonneg n
  have h1 : (0 : ℝ) < 1 + 4 * q2R n * bA b n := by have := mul_nonneg hq (bA_nonneg b n); nlinarith
  have h2 : (0 : ℝ) < 1 + q2R n * bA b (n + 12) := by have := mul_nonneg hq (bA_nonneg b (n + 12)); linarith
  unfold partialR
  rw [mul_pow, Real.sq_sqrt hq, h.octave n hn, Real.sqrt_div h1.le]
  have := (Real.sqrt_pos.mpr h2).ne'
  have e : (1 : ℝ) + 2 ^ 2 * q2R n * bA b n = 1 + 4 * q2R n * bA b n := by norm_num
  rw [e]; field_simp

end

end Tuning
