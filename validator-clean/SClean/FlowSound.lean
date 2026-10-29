import SClean.Flow

/-!
[inferred] Decode graph-checker Booleans into reusable typed obligations. A
successor's existence is obtained from the checked literal array, not from a
Python lookup result.
-- @ref LLP 0002.003#34-producers — give the graph proposal a kernel-derived logical interface.
-/
namespace SClean.FlowSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal

structure Valid (block : BlockData.Block) : Prop where
  demand : Demand.blockDemandCheck block = true
  context : block.context < Demand.proposal.frames.size
  lower : (Demand.frame block.context).entry ≤ block.start
  nonempty : block.start < block.stop
  upper : block.stop ≤ (Demand.frame block.context).stop
  live : ∀ q ∈ block.live, Interpretation.valid q = true
  out : ∀ q ∈ block.out, Interpretation.valid q = true
  internal : ∀ offset, offset+1 < block.source.size →
    Flow.internal (block.start+offset) (block.source[offset]?.getD (.branch false 0)) = true
  edges : ∀ next ∈ (Demand.rowAt block.context (block.stop-1)).successors, Flow.starts next.1 next.2 = true

theorem valid (block : BlockData.Block) (checked : Flow.check block = true) : Valid block := by
  simp only [Flow.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨⟨⟨demand,context⟩,lower⟩,nonempty⟩,upper⟩,live⟩,out⟩,internals⟩,edges⟩
  refine ⟨demand,context,lower,nonempty,upper,List.all_eq_true.mp live,List.all_eq_true.mp out,?_,List.all_eq_true.mp edges⟩
  intro offset bound
  have row := Array.all_eq_true.mp internals offset (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at row
  simp only [if_pos bound] at row
  exact row

theorem starts (context index : Nat) (checked : Flow.starts context index = true) :
    ∃ block ∈ BlockData.blocks, block.context = context ∧ block.start = index := by
  unfold Flow.starts at checked
  obtain ⟨i,bound,found⟩ := Array.any_eq_true.mp checked
  exact ⟨BlockData.blocks[i],Array.getElem_mem bound,of_decide_eq_true found⟩

#print axioms valid
#print axioms starts
end SClean.FlowSound
