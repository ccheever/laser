import SClean.Unwritten

/-!
[inferred] A retained load may have a dead result. Fresh shared names require
an actual memory equality only when the target result is demanded; the source
side chooses the fresh name's value and always has a valid interpretation.
-- @ref LLP 0002.003#34-producers — omit dead load values without assuming equality of all private memory.
-/
namespace SClean.LoadDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load (before after : Nat → Prop) (values : Nat → Term) (environment : Environment) (index : Nat)
    (stable : Stability.Values index values) (frame : Addr) (state : Arm64.State)
    (holds : Represents before values environment frame state) (size : Arm64.Size) (destination base : Fin 31)
    (offset : Addr) (scalar : size ≠ .q) (new : Environment)
    (carried : ∀ q, after q → q ≠ destination.val → before q)
    (read : after destination.val → new ⟨2,index,0⟩ = LoadInterpretation.value state size base offset) :
    Represents after (Symbolic.update values destination.val (Symbolic.atom 2 index 0))
      (extend environment index new) frame
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) state) := by
  intro q member allowed
  rw [LoadInterpretation.view frame state size destination base offset scalar]
  unfold Symbolic.update
  by_cases hit : q = destination.val
  · subst q
    simp only [↓reduceIte]
    exact (new_eval environment index new 2 0 (by decide)).trans (read member)
  · simp only [hit,↓reduceIte,old_eval environment index new (values q) (stable q)]
    exact holds q (carried q member hit) allowed

theorem paired (sourceBefore sourceAfter targetBefore targetAfter : Nat → Prop)
    (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stableSource : Stability.Values index values.source) (stableTarget : Stability.Values index values.target)
    (frame : Addr) (source target : Arm64.State)
    (left : Represents sourceBefore values.source environment frame source)
    (right : Represents targetBefore values.target environment frame target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (sourceCarry : ∀ q, sourceAfter q → q ≠ destination.val → sourceBefore q)
    (targetCarry : ∀ q, targetAfter q → q ≠ destination.val → targetBefore q)
    (equal : targetAfter destination.val → LoadInterpretation.value source size base offset = LoadInterpretation.value target size base offset) :
    ∃ nextEnvironment,
      Represents sourceAfter (Symbolic.update values.source destination.val (Symbolic.atom 2 index 0)) nextEnvironment frame
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) ∧
      Represents targetAfter (Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)) nextEnvironment frame
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  exact ⟨extend environment index new,
    load sourceBefore sourceAfter values.source environment index stableSource frame source left size destination base offset scalar new sourceCarry (fun _ => rfl),
    load targetBefore targetAfter values.target environment index stableTarget frame target right size destination base offset scalar new targetCarry equal⟩

#print axioms load
#print axioms paired
end SClean.LoadDemand
