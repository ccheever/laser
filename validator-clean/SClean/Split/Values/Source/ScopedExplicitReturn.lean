/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExplicitReturn.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedReturnEvaluate
import SClean.Split.Values.Source.ScopedReturnBranch
import SClean.Split.Values.Source.ScopedImplicitReturn
import S4Homes.Recipe.QRet.ExplicitReturn

/-!
[inferred] Strengthen nested return preparation with scoped expression and
private result-store paths while retaining the existing ReturnReady relation.
-- @ref LLP 0002.003#118-s4-the-route — preserve public scope through explicit and implicit return preparation.
-/
namespace SClean.Split.Values.Source.ScopedReturn
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

private theorem result_offsets_nodup (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames) :
    layout.results.Nodup := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  simp only [FunctionFrame.slots] at checked
  have results := (List.pairwise_append.mp (List.pairwise_append.mp (List.pairwise_append.mp checked).1).1).2.1
  exact results.imp (by intro a b bounds same; subst b; rcases bounds with h | h <;> omega)

theorem explicit_return (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.QRet.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (_homes : HomeLaws) (expressions : ScopedExpressions.Correct scopeFrame codeBase p image) :
    ScopedFrames.ExplicitReturnCorrect scopeFrame codeBase p image := by
  intro a ir next s es values tail related todo evaluated returned _safe
  have returned' := Simulation.Frames.Explicit.returnValues_restore_todo ir next values tail returned
  obtain ⟨caller, rest, callers, _⟩ := Simulation.Frames.returnValues_next ir next values returned'
  have nonentry := nested_not_entry p image a ir s related caller rest callers
  obtain ⟨ctx, start, branchByte, endByte, targetByte, code, all, before, after,
      context, pc, slices, branch, label, egress, target⟩ :=
    ReturnProof.explicit_metadata p candidate image static a ir s related es tail todo nonentry
  have data := dataRel_of_stateRel related
  obtain ⟨resultsState, resultsSegment, resultsData, branchPC, arity, results, _⟩ :=
    evaluate_results scopeFrame codeBase p candidate image static smallFrame smallImage expressions a ir ctx context es ctx.frame.results start branchByte slices
      (fun _ member => member) (result_offsets_nodup p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1)
      s data pc values evaluated
  obtain ⟨t, branchSegment, finalData, egressPC, memory, initialized⟩ :=
    encoded_return_branch scopeFrame codeBase p candidate image static a ir resultsState resultsData code all branchByte endByte targetByte
      (Certificate.returnLabel ctx.fn.name) branch label branchPC
  refine ⟨t, PublicSegments.trans resultsSegment branchSegment, values, ctx.frame, before, after,
    finalData, returned', context.2.2.2.2.2.1, context.2.2.2.2.2.2.1, ⟨arity, ?_⟩, egress, ?_⟩
  · intro offset value member
    obtain ⟨slot, bits⟩ := results offset value member
    exact ⟨by simpa only [SlotInitialized, initialized] using slot, by simpa only [memory] using bits⟩
  · simpa only [target] using egressPC


#print axioms explicit_return
end SClean.Split.Values.Source.ScopedReturn
