import SClean.AdrDemand
import SClean.PoolValues

/-!
[inferred] Canonical pool ADRs retain different source and target base names.
Both are interpreted at their actual PC-relative addresses while other live
outputs and SP are carried through the checked demand rows.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret actual relocated pool creation without raw pointer equality.
-/
namespace SClean.JointADR
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem interpret (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment)
    (frame sourcePool targetPool : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (bases : PoolValues.Bases environment sourcePool targetPool) (destination : Fin 31) (sourceOffset targetOffset : Addr)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.adr false (Recipe.reg destination) sourceOffset))
    (targetEffects : DemandSound.CheckedEffects targetRow (.adr false (Recipe.reg destination) targetOffset))
    (sourceAddress : sourcePool = source.pc+sourceOffset) (targetAddress : targetPool = target.pc+targetOffset) :
    JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 3 0 0),Symbolic.update values.target destination.val (Symbolic.atom 4 0 0)⟩
      environment frame (Arm64.exec (.adr false (Recipe.reg destination) sourceOffset) source)
        (Arm64.exec (.adr false (Recipe.reg destination) targetOffset) target) := by
  constructor
  · apply PartialAssignment.adr (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment frame source destination sourceOffset (Symbolic.atom 3 0 0) related.1 ?_ (bases.source.trans sourceAddress)
    intro q member different
    exact member.elim (fun present => Or.inl (AdrDemand.carried sourceRow destination sourceOffset sourceEffects q present different)) Or.inr
  · apply PartialAssignment.adr (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment frame target destination targetOffset (Symbolic.atom 4 0 0) related.2 ?_ (bases.target.trans targetAddress)
    intro q member different
    exact member.elim (fun present => Or.inl (AdrDemand.carried targetRow destination targetOffset targetEffects q present different)) Or.inr

#print axioms interpret
end SClean.JointADR
