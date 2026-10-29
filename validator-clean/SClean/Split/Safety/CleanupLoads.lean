import SClean.JointLoad
import SClean.PoolValues

/-!
[inferred] Fresh load valuations preserve the two canonical pool meanings.
These local variants expose that fact alongside the existing live-demand rule.
-- @ref LLP 0002.003#34-producers — keep relocated pool names through actual load interpretation.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem cleanup_load_retained (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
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
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) ∧
      ∀ sourcePool targetPool, PoolValues.Bases environment sourcePool targetPool → PoolValues.Bases nextEnvironment sourcePool targetPool := by
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load targetRow size destination base offset nonframe ordinary targetEffects
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  refine ⟨extend environment index new,⟨?_,?_⟩,?_⟩
  · apply LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 frame source related.1 size destination base offset scalar new ?_ (fun _ => rfl)
    intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  · apply LoadDemand.load (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment index stable.2 frame target related.2 size destination base offset scalar new ?_ ?_
    · intro q member different
      exact member.elim (fun present => Or.inl (targetNeeds.2.1 q present different)) Or.inr
    · intro member
      exact reads (member.resolve_right (by have := destination.isLt; omega))
  · intro sourcePool targetPool bases
    exact PoolValues.extend environment sourcePool targetPool index new bases

theorem cleanup_load_deleted (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment) (index : Nat) (stable : StepStability.Pair index values)
    (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow none = true) :
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),values.target⟩ nextEnvironment frame
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) target ∧
      ∀ sourcePool targetPool, PoolValues.Bases environment sourcePool targetPool → PoolValues.Bases nextEnvironment sourcePool targetPool := by
  let new : Environment := fun _ => LoadInterpretation.value source size base offset
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetCarry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow targetDemand).2
  refine ⟨extend environment index new,⟨?_,?_⟩,?_⟩
  · apply LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 frame source related.1 size destination base offset scalar new ?_ (fun _ => rfl)
    intro q member different
    exact member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr
  · apply LoadInterpretation.preserve (fun q => q ∈ targetRow.out ∨ q = 33) values.target environment index stable.2 frame target ?_ new
    intro q member allowed
    exact related.2 q (member.elim (fun present => Or.inl (targetCarry q present)) Or.inr) allowed
  · intro sourcePool targetPool bases
    exact PoolValues.extend environment sourcePool targetPool index new bases

end SClean.Split.Safety
