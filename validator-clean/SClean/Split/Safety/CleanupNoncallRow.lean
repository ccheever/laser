import SClean.Split.Safety.CleanupRowAssemble

/-!
[inferred] Noncall control instructions preserve the local data valuation,
memory and initialization. Their actual selected successor is supplied by
the separately proved branch and return rules.
-- @ref LLP 0002.003#34-producers — compose control rows with the safety-support invariant.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem noncall_no_accesses (instruction : Arm64.Instr) (kind : ControlRows.NonCall instruction) (source : Arm64.State) :
    Lower.accesses instruction source = [] := by cases kind <;> rfl

theorem noncall_no_writes (instruction : Arm64.Instr) (kind : ControlRows.NonCall instruction) :
    SafetyShape.writes instruction = false := by cases kind <;> rfl

theorem cleanup_noncall_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (sourceKind : ControlRows.NonCall (Position.source (context.block.start+offset)))
    (targetKind : ∀ candidate ∈ (targetOption (context.block.start+offset)).toList, ControlRows.NonCall candidate)
    (afterEq : after = Tables.reify (Tables.keys context.block) (Tables.interpret before))
    (next : ∀ nextIndex, nextIndex < 8985 →
      (cleanupSourceStep (context.block.start+offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) →
      ∃ nextContext, (nextContext,nextIndex) ∈ (sourceDemand context offset).successors ∧
        CleanupControl run nextContext nextIndex (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target))
    (internal : offset+1 < context.block.source.size →
      (cleanupSourceStep (context.block.start+offset) source).machine.pc = source.machine.pc+4) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  have demands := cleanup_demands context offset bound
  have effects := (context.node offset bound).valid.checked
  have interpreted := cleanup_noncall_values (sourceDemand context offset) (targetDemand context offset) (nextTargetDemand context offset)
    (Position.source index) (targetOption index) (Tables.interpret before) environment run.a.frames source.machine target.machine
    related effects (by rw [(cleanup_row context offset bound).2] at demands; exact demands.2) sourceKind targetKind
  have raw : ∃ nextEnvironment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      (Tables.interpret before) nextEnvironment run.a.frames (cleanupSourceStep index source).machine (cleanupTargetStep index target).machine ∧
      PoolValues.Bases nextEnvironment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
    refine ⟨environment,?_,bases⟩
    simpa only [cleanupSourceStep,cleanupTargetStep,Word.exec,execOptional_machine] using interpreted
  have memory := cleanup_no_stores_memory run index source target heap (cleanup_instruction_bounds context offset bound)
    (noncall_no_writes _ sourceKind)
  have safe : OptionalSafe (targetOption index) target := by
    intro candidate member event access
    rw [noncall_no_accesses candidate (targetKind candidate member) target.machine] at access
    contradiction
  have sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event := by
    rw [noncall_no_accesses _ sourceKind]
    intro event member
    contradiction
  exact cleanup_row_assemble run context offset bound after _ source target heap afterEq safe raw memory.1 memory.2 sourceSafe next internal

theorem cleanup_internal_fact (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (inside : offset+1 < context.block.source.size) :
    Flow.internal (context.block.start+offset) (Position.source (context.block.start+offset)) = true := by
  have checked := (cleanup_block_flow context).internal offset inside
  rw [Array.getElem?_eq_getElem bound,Option.getD_some,(cleanup_row context offset bound).1] at checked
  exact checked

end SClean.Split.Safety
