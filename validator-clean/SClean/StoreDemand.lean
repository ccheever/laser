import SClean.LoadDemand

/-!
[inferred] Aliasing stores reset private names. A shared fresh name needs
post-store word equality only where the target actually demands that word.
Dead words keep separate side names and create no proof obligation.
-- @ref LLP 0002.003#34-producers — interpret conservative store resets under two-sided demand.
-/
namespace SClean.StoreDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem represents (before after : Nat → Prop) (values : Nat → Term) (oldEnvironment : Environment)
    (index : Nat) (shared : List Nat) (frame : Addr) (source target : Arm64.State)
    (side : Bool) (state next : Arm64.State)
    (stable : Stability.Values index values) (holds : Represents before values oldEnvironment frame state)
    (carried : ∀ q, after q → q < 100000 → before q)
    (small : ∀ q, q < 100000 → Interpretation.view frame next q = Interpretation.view frame state q)
    (post : ∀ q, after q → valid q = true → 100000 ≤ q →
      Interpretation.view frame next q = if side then Interpretation.view frame target q else Interpretation.view frame source q)
    (equal : side = true → ∀ q ∈ shared, after q → valid q = true → 100000 ≤ q →
      Interpretation.view frame source q = Interpretation.view frame target q) :
    Represents after (StoreInterpretation.reset side index shared values)
      (extend oldEnvironment index (StoreInterpretation.environment frame source target)) frame next := by
  intro q member allowed
  unfold StoreInterpretation.reset
  by_cases privateWord : 100000 ≤ q
  · rw [if_pos privateWord,post q member allowed privateWord]
    by_cases needed : q ∈ shared
    · rw [if_pos needed,new_eval oldEnvironment index (StoreInterpretation.environment frame source target) 5 q (by decide)]
      change Interpretation.view frame source q = _
      cases side with
      | false => rfl
      | true => exact equal rfl q needed member allowed privateWord
    · rw [if_neg needed]
      cases side with
      | false =>
        simp only [Bool.false_eq_true,↓reduceIte]
        rw [new_eval oldEnvironment index (StoreInterpretation.environment frame source target) 7 q (by decide)]
        rfl
      | true =>
        simp only [↓reduceIte]
        rw [new_eval oldEnvironment index (StoreInterpretation.environment frame source target) 6 q (by decide)]
        rfl
  · rw [if_neg privateWord,old_eval oldEnvironment index (StoreInterpretation.environment frame source target) (values q) (stable q),small q (by omega)]
    exact holds q (carried q member (by omega)) allowed

#print axioms represents
end SClean.StoreDemand
