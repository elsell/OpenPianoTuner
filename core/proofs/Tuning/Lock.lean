import Tuning.Width

/-! # Locked targets
A lock keeps the finished numbers of all eight curves. These theorems say that nothing done afterwards, short of unlocking, can move a
locked target, whichever curve is in use. -/

open Aeneas Aeneas.Std Result
open openpianotuner_math

set_option maxRecDepth 8000

namespace Tuning

noncomputable section

attribute [-step] UScalar.cast.step_spec UScalar.hcast.step_spec IScalar.cast.step_spec IScalar.hcast.step_spec

/-- What can happen to a piano while it is being tuned, short of unlocking it. -/
inductive Event
  /-- New readings, and every curve worked out again from them, by whatever means. -/
  | measured (p : targets.Plan)
  /-- Another curve is picked. -/
  | curve (id : Usize)
  /-- Another temperament is picked. -/
  | temperament (id : Usize)
  /-- The lock is pressed again. -/
  | lock

def after (s : targets.Targets) : Event → Result targets.Targets
  | .measured p => targets.Targets.measure s p
  | .curve id => targets.Targets.set_curve s id
  | .temperament id => targets.Targets.set_temperament s id
  | .lock => targets.Targets.lock s

def afterAll (s : targets.Targets) : List Event → Result targets.Targets
  | [] => ok s
  | e :: es => do let s' ← after s e; afterAll s' es

/-- What the app shows once curve c and temperament t are picked: the 88 targets, and the inharmonicity strings are read with. -/
def shown (s : targets.Targets) (c t : Usize) : Result (Option (Array I64 88#usize) × Array U64 88#usize) := do
  let s1 ← targets.Targets.set_curve s c
  let s2 ← targets.Targets.set_temperament s1 t
  let x ← targets.Targets.cents s2
  let b ← targets.Targets.stiffness s2
  ok (x, b)

theorem lock_eq (s : targets.Targets) : ∃ l, targets.Targets.lock s = ok l ∧ l.locked = true ∧
    l.kept = (if s.locked then s.kept else s.live) ∧ l.curve = s.curve ∧ l.temperament = s.temperament := by
  unfold targets.Targets.lock
  by_cases h : s.locked = true
  · exact ⟨s, by simp [h], h, by simp [h], rfl, rfl⟩
  · exact ⟨{ s with locked := true, kept := s.live }, by simp [h], rfl, by simp [h], rfl, rfl⟩

/-- Nothing in a list of events touches a lock or what it keeps, and none of it can fail. -/
theorem afterAll_locked (es : List Event) (l : targets.Targets) (hl : l.locked = true) :
    ∃ s', afterAll l es = ok s' ∧ s'.locked = true ∧ s'.kept = l.kept := by
  induction es generalizing l with
  | nil => exact ⟨l, rfl, hl, rfl⟩
  | cons e es ih =>
    cases e with
    | measured p =>
      have e : afterAll l (.measured p :: es) = afterAll { l with live := p } es := by
        simp [afterAll, after, targets.Targets.measure]
      rw [e]; exact ih { l with live := p } hl
    | curve c =>
      have e : afterAll l (.curve c :: es) = afterAll { l with curve := c } es := by
        simp [afterAll, after, targets.Targets.set_curve]
      rw [e]; exact ih { l with curve := c } hl
    | temperament t =>
      have e : afterAll l (.temperament t :: es) = afterAll { l with temperament := t } es := by
        simp [afterAll, after, targets.Targets.set_temperament]
      rw [e]; exact ih { l with temperament := t } hl
    | lock =>
      have e : afterAll l (.lock :: es) = afterAll l es := by simp [afterAll, after, targets.Targets.lock, hl]
      rw [e]; exact ih l hl

/-- **A lock holds, for every curve.** Lock, then let any readings, any recalculated curves, any switches of curve or temperament and
any further presses of the lock happen in any order: picking curve c and temperament t gives exactly the targets, and the same
inharmonicity to read strings with, that picking them gave when the lock was set. -/
theorem locked_targets_fixed (s : targets.Targets) (es : List Event) (c t : Usize) :
    (do let l ← targets.Targets.lock s
        let s' ← afterAll l es
        shown s' c t) =
    (do let l ← targets.Targets.lock s
        shown l c t) := by
  obtain ⟨l, e, h1, _, _, _⟩ := lock_eq s
  obtain ⟨s', e', h2, h3⟩ := afterAll_locked es l h1
  simp only [e, e', bind_tc_ok]
  simp [shown, targets.Targets.set_curve, targets.Targets.set_temperament, targets.Targets.cents, targets.Targets.stiffness, h1, h2, h3]

/-- Pressing the lock does not itself change anything that is shown. -/
theorem lock_keeps_now (s : targets.Targets) :
    (do let l ← targets.Targets.lock s; targets.Targets.cents l) = targets.Targets.cents s ∧
    (do let l ← targets.Targets.lock s; targets.Targets.stiffness l) = targets.Targets.stiffness s := by
  obtain ⟨l, e, h1, h2, h3, h4⟩ := lock_eq s
  simp only [e]
  unfold targets.Targets.cents targets.Targets.stiffness
  by_cases h : s.locked = true <;> simp [h, h1, h2, h3, h4]

/-- The curve in force: the kept one on a locked piano, else the live one. -/
def inForce (s : targets.Targets) : Option (Array I64 88#usize) :=
  ((if s.locked then s.kept else s.live).curves.val)[s.curve.val]!

/-- The targets themselves: the curve in force, every key moved by the temperament's offset for its note name and by nothing else. None
only if there is no such curve or it leaves a key more than 1200 cents from equal temperament. -/
theorem targets_spec (s : targets.Targets) :
    targets.Targets.cents s ⦃ r =>
      (∀ x, s.curve.val < 8 → inForce s = some x → InRange x → ∃ y, r = some y ∧
        (s.temperament.val < 12 → ∀ n < 88, ent y n = ent x n + tempU (tempH s.temperament.val (n % 12))) ∧
        (12 ≤ s.temperament.val → y = x)) ∧
      ((8 ≤ s.curve.val ∨ inForce s = none ∨ ∃ x, inForce s = some x ∧ ¬ InRange x) → r = none) ⦄ := by
  unfold targets.Targets.cents
  have hC : targets.CURVES.val = 8 := by simp [global_simps]
  split
  · rename_i h
    have h' : 8 ≤ s.curve.val := by scalar_tac
    simp only [WP.spec_ok]
    exact ⟨fun x h1 => by omega, fun _ => trivial⟩
  · rename_i h
    have h' : s.curve.val < 8 := by scalar_tac
    apply WP.spec_bind (Pₘ := fun r => r = inForce s)
    · have l1 : s.kept.curves.val.length = 8 := by simp
      have l2 : s.live.curves.val.length = 8 := by simp
      unfold inForce
      split
      · rename_i g
        step as ⟨x, hx⟩
        exact hx.trans (get_eq (by omega)).symm
      · rename_i g
        step as ⟨x, hx⟩
        exact hx.trans (get_eq (by omega)).symm
    · intro r hr
      cases hf : inForce s with
      | none =>
        rw [hr, hf]
        simp only [WP.spec_ok]
        exact ⟨fun x _ h => by simp at h, fun _ => trivial⟩
      | some x =>
        rw [hr, hf]
        simp only
        step as ⟨ok1, hok⟩
        split
        · rename_i g
          have hx := hok.mp g
          step as ⟨y, h1, h2⟩
          · exact hx.wide
          · refine ⟨fun x' _ e _ => ?_, fun g => ?_⟩
            · cases e; exact ⟨y, rfl, h1, h2⟩
            · rcases g with g | g | ⟨x', g, g'⟩
              · omega
              · simp at g
              · cases g; exact absurd hx g'
        · rename_i g
          simp only [WP.spec_ok]
          exact ⟨fun x' _ e h => by cases e; exact absurd (hok.mpr h) g, fun _ => trivial⟩

end

end Tuning
