import Tuning.Use

/-! # Tuning orders -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-- "Tenor up, then bass down": in range, and no key twice, so all 88 are tuned; every plain string before any wound one. -/
theorem tenor_spec (i mb : Usize) (hi : i.val < 88) (hm : 1 ≤ mb.val ∧ mb.val ≤ 88) :
    order.tenor i mb ⦃ (k : Usize) => k.val = (if i.val < 89 - mb.val then mb.val + i.val else 88 - i.val) ⦄ := by
  unfold order.tenor
  step as ⟨i1, h1, h2⟩
  split
  · rename_i h; have : i.val < 89 - mb.val := by scalar_tac
    step as ⟨k, hk⟩; simp [this, hk]
  · rename_i h; have : ¬ i.val < 89 - mb.val := by scalar_tac
    step as ⟨k, hk, hk'⟩; simp only [this, ↓reduceIte]; omega

def tenorKey (mb i : ℕ) : ℕ := if i < 89 - mb then mb + i else 88 - i

theorem tenor_perm (mb : ℕ) (hm : 1 ≤ mb ∧ mb ≤ 88) :
    (∀ i < 88, 1 ≤ tenorKey mb i ∧ tenorKey mb i ≤ 88) ∧
    (∀ i < 88, ∀ j < 88, tenorKey mb i = tenorKey mb j → i = j) ∧
    (∀ i < 88, ∀ j < 88, mb ≤ tenorKey mb i → tenorKey mb j < mb → i < j) := by
  unfold tenorKey
  refine ⟨?_, ?_, ?_⟩
  · intro i hi; split <;> omega
  · intro i hi j hj; split <;> split <;> omega
  · intro i hi j hj; split <;> split <;> omega

def nums (a : Array U8 88#usize) : List ℕ := a.val.map (·.val)

/-- A usable order: each of the 88 keys once, starting at A4, and each later key tuned from one that is already tuned. -/
def GoodOrder (keys src : List ℕ) : Prop :=
  keys.length = 88 ∧ (∀ k, 1 ≤ k → k ≤ 88 → k ∈ keys) ∧ keys[0]! = 49 ∧ ∀ i < 88, 1 ≤ i → src[i]! ∈ keys.take i

def goodB (keys src : List ℕ) : Bool :=
  keys.length == 88 && (List.range 89).all (fun k => k == 0 || keys.contains k) && keys[0]! == 49 &&
    (List.range 88).all (fun i => i == 0 || (keys.take i).contains src[i]!)

theorem good_iff (keys src : List ℕ) : goodB keys src = true ↔ GoodOrder keys src := by
  unfold goodB GoodOrder
  simp only [Bool.and_eq_true, beq_iff_eq, List.all_eq_true, List.mem_range, Bool.or_eq_true, List.contains_iff_mem]
  constructor
  · rintro ⟨⟨⟨h1, h2⟩, h3⟩, h4⟩
    exact ⟨h1, fun k a b => (h2 k (by omega)).resolve_left (by omega), h3, fun i a b => (h4 i a).resolve_left (by omega)⟩
  · rintro ⟨h1, h2, h3, h4⟩
    refine ⟨⟨⟨h1, fun k a => ?_⟩, h3⟩, fun i a => ?_⟩
    · by_cases h : k = 0
      · exact Or.inl h
      · exact Or.inr (h2 k (by omega) (by omega))
    · by_cases h : i = 0
      · exact Or.inl h
      · exact Or.inr (h4 i a (by omega))

theorem sanderson_good : GoodOrder (nums tables.SANDERSON_KEYS) (nums tables.SANDERSON_FROM) := by
  rw [← good_iff]; simp only [global_simps, nums]; decide +kernel
theorem cerisano_good : GoodOrder (nums tables.CERISANO_KEYS) (nums tables.CERISANO_FROM) := by
  rw [← good_iff]; simp only [global_simps, nums]; decide +kernel
theorem roeder_good : GoodOrder (nums tables.ROEDER_KEYS) (nums tables.ROEDER_FROM) := by
  rw [← good_iff]; simp only [global_simps, nums]; decide +kernel

/-- Row c of the listening checks. -/
def check (c : ℕ) : List ℕ := (tables.CHECKS.val[c]!).val.map (·.val)
def orderKeys : ℕ → List ℕ
  | 0 => nums tables.SANDERSON_KEYS
  | 1 => nums tables.CERISANO_KEYS
  | _ => nums tables.ROEDER_KEYS

/-- Every listening check only ever uses keys that are tuned by then (0 marks an interval that isn't there). -/
theorem checks_good : ∀ c < 44, ∀ j ∈ [2, 3, 6, 7, 10, 11],
    (check c)[j]! = 0 ∨ (check c)[j]! ∈ (orderKeys (check c)[0]!).take ((check c)[1]! + 1) := by
  simp only [check, orderKeys, global_simps, nums]; decide +kernel

/-- The prototype's version of the first order asks for D4, D#4 and E4 as octaves from D3, D#3 and E3, which are not tuned yet. -/
theorem prototype_order_wrong :
    ¬ GoodOrder (nums tables.SANDERSON_KEYS) (((nums tables.SANDERSON_FROM).set 13 30).set 14 31 |>.set 15 32) := by
  rw [← good_iff]; simp only [global_simps, nums]; decide +kernel

end

end Tuning
