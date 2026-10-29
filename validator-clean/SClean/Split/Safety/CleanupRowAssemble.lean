import SClean.Split.Safety.CleanupRowResult

/-!
[inferred] Reification and readonly-pool propagation are shared by every
local row case, after that case has proved its actual target head safe.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble the local safety induction fields without a target-path premise.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem cleanup_row_assemble (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (afterEq : after = Tables.reify (Tables.keys context.block) result)
    (safe : OptionalSafe (targetOption (context.block.start+offset)) target)
    (values : ∃ environment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out result environment run.a.frames
      (cleanupSourceStep (context.block.start+offset) source).machine (cleanupTargetStep (context.block.start+offset) target).machine ∧
      PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (memory : MachineMemory.EqualOn (MachineMemory.Visible run.a) (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target))
    (ghosts : ∀ address, MachineMemory.Ordinary run.a address →
      (cleanupSourceStep (context.block.start+offset) source).initialized address = (cleanupTargetStep (context.block.start+offset) target).initialized address)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event)
    (control : ∀ nextIndex, nextIndex < 8985 →
      (cleanupSourceStep (context.block.start+offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) →
      ∃ nextContext, (nextContext,nextIndex) ∈ (sourceDemand context offset).successors ∧
        CleanupControl run nextContext nextIndex (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target))
    (internal : offset+1 < context.block.source.size →
      (cleanupSourceStep (context.block.start+offset) source).machine.pc = source.machine.pc+4) :
    CleanupRowResult run context offset after source target := by
  have resources := cleanup_row_bases run (context.block.start+offset) source target heap (cleanup_instruction_bounds context offset bound)
  refine ⟨safe,?_,cleanup_heap_advance run source target heap _ _ resources.1 resources.2 memory ghosts sourceSafe safe,control,internal⟩
  obtain ⟨environment,meaning,bases⟩ := values
  refine ⟨environment,?_,bases⟩
  rw [afterEq]
  exact cleanup_reify_values context offset bound result environment run.a.frames _ _ meaning

end SClean.Split.Safety
