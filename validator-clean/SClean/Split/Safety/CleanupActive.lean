import SClean.Split.Safety.CleanupBoundary

/-!
[inferred] The active local table, exact row coordinate, access-support
valuation, heap facts and return provenance suffice to continue the safety
induction. No other split-row premise occurs in this invariant.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect the independent local safety-support facts along the actual trace.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal BlockData.blocks

def CleanupActive (run : Run) (source target : FragmentV1Machine.State) : Prop :=
  ∃ (context : CleanupBlock) (offset : Nat) (_bound : offset < context.block.source.size) (before : Tables.State),
    tablePrefix context.block offset = some before ∧ CleanupValues run context offset before source target ∧
    CleanupHeap run source target ∧ CleanupControl run context.block.context (context.block.start+offset) source target

theorem cleanup_active_initial (run : Run) : CleanupActive run (ReferenceEntry.state run.a run.base run.target) run.target := by
  obtain ⟨context,contextEq,indexEq⟩ := cleanup_initial_block
  refine ⟨context,0,cleanup_block_nonempty context,tableInitial context.block,rfl,?_,cleanup_heap_initial run,?_⟩
  · apply cleanup_start_values run context (ReferenceEntry.state run.a run.base run.target) run.target rfl
    intro q _ _
    exact InitialValues.view run.a run.base run.memory run.target run.contract run.space q
  · rw [contextEq,indexEq,Nat.add_zero]
    exact cleanup_control_initial run

theorem cleanup_active_advance (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target)
    (result : CleanupRowResult run context offset after source target)
    (reached : tablePrefix context.block (offset+1) = some after)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (cleanupSourceStep (context.block.start+offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex))
    (stack : (cleanupSourceStep (context.block.start+offset) source).machine.sp = (cleanupTargetStep (context.block.start+offset) target).machine.sp) :
    CleanupActive run (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target) := by
  obtain ⟨nextContext,member,ready⟩ := result.control nextIndex nextBound nextPC
  by_cases inside : offset+1 < context.block.source.size
  · have sequential := (result.internal inside).symm.trans nextPC
    have indexEq := source_sequential_index (BitVec.ofNat 64 run.base) source.machine (context.block.start+offset) nextIndex
      (cleanup_instruction_bounds context offset bound) nextBound control.sourcePC sequential
    have contextEq := cleanup_inside_context context offset bound inside nextContext nextIndex member
    subst nextContext
    subst nextIndex
    have nextMember : (context.block.context,context.block.start+(offset+1)) ∈ (sourceDemand context offset).successors := by
      simpa only [Nat.add_assoc] using member
    refine ⟨context,offset+1,inside,after,reached,?_,result.heap,?_⟩
    · exact cleanup_inside_values run context offset bound inside after _ _ nextMember result.values
    · simpa only [Nat.add_assoc] using ready
  · have last : offset+1 = context.block.source.size := by omega
    obtain ⟨next,contextEq,indexEq⟩ := cleanup_boundary_start context offset bound last nextContext nextIndex member
    have nextMember : (next.block.context,next.block.start) ∈ (sourceDemand context offset).successors := by rw [contextEq,indexEq]; exact member
    refine ⟨next,0,cleanup_block_nonempty next,tableInitial next.block,rfl,?_,result.heap,?_⟩
    · exact cleanup_boundary_values run context next offset bound last after _ _ nextMember result.values reached stack
    · rw [contextEq,indexEq,Nat.add_zero]
      exact ready

end SClean.Split.Safety
