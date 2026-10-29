import SClean.Split.Safety.CleanupInside

/-!
[inferred] A checked block's final successor has a checked next block.
Its live demand is a subset of the common actual output values, so each
block can begin with its own fresh local valuation and canonical pool names.
-- @ref LLP 0002.003#34-producers — justify the local table restart at actual block boundaries.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal BlockData.blocks

theorem cleanup_boundary_start (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (last : offset+1 = context.block.source.size) (nextContext nextIndex : Nat)
    (member : (nextContext,nextIndex) ∈ (sourceDemand context offset).successors) :
    ∃ next : CleanupBlock, next.block.context = nextContext ∧ next.block.start = nextIndex := by
  have size := (BlockShapeSound.sizes context.block (cleanup_block_shape context)).1
  have nonempty := (cleanup_block_flow context).nonempty
  have index : context.block.start+offset = context.block.stop-1 := by omega
  have checked := (cleanup_block_flow context).edges (nextContext,nextIndex) (by
    change (nextContext,nextIndex) ∈ (Demand.rowAt context.block.context (context.block.start+offset)).successors at member
    rw [index] at member
    exact member)
  exact cleanup_block_start nextContext nextIndex checked

theorem cleanup_boundary_values (run : Run) (context next : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (last : offset+1 = context.block.source.size) (after : Tables.State) (source target : FragmentV1Machine.State)
    (member : (next.block.context,next.block.start) ∈ (sourceDemand context offset).successors)
    (meaning : CleanupOutputValues run context offset after source target)
    (reached : tablePrefix context.block (offset+1) = some after)
    (stack : source.machine.sp = target.machine.sp) :
    CleanupValues run next 0 (tableInitial next.block) source target := by
  have common := cleanup_output_common run context offset bound last after source target meaning reached
  have carried := ((context.node offset bound).valid.edges _ member).2
  have sourceOut := cleanup_last_source_out context offset bound last
  apply cleanup_start_values run next source target stack
  intro q live valid
  have nextLive : q ∈ (Demand.rowAt next.block.context next.block.start).live := by
    have same := cleanup_entry_live next
    change (Demand.rowAt next.block.context (next.block.start+0)).live = next.block.live at same
    simpa only [Nat.add_zero] using same.symm ▸ live
  exact common q (sourceOut ▸ carried q nextLive) valid

theorem cleanup_initial_block : ∃ context : CleanupBlock, context.block.context = 0 ∧ context.block.start = 0 := by
  have initial := FlowFacts00.initial
  simp only [Flow.initial,Bool.and_eq_true] at initial
  exact cleanup_block_start 0 0 initial.1

end SClean.Split.Safety
