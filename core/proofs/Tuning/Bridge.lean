import Tuning.Width

/-! # The bridge model's pitch raise
How the bridge gives as strings are pulled up comes from the piano's geometry, and is not proven. What is done with it is: the amounts
added are exactly the model's, never past the cap, never the wrong way, and keys that are already tuned don't count. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

@[step] private theorem cast_ii {s : IScalarTy} (t : IScalarTy) (x : IScalar s) (h : IScalar.min t ≤ x.val ∧ x.val ≤ IScalar.max t) :
    lift (IScalar.cast t x) ⦃ y => y.val = x.val ⦄ := IScalar.cast_inBounds_spec t x h

/-- Does key k still count at key n? Not when it is tuned already, unless it is n itself. -/
def Counts (done : Array Bool 88#usize) (n k : ℕ) : Prop := k = n ∨ done.val[k]! = false

/-- How much key n drops when key k is raised by 1, with 40 fractional bits; 0 for a key that no longer counts. -/
def giveN (r : Array U64 88#usize) (done : Array Bool 88#usize) (n k : ℕ) : ℤ :=
  if k ≠ n ∧ done.val[k]! = true then 0 else (r.val[k]!).val

theorem giveN_nonneg (r : Array U64 88#usize) (done : Array Bool 88#usize) (n k : ℕ) : 0 ≤ giveN r done n k := by
  unfold giveN; split <;> omega

theorem giveN_zero {r : Array U64 88#usize} {done : Array Bool 88#usize} {n k : ℕ} (h : ¬ Counts done n k) : giveN r done n k = 0 := by
  unfold Counts at h; unfold giveN
  rw [ite_eq_left]
  push Not at h
  exact ⟨h.1, by simpa using h.2⟩

/-- All of key n's drops together, and the drop itself: each counted key's reading times how the bridge gives. -/
def giveSum (r : Array U64 88#usize) (done : Array Bool 88#usize) (n : ℕ) : ℤ := ∑ k ∈ Finset.range 88, giveN r done n k
def dropSum (r : Array U64 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (n : ℕ) : ℤ :=
  ∑ k ∈ Finset.range 88, giveN r done n k * ent d k

@[step]
theorem give_spec (r : Array U64 88#usize) (done : Array Bool 88#usize) (n k : Usize) (hk : k.val < 88) :
    raise.give r done n k ⦃ (q : U64) => (q.val : ℤ) = giveN r done n.val k.val ⦄ := by
  unfold raise.give
  have l1 : r.val.length = 88 := by simp
  have l2 : done.val.length = 88 := by simp
  split
  · rename_i h
    have h' : k.val ≠ n.val := by simpa using h
    step as ⟨g, hg⟩
    have hg' : g = done.val[k.val]! := hg.trans (get_eq (by omega)).symm
    split
    · rename_i g1
      simp only [WP.spec_ok]
      unfold giveN; rw [ite_eq_left ⟨h', by rw [← hg']; exact g1⟩]; simp
    · rename_i g1
      step as ⟨q, hq⟩
      unfold giveN; rw [ite_eq_right (by rw [← hg']; tauto), hq, get_eq (by omega)]
  · rename_i h
    have h' : k.val = n.val := by simpa using h
    step as ⟨q, hq⟩
    unfold giveN; rw [ite_eq_right (by tauto), hq, get_eq (by omega)]

theorem drop_loop_spec (r : Array U64 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (n : Usize) (s : I128) (w : U64)
    (k : Usize) (hd : InRange d) (hk : k.val ≤ 88)
    (hs : s.val = ∑ i ∈ Finset.range k.val, giveN r done n.val i * ent d i)
    (hw : (w.val : ℤ) = ∑ i ∈ Finset.range k.val, giveN r done n.val i)
    (hw2 : (w.val : ℤ) ≤ k.val * 2 ^ 40) (hs2 : |s.val| ≤ w.val * (1200 * 2 ^ 32)) :
    raise.drop_loop r d done n s w k ⦃ o =>
      (giveSum r done n.val ≤ 2 ^ 40 → ∃ v : I64, o = some v ∧ v.val = (dropSum r d done n.val).tdiv (2 ^ 40)) ∧
      (2 ^ 40 < giveSum r done n.val → o = none) ⦄ := by
  unfold raise.drop_loop
  have hK := KEYS_val
  have hl : d.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : k.val < 88 := by scalar_tac
    step as ⟨q, hq⟩
    split
    · rename_i g
      have g' : 2 ^ 40 < (q.val : ℤ) := by scalar_tac
      simp only [WP.spec_ok]
      have : 2 ^ 40 < giveSum r done n.val := by
        refine lt_of_lt_of_le g' ?_
        rw [hq]
        exact Finset.single_le_sum (f := fun k => giveN r done n.val k) (fun i _ => giveN_nonneg r done n.val i) (Finset.mem_range.mpr hlt')
      exact ⟨fun h => by omega, fun _ => trivial⟩
    · rename_i g
      have g' : (q.val : ℤ) ≤ 2 ^ 40 := by scalar_tac
      have hw3 : w.val ≤ 87 * 2 ^ 40 := by
        have : (k.val : ℤ) ≤ 87 := by omega
        nlinarith
      step as ⟨w1, h1⟩
      step as ⟨i, hi⟩
      step as ⟨i1, h2⟩
      have h2' : i1.val = ent d k.val := by rw [h2]; exact ent_get d _ (by omega)
      have hdk := hd k.val hlt'
      rw [← h2'] at hdk
      step as ⟨i2, h3⟩
      have hm : |(q.val : ℤ) * i1.val| ≤ q.val * (1200 * 2 ^ 32) := by
        rw [abs_mul, abs_of_nonneg (by omega : (0 : ℤ) ≤ (q.val : ℤ))]
        exact mul_le_mul_of_nonneg_left hdk (by omega)
      have hm2 : (q.val : ℤ) * (1200 * 2 ^ 32) ≤ 2 ^ 40 * (1200 * 2 ^ 32) := by nlinarith
      have hs3 : (w.val : ℤ) * (1200 * 2 ^ 32) ≤ 87 * 2 ^ 40 * (1200 * 2 ^ 32) := by
        have : (w.val : ℤ) ≤ 87 * 2 ^ 40 := by exact_mod_cast hw3
        nlinarith
      have hi' : i.val = (q.val : ℤ) := by rw [hi]
      step as ⟨i3, h4⟩
      have h4' : i3.val = (q.val : ℤ) * i1.val := by rw [h4, hi', h3]
      rw [← h4'] at hm
      have hm' := abs_le.mp hm
      have hs2' := abs_le.mp hs2
      step as ⟨s1, h5⟩
      step as ⟨k1, h6⟩
      have h6' : k1.val = k.val + 1 := h6
      have h1' : (w1.val : ℤ) = w.val + q.val := by rw [h1]; push_cast; ring
      apply drop_loop_spec r d done n s1 w1 k1 hd (by omega)
      · rw [h5, h6', Finset.sum_range_succ, ← hs, h4', hq, h2']
      · rw [h1', h6', Finset.sum_range_succ, ← hw, hq]
      · rw [h1', h6']; push_cast; omega
      · rw [h5, h1', add_mul]
        exact (abs_add_le _ _).trans (add_le_add hs2 hm)
  · rename_i hge
    have he : k.val = 88 := by scalar_tac
    rw [he] at hs hw
    have hw' : (w.val : ℤ) = giveSum r done n.val := hw
    have hs' : s.val = dropSum r d done n.val := hs
    split
    · rename_i g
      have g' : 2 ^ 40 < (w.val : ℤ) := by scalar_tac
      simp only [WP.spec_ok]
      exact ⟨fun h => by omega, fun _ => trivial⟩
    · rename_i g
      have g' : (w.val : ℤ) ≤ 2 ^ 40 := by scalar_tac
      step as ⟨i, hi⟩
      have hi' : i.val = s.val.tdiv (2 ^ 40) := by simpa using hi
      have hib : |i.val| < 1200 * 2 ^ 32 + 1 := by
        rw [hi']
        apply tdiv_abs_lt (by norm_num)
        nlinarith
      rw [abs_lt] at hib
      step as ⟨v, hv⟩
      exact ⟨fun _ => ⟨v, rfl, by rw [hv, hi', hs']⟩, fun h => by omega⟩
termination_by 88 - k.val
decreasing_by omega

@[step]
theorem drop_spec (r : Array U64 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (n : Usize) (hd : InRange d) :
    raise.drop r d done n ⦃ o =>
      (giveSum r done n.val ≤ 2 ^ 40 → ∃ v : I64, o = some v ∧ v.val = (dropSum r d done n.val).tdiv (2 ^ 40)) ∧
      (2 ^ 40 < giveSum r done n.val → o = none) ⦄ := by
  unfold raise.drop
  exact drop_loop_spec r d done n 0#i128 0#u64 0#usize hd (by simp) (by simp) (by simp) (by simp) (by simp)

/-- `cap`, exactly. -/
theorem cap_exact (v c : I64) (hc : 0 ≤ c.val) : raise.cap v c ⦃ (r : I64) => r.val = max (-c.val) (min c.val v.val) ⦄ := by
  unfold raise.cap
  split
  · rename_i h; have : c.val < v.val := by scalar_tac
    simp only [WP.spec_ok]; omega
  · rename_i h; have : v.val ≤ c.val := by scalar_tac
    step as ⟨i, hi⟩
    split
    · rename_i h2; have : v.val < -c.val := by scalar_tac
      simp only [WP.spec_ok]; omega
    · rename_i h2; have : -c.val ≤ v.val := by scalar_tac
      simp only [WP.spec_ok]; omega

/-- Row n of the bridge table. -/
def row (r : Array (Array U64 88#usize) 88#usize) (n : ℕ) : Array U64 88#usize := r.val[n]!

/-- What the raise adds at key n: minus the drop, held between minus and plus the cap. Every other promise follows from this. -/
def bridgeAt (r : Array (Array U64 88#usize) 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (c : ℤ) (n : ℕ) : ℤ :=
  max (-c) (min c (-(dropSum (row r n) d done n).tdiv (2 ^ 40)))

/-- What is promised about the amount v added at key n, for a cap c. -/
structure BridgeOk (r : Array (Array U64 88#usize) 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (c : ℤ) (n : ℕ)
    (v : ℤ) : Prop where
  /-- Never past the cap. -/
  capped : |v| ≤ c
  /-- Under the cap it is the model's own number: minus the sum, over the keys that count, of how the bridge gives times how far the
  key is from its target, to within one unit of 2^-32 cent. -/
  model : |v| < c → |(v : ℝ) + ∑ k ∈ Finset.range 88, ((giveN (row r n) done n k : ℝ) / 2 ^ 40) * ent d k| < 1
  /-- A piano that is flat, or at pitch, wherever it counts is never told lower. -/
  up : (∀ k < 88, Counts done n k → ent d k ≤ 0) → 0 ≤ v
  /-- And a sharp one is never told higher. -/
  down : (∀ k < 88, Counts done n k → 0 ≤ ent d k) → v ≤ 0
  /-- Never more than the worst reading that counts. -/
  small : ∀ D, 0 ≤ D → (∀ k < 88, Counts done n k → |ent d k| ≤ D) → |v| ≤ D

theorem bridgeAt_ok {r : Array (Array U64 88#usize) 88#usize} {d : Array I64 88#usize} {done : Array Bool 88#usize} {c : ℤ} {n : ℕ}
    (hc : 0 ≤ c) (hg : giveSum (row r n) done n ≤ 2 ^ 40) : BridgeOk r d done c n (bridgeAt r d done c n) := by
  have hz : ∀ k, ¬ Counts done n k → giveN (row r n) done n k = 0 := fun k h => giveN_zero h
  have h0 : ∀ k, 0 ≤ giveN (row r n) done n k := giveN_nonneg _ _ _
  have key : ∀ D, 0 ≤ D → (∀ k < 88, Counts done n k → |ent d k| ≤ D) → |(dropSum (row r n) d done n).tdiv (2 ^ 40)| ≤ D := by
    intro D hD h
    have h1 : |dropSum (row r n) d done n| ≤ 2 ^ 40 * D := by
      unfold dropSum
      calc _ ≤ ∑ k ∈ Finset.range 88, |giveN (row r n) done n k * ent d k| := Finset.abs_sum_le_sum_abs _ _
        _ ≤ ∑ k ∈ Finset.range 88, giveN (row r n) done n k * D := by
          apply Finset.sum_le_sum; intro k hk
          rw [abs_mul, abs_of_nonneg (h0 k)]
          by_cases hh : Counts done n k
          · exact mul_le_mul_of_nonneg_left (h k (Finset.mem_range.mp hk) hh) (h0 k)
          · rw [hz k hh]; simp
        _ = giveSum (row r n) done n * D := by unfold giveSum; rw [Finset.sum_mul]
        _ ≤ _ := mul_le_mul_of_nonneg_right hg hD
    have := tdiv_abs_mul_le (dropSum (row r n) d done n) (d := 2 ^ 40) (by norm_num)
    norm_num at *; omega
  unfold bridgeAt
  refine ⟨?_, ?_, ?_, ?_, ?_⟩
  · rw [abs_le]; omega
  · intro h
    have e : max (-c) (min c (-(dropSum (row r n) d done n).tdiv (2 ^ 40))) = -(dropSum (row r n) d done n).tdiv (2 ^ 40) := by
      rw [abs_lt] at h; omega
    rw [e]
    have t := tdiv_real (dropSum (row r n) d done n) (d := 2 ^ 40) (by norm_num)
    have e2 : ∑ k ∈ Finset.range 88, ((giveN (row r n) done n k : ℝ) / 2 ^ 40) * ent d k = (dropSum (row r n) d done n : ℝ) / ((2 ^ 40 : ℤ) : ℝ) := by
      unfold dropSum; push_cast; rw [Finset.sum_div]
      exact Finset.sum_congr rfl fun k _ => by ring
    rw [e2, abs_sub_comm] at *
    push_cast at *
    rw [show ∀ a b : ℝ, -a + b = b - a by intros; ring]; exact t
  · intro h
    have : dropSum (row r n) d done n ≤ 0 := by
      apply Finset.sum_nonpos; intro k hk
      by_cases hh : Counts done n k
      · exact mul_nonpos_of_nonneg_of_nonpos (h0 k) (h k (Finset.mem_range.mp hk) hh)
      · rw [hz k hh]; simp
    have := tdiv_nonpos' (d := 2 ^ 40) (by norm_num) this
    omega
  · intro h
    have : 0 ≤ dropSum (row r n) d done n := by
      apply Finset.sum_nonneg; intro k hk
      by_cases hh : Counts done n k
      · exact mul_nonneg (h0 k) (h k (Finset.mem_range.mp hk) hh)
      · rw [hz k hh]; simp
    have := tdiv_nonneg' (d := 2 ^ 40) (by norm_num) this
    omega
  · intro D hD h
    have := key D hD h
    rw [abs_le] at *; omega

theorem bridge_loop_spec (r : Array (Array U64 88#usize) 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (mb : Usize)
    (cw cp : I64) (o : Array I64 88#usize) (n : Usize) (hd : InRange d) (h1 : 0 ≤ cw.val) (h2 : 0 ≤ cp.val) (hn : n.val ≤ 88)
    (ho : ∀ m < n.val, giveSum (row r m) done m ≤ 2 ^ 40 ∧ ent o m = bridgeAt r d done (capAt mb.val cw.val cp.val m) m) :
    raise.bridge_loop r d done mb cw cp o n ⦃ z =>
      ((∀ m < 88, giveSum (row r m) done m ≤ 2 ^ 40) → ∃ y, z = some y ∧
        ∀ m < 88, ent y m = bridgeAt r d done (capAt mb.val cw.val cp.val m) m) ∧
      (∀ m < 88, 2 ^ 40 < giveSum (row r m) done m → z = none) ⦄ := by
  unfold raise.bridge_loop
  have hK := KEYS_val
  have hl : r.val.length = 88 := by simp
  split
  · rename_i hlt
    have hlt' : n.val < 88 := by scalar_tac
    step as ⟨a, ha⟩
    have ha' : a = row r n.val := ha.trans (get_eq (by omega)).symm
    step as ⟨q, q1, q2⟩
    rw [ha'] at q1 q2
    by_cases hg : giveSum (row r n.val) done n.val ≤ 2 ^ 40
    · obtain ⟨v, rfl, hv⟩ := q1 hg
      simp only
      have hvb : |v.val| ≤ 1200 * 2 ^ 32 := by
        have := (bridgeAt_ok (r := r) (d := d) (c := 2 ^ 60) (by norm_num) hg).small (1200 * 2 ^ 32) (by norm_num) (fun k hk _ => hd k hk)
        have q3 := tdiv_abs_mul_le (dropSum (row r n.val) d done n.val) (d := 2 ^ 40) (by norm_num)
        unfold bridgeAt at this
        rw [← hv] at this
        have q5 := v.hBounds
        rw [abs_le] at *
        norm_num at *; omega
      rw [abs_le] at hvb
      step as ⟨i, hi⟩
      step as ⟨c, hc⟩
      have hc0 : 0 ≤ c.val := by rw [hc]; unfold capAt; split <;> assumption
      apply WP.spec_bind (cap_exact i c hc0)
      intro e he
      step as ⟨a1, ha1⟩
      step as ⟨n1, hn1⟩
      have hn1' : n1.val = n.val + 1 := hn1
      apply bridge_loop_spec r d done mb cw cp a1 n1 hd h1 h2 (by omega)
      intro m hm
      rw [set_ent' ha1 hlt']
      by_cases h : m = n.val
      · rw [ite_eq_left h, h]
        refine ⟨hg, ?_⟩
        unfold bridgeAt; rw [he, hi, hc, hv]
      · rw [ite_eq_right h]; exact ho m (by omega)
    · rw [q2 (by omega)]
      simp only [WP.spec_ok]
      exact ⟨fun h => absurd (h n.val hlt') hg, fun _ _ _ => trivial⟩
  · rename_i hge
    have he : n.val = 88 := by scalar_tac
    simp only [WP.spec_ok]
    refine ⟨fun _ => ⟨o, rfl, fun m hm => (ho m (by omega)).2⟩, fun m hm h => ?_⟩
    have := (ho m (by omega)).1; omega
termination_by 88 - n.val
decreasing_by omega

/-- **The bridge model's pitch raise**, whatever the table, the readings, the keys done, the break and the caps. It refuses, or every key
gets what `BridgeOk` says. It does not refuse when the readings and caps are within 1200 cents and no key's drops add up to more than the
raise itself. -/
theorem bridge_spec (r : Array (Array U64 88#usize) 88#usize) (d : Array I64 88#usize) (done : Array Bool 88#usize) (mb : Usize) (cw cp : I64) :
    raise.bridge r d done mb cw cp ⦃ z =>
      (z = none ∨ ∃ o, z = some o ∧ ∀ n < 88, ent o n = bridgeAt r d done (capAt mb.val cw.val cp.val n) n ∧
        BridgeOk r d done (capAt mb.val cw.val cp.val n) n (ent o n)) ∧
      (InRange d → 0 ≤ cw.val → cw.val ≤ 1200 * 2 ^ 32 → 0 ≤ cp.val → cp.val ≤ 1200 * 2 ^ 32 →
        (∀ n < 88, giveSum (row r n) done n ≤ 2 ^ 40) → z ≠ none) ⦄ := by
  unfold raise.bridge
  have hM := MAX_OFF_val
  split
  · rename_i g; simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun _ h => by have : cw.val < 0 := by scalar_tac
                                         omega⟩
  split
  · rename_i g; simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun _ _ _ h => by have : cp.val < 0 := by scalar_tac
                                             omega⟩
  split
  · rename_i g; simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun _ _ h => by have : raise.MAX_OFF.val < cw.val := by scalar_tac
                                           omega⟩
  split
  · rename_i g; simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun _ _ _ _ h => by have : raise.MAX_OFF.val < cp.val := by scalar_tac
                                               omega⟩
  rename_i g1 g2 g3 g4
  have g1' : 0 ≤ cw.val := by scalar_tac
  have g2' : 0 ≤ cp.val := by scalar_tac
  step as ⟨ok1, hok⟩
  split
  · rename_i g
    have hd := hok.mp g
    apply WP.spec_mono (bridge_loop_spec r d done mb cw cp (Array.repeat 88#usize 0#i64) 0#usize hd g1' g2' (by simp) (by simp))
    intro z ⟨z1, z2⟩
    by_cases h : ∀ m < 88, giveSum (row r m) done m ≤ 2 ^ 40
    · obtain ⟨y, rfl, hy⟩ := z1 h
      refine ⟨Or.inr ⟨y, rfl, fun n hn => ⟨hy n hn, ?_⟩⟩, by simp⟩
      rw [hy n hn]
      exact bridgeAt_ok (by unfold capAt; split <;> assumption) (h n hn)
    · refine ⟨Or.inl ?_, fun _ _ _ _ _ h' => absurd h' h⟩
      push Not at h
      obtain ⟨m, hm, h⟩ := h
      exact z2 m hm h
  · rename_i g
    simp only [WP.spec_ok]
    exact ⟨Or.inl trivial, fun h => absurd (hok.mpr h) g⟩

/-- On a piano at pitch the bridge model adds nothing. -/
theorem bridge_at_pitch {r : Array (Array U64 88#usize) 88#usize} {d : Array I64 88#usize} {done : Array Bool 88#usize} {c v : ℤ} {n : ℕ}
    (h : BridgeOk r d done c n v) (h0 : ∀ k < 88, Counts done n k → ent d k = 0) : v = 0 := by
  have := h.small 0 le_rfl (fun k hk hc => by rw [h0 k hk hc]; simp)
  exact abs_nonpos_iff.mp this

/-- **Keys that are done don't count.** Whatever the readings of tuned keys are changed to, key n gets the same amount, as long as its own
reading and those of the keys still to be tuned stay. -/
theorem bridge_done {r : Array (Array U64 88#usize) 88#usize} {d d' : Array I64 88#usize} {done : Array Bool 88#usize} (c : ℤ) {n : ℕ}
    (h : ∀ k < 88, Counts done n k → ent d k = ent d' k) : bridgeAt r d done c n = bridgeAt r d' done c n := by
  have e : dropSum (row r n) d done n = dropSum (row r n) d' done n := by
    unfold dropSum
    refine Finset.sum_congr rfl fun k hk => ?_
    by_cases hh : Counts done n k
    · rw [h k (Finset.mem_range.mp hk) hh]
    · rw [giveN_zero hh]; simp
  unfold bridgeAt; rw [e]

end

end Tuning
