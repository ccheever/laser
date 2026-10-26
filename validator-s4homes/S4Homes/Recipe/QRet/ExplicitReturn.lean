import S4Homes.Recipe.QRet.ReturnBranch
import S4Homes.Recipe.QRet.ImplicitReturn
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Branch

/-!
[observed] S3's explicit-return assembly transported through S4 DataRel and
configured metadata. ExpressionCorrect remains a premise.
-- @ref LLP 0002.003#118-s4-the-route — prepare canonical results and reach the actual configured nested egress.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

private theorem result_offsets_nodup (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames) :
    layout.results.Nodup := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  simp only [FunctionFrame.slots] at checked
  have results := (List.pairwise_append.mp (List.pairwise_append.mp (List.pairwise_append.mp checked).1).1).2.1
  exact results.imp (by intro a b bounds same; subst b; rcases bounds with h | h <;> omega)

theorem explicit_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (_homes : HomeLaws) (expressions : ExpressionCorrect p image) :
    ExplicitReturnCorrect p image := by
  intro a ir next s es values tail related todo evaluated returned _safe
  have returned' := Simulation.Frames.Explicit.returnValues_restore_todo ir next values tail returned
  obtain ⟨caller, rest, callers, _⟩ := Simulation.Frames.returnValues_next ir next values returned'
  have nonentry := nested_not_entry p image a ir s related caller rest callers
  obtain ⟨ctx, start, branchByte, endByte, targetByte, code, all, before, after,
      context, pc, slices, branch, label, egress, target⟩ :=
    ReturnProof.explicit_metadata p candidate image static a ir s related es tail todo nonentry
  have data := dataRel_of_stateRel related
  obtain ⟨resultsState, resultsSegment, resultsData, branchPC, arity, results, _⟩ :=
    ReturnProof.evaluate_results p candidate image static expressions a ir ctx context es ctx.frame.results start branchByte slices
      (fun _ member => member) (result_offsets_nodup p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1)
      s data pc values evaluated
  obtain ⟨t, branchSegment, finalData, egressPC, memory, initialized⟩ :=
    ReturnProof.encoded_return_branch p candidate image static a ir resultsState resultsData code all branchByte endByte targetByte
      (Certificate.returnLabel ctx.fn.name) branch label branchPC
  refine ⟨t, resultsSegment.trans branchSegment, values, ctx.frame, before, after,
    finalData, returned', context.2.2.2.2.2.1, context.2.2.2.2.2.2.1, ⟨arity, ?_⟩, egress, ?_⟩
  · intro offset value member
    obtain ⟨slot, bits⟩ := results offset value member
    exact ⟨by simpa only [SlotInitialized, initialized] using slot, by simpa only [memory] using bits⟩
  · simpa only [target] using egressPC


#print axioms explicit_return
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
