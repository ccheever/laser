import SClean.Split.Safety.CleanupNoncallNext

/-!
[inferred] This local noncall result combines actual branch selection with
the data, region and initialization facts used by the safety induction.
-- @ref LLP 0002.003#34-producers — assemble the noncall instruction cases locally within the safety lane.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal

theorem cleanup_noncall_complete (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (instruction : Arm64.Instr) (actual : Position.source (context.block.start+offset) = instruction)
    (kind : ControlRows.NonCall instruction)
    (accepted : Symbolic.branchCheck (context.block.start+offset) instruction (targetOption (context.block.start+offset)) (Tables.interpret before) = true)
    (afterEq : after = Tables.reify (Tables.keys context.block) (Tables.interpret before)) :
    CleanupRowResult run context offset after source target := by
  let node := context.node offset bound
  have sourceKind : ControlRows.NonCall (Position.source (context.block.start+offset)) := by rw [actual]; exact kind
  have demand := (cleanup_demands context offset bound).2
  rw [(cleanup_row context offset bound).2] at demand
  apply cleanup_noncall_row run context offset bound before after source target heap environment related bases sourceKind
    (cleanup_target_noncall node.index node.codeBound instruction actual kind) afterEq
  · intro nextIndex nextBound nextPC
    change (Word.exec (Position.source (context.block.start+offset)) source).machine.pc = _ at nextPC
    rw [actual] at nextPC
    change ∃ nextContext, (nextContext,nextIndex) ∈ node.row.successors ∧
      CleanupControl run nextContext nextIndex (Word.exec (Position.source (context.block.start+offset)) source) (execOptional (targetOption node.index) target)
    rw [actual]
    exact cleanup_noncall_next run node source target control instruction actual kind (targetDemand context offset) (nextTargetDemand context offset)
      (Tables.interpret before) environment related demand accepted nextIndex nextBound nextPC
  · intro inside
    change (Word.exec (Position.source (context.block.start+offset)) source).machine.pc = _
    rw [actual]
    exact cleanup_noncall_internal run context offset bound source target instruction actual kind (Tables.interpret before) environment
      (targetDemand context offset).live related accepted inside

end SClean.Split.Safety
