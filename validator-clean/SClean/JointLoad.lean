import SClean.LoadDemand
import SClean.JointValues
import SClean.UnknownDemand

/-!
[inferred] A retained unknown load chooses one fresh value name. Only a live
target result needs a real read-equality proof. A deleted target load creates
no target access, but source semantics and old valuation stability still hold.
The read equality must come from actual memory/scope facts, not the checker.
-- @ref LLP 0002.003#34-producers — interpret retained and deleted loads under independent source/target liveness.
-/
namespace SClean.JointLoad
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem retained (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stable : StepStability.Pair index values) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (reads : destination.val ∈ targetRow.out → LoadInterpretation.value source size base offset = LoadInterpretation.value target size base offset) :
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)⟩
      nextEnvironment frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source)
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load targetRow size destination base offset nonframe ordinary targetEffects
  apply LoadDemand.paired (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
    (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33) values environment index stable.1 stable.2 frame source target related.1 related.2
    size destination base offset scalar
  · intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  · intro q member different
    exact member.elim (fun present => Or.inl (targetNeeds.2.1 q present different)) Or.inr
  · intro member
    exact reads (member.resolve_right (by have := destination.isLt; omega))

theorem deleted (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment) (index : Nat) (stable : StepStability.Pair index values)
    (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow none = true) :
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),values.target⟩ nextEnvironment frame
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) target := by
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetCarry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow targetDemand).2
  refine ⟨Interpretation.extend environment index new,?_,?_⟩
  · apply LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 frame source related.1 size destination base offset scalar new ?_ (fun _ => rfl)
    intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  · apply LoadInterpretation.preserve (fun q => q ∈ targetRow.out ∨ q = 33) values.target environment index stable.2 frame target ?_ new
    intro q member allowed
    exact related.2 q (member.elim (fun present => Or.inl (targetCarry q present)) Or.inr) allowed

#print axioms retained
#print axioms deleted
end SClean.JointLoad
