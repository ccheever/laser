import SClean.OrdinaryInterpretation

/-!
[inferred] Direct copies and pure instructions preserve block-local freshness.
No load result is justified merely by assigning it a fresh symbolic name.
-- @ref LLP 0002.003#34-producers — retain valuation independence between successive memory events.
-/
namespace SClean.OrdinaryStability
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem update (index : Nat) (values : Nat → Term) (stable : Stability.Values index values)
    (location : Nat) (term : Term) (new : Stable index term) : Stability.Values index (Symbolic.update values location term) := by
  intro q
  unfold Symbolic.update
  split
  · exact new
  · exact stable q

theorem ordinary (index : Nat) (instruction : Instr) (values next : Nat → Term)
    (stable : Stability.Values index values) (checked : Symbolic.ordinary instruction values = some next) :
    Stability.Values index next := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · cases load <;> cases checked
      all_goals exact update index values stable _ _ (stable _)
    · contradiction
  · exact Stability.executeScalar index instruction values next stable checked

theorem optional (index : Nat) (instruction : Option Instr) (values next : Nat → Term)
    (stable : Stability.Values index values) (checked : Symbolic.optional instruction values = some next) :
    Stability.Values index next := by
  cases instruction with
  | none => cases checked; exact stable
  | some instruction => exact ordinary index instruction values next stable checked

theorem later (early later : Nat) (ordered : early ≤ later) (values : Nat → Term)
    (stable : Stability.Values early values) : Stability.Values later values :=
  fun q => stable_mono early later ordered (values q) (stable q)

theorem fresh (index kind location : Nat) (dynamic : kind ∉ [0,1,3,4]) :
    Stable (index+1) (Symbolic.atom kind index location) := by
  apply input_stable
  exact Or.inr (Nat.lt_succ_self index)

#print axioms ordinary
#print axioms optional
end SClean.OrdinaryStability
