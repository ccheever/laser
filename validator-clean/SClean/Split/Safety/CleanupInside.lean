import SClean.Split.Safety.CleanupBlockValues
import SClean.Split.Safety.CleanupNoncallRow

/-!
[inferred] Internal block edges remain in the same demand context and carry
the exact reached table's output meanings into the next row's live demands.
-- @ref LLP 0002.003#34-producers — compose local safety-support values between adjacent checked rows.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal

theorem internal_member_context (row : Demand.Row) (index : Nat) (instruction : Arm64.Instr)
    (internal : Flow.internal index instruction = true) (nextContext nextIndex : Nat)
    (member : (nextContext,nextIndex) ∈ Demand.successors row instruction) : nextContext = row.context := by
  cases instruction
  all_goals first
    | contradiction
    | change (nextContext,nextIndex) ∈ (Demand.successorIndices row.index _).map (row.context,·) at member
      obtain ⟨_,_,equal⟩ := List.mem_map.mp member
      exact (congrArg Prod.fst equal).symm

theorem cleanup_inside_context (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (inside : offset+1 < context.block.source.size) (nextContext nextIndex : Nat)
    (member : (nextContext,nextIndex) ∈ (sourceDemand context offset).successors) : nextContext = context.block.context := by
  let node := context.node offset bound
  change (nextContext,nextIndex) ∈ node.row.successors at member
  rw [node.valid.successors] at member
  have equal := internal_member_context node.row node.index _ (cleanup_internal_fact context offset bound inside) nextContext nextIndex member
  exact equal.trans node.coordinates.1

theorem cleanup_inside_values (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (inside : offset+1 < context.block.source.size) (after : Tables.State) (source target : FragmentV1Machine.State)
    (member : (context.block.context,context.block.start+(offset+1)) ∈ (sourceDemand context offset).successors)
    (meaning : CleanupOutputValues run context offset after source target) :
    CleanupValues run context (offset+1) after source target := by
  obtain ⟨environment,related,bases⟩ := meaning
  have carried := ((context.node offset bound).valid.edges _ member).2
  have nextOut := target_out_eq _ _ _ _ (cleanup_demands context offset bound).2
  unfold nextTargetDemand at nextOut
  rw [if_pos (by rw [cleanup_rows_size]; exact inside)] at nextOut
  refine ⟨environment,⟨?_,?_⟩,bases⟩
  · intro q present valid
    exact related.1 q (present.elim (fun live => Or.inl (carried q live)) Or.inr) valid
  · intro q present valid
    apply related.2 q _ valid
    rcases present with present | rfl
    · exact Or.inl (nextOut.symm ▸ present)
    · exact Or.inr rfl

end SClean.Split.Safety
