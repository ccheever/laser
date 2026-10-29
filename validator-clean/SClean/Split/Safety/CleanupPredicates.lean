import SClean.Split.Safety.CleanupControlMembers

/-!
[inferred] Checked live flags and test operands give equal actual branch
predicates. The position map then transports the actual selected successor.
-- @ref LLP 0002.003#34-producers — derive branch selection from interpreted values before preserving target PCs.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Position.source Position.point

theorem cleanup_condition_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (condition : BitVec 4) (offset : Addr)
    (actual : Position.source node.index = .branchCond condition offset) (kept : Position.kept node.index = true)
    (targetRow : TargetDemand.Row) (nextDemand : List Nat) (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related node.row.live targetRow.live values environment run.a.frames source.machine target.machine)
    (demand : TargetDemand.rowCheck node.row nextDemand targetRow
      (some (.branchCond condition (Position.displacement node.index offset))) = true)
    (accepted : Symbolic.branchCheck node.index (.branchCond condition offset)
      (some (.branchCond condition (Position.displacement node.index offset))) values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.branchCond condition offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.branchCond condition offset) source)
        (Word.exec (.branchCond condition (Position.displacement node.index offset)) target) := by
  have sourceEffects := node.valid.checked
  rw [actual] at sourceEffects
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked node.row nextDemand targetRow _ demand
  have sourceNeeds := condition_input node.row condition offset sourceEffects
  have targetNeeds := condition_input (TargetEffects.row node.row targetRow effect) condition (Position.displacement node.index offset) targetEffects
  have names : Symbolic.same (values.source 32) (values.target 32) = true := accepted
  have flags := ControlSelection.flags node.row.live targetRow.live values environment run.a.frames source.machine target.machine related sourceNeeds targetNeeds names
  have mapped := cleanup_selected_pc run node.index nextIndex source.machine target.machine offset (Arm64.condition source.machine.flags condition)
    node.codeBound nextBound kept control.sourcePC control.targetPC nextPC
  have targetPC : (Word.exec (.branchCond condition (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change (if Arm64.condition target.machine.flags condition then target.machine.pc+Position.displacement node.index offset else target.machine.pc+4) = _
    rw [←flags]
    exact mapped
  have indices := cleanup_conditional_successor _ node.index nextIndex source.machine offset (Arm64.condition source.machine.flags condition)
    node.codeBound nextBound control.sourcePC nextPC
  have member := cleanup_same_context_member node (.branchCond condition offset) actual (.condition condition offset) (by intro equal; cases equal) nextIndex indices
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.branchCond condition offset)
    (some (.branchCond condition (Position.displacement node.index offset))) actual (.condition condition offset)
    (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .condition _ _)
    node.context nextIndex member nextPC targetPC⟩

theorem cleanup_test_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (nonzero : Bool) (register : Fin 31) (bit : Nat) (offset : Addr)
    (actual : Position.source node.index = .testBranch nonzero (Recipe.reg register) bit offset)
    (nonlink : register.val ≠ 30) (kept : Position.kept node.index = true)
    (targetRow : TargetDemand.Row) (nextDemand : List Nat) (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related node.row.live targetRow.live values environment run.a.frames source.machine target.machine)
    (demand : TargetDemand.rowCheck node.row nextDemand targetRow
      (some (.testBranch nonzero (Recipe.reg register) bit (Position.displacement node.index offset))) = true)
    (accepted : Symbolic.branchCheck node.index (.testBranch nonzero (Recipe.reg register) bit offset)
      (some (.testBranch nonzero (Recipe.reg register) bit (Position.displacement node.index offset))) values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.testBranch nonzero (Recipe.reg register) bit offset) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.testBranch nonzero (Recipe.reg register) bit offset) source)
        (Word.exec (.testBranch nonzero (Recipe.reg register) bit (Position.displacement node.index offset)) target) := by
  have sourceEffects := node.valid.checked
  rw [actual] at sourceEffects
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked node.row nextDemand targetRow _ demand
  have sourceNeeds := test_input node.row nonzero register bit offset nonlink sourceEffects
  have targetNeeds := test_input (TargetEffects.row node.row targetRow effect) nonzero register bit (Position.displacement node.index offset) nonlink targetEffects
  have names : Symbolic.same (values.source register.val) (values.target register.val) = true := by
    simpa only [Symbolic.branchCheck,Recipe.reg_toNat] using accepted
  have predicate := ControlSelection.test node.row.live targetRow.live values environment run.a.frames source.machine target.machine related
    register sourceNeeds targetNeeds names bit nonzero
  have mapped := cleanup_selected_pc run node.index nextIndex source.machine target.machine offset
    ((source.machine.readX (Recipe.reg register)).getLsbD bit == nonzero) node.codeBound nextBound kept control.sourcePC control.targetPC nextPC
  have targetPC : (Word.exec (.testBranch nonzero (Recipe.reg register) bit (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change (if ((target.machine.readX (Recipe.reg register)).getLsbD bit == nonzero) then
      target.machine.pc+Position.displacement node.index offset else target.machine.pc+4) = _
    rw [←predicate]
    exact mapped
  have indices := cleanup_conditional_successor _ node.index nextIndex source.machine offset
    ((source.machine.readX (Recipe.reg register)).getLsbD bit == nonzero) node.codeBound nextBound control.sourcePC nextPC
  have member := cleanup_same_context_member node (.testBranch nonzero (Recipe.reg register) bit offset) actual (.test nonzero _ bit offset)
    (by intro equal; cases equal) nextIndex indices
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.testBranch nonzero (Recipe.reg register) bit offset)
    (some (.testBranch nonzero (Recipe.reg register) bit (Position.displacement node.index offset))) actual (.test nonzero _ bit offset)
    (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .test _ _ _ _)
    node.context nextIndex member nextPC targetPC⟩

end SClean.Split.Safety
