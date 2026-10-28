import SPromote.PointerClass
import SPromote.StepEdges
import SPromote.SourceRuntime

/-!
[inferred] Carry source pointer origins alongside the promotion boundary.
Only public-byte scope remains a premise; borrowed accesses are derived.
-- @ref LLP 0002.003#118-s4-the-route — prove full source scope from public provenance and checked pointer flow.
-/
namespace SPromote.PointerTrace
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem path (frame code host : Addr) (instructions : List Arm64.Instr)
    (source target : FragmentV1Machine.State) (context index : Nat)
    (bounds : SuccessorBounds.Valid context index)
    (related : Boundary.Related frame code host context index source target)
    (sourceRuntime : SourceRuntime.Valid code host source) (nowrap : frame.toNat+25904 ≤ 2^64)
    (pointerReachable : (Pointers.atRow context index).reachable = true)
    (pointers : Pointers.Holds frame (Pointers.atRow context index) source.machine)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source)
    (publicBytes : PublicScope.Path frame code instructions source) :
    AccessClass.Path frame code Context.proposal.taken instructions source := by
  induction instructions generalizing source target context index with
  | nil => trivial
  | cons instruction rest ih =>
    have current := SourceExecution.current source code index instruction (SuccessorBounds.source context index bounds)
      sourceRuntime.entryCode related.sourcePC sourceRuntime.placed decoded.1
    obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
    have checked := PointerRows.at_row context index bounds.contextBound bounds.lower bounds.upper
    obtain ⟨rule,_classified,ruleCheck,edgeCheck,borrowedCheck⟩ := PointerStep.selected _ _ _ checked.1 pointerReachable
    have ruleCheck : rule.check (Abstract.atIndex index) (Context.sourceInstruction index) = true := by
      simpa only [rowIndex] using ruleCheck
    have publicHead : PublicScope.Primitive frame code (Context.sourceInstruction index) source := by rw [current]; exact publicBytes.1
    have primitive := PointerClass.primitive frame code _ _ source _ rule ruleCheck pointers borrowedCheck publicHead
    have afterState := PointerStep.sound frame code _ (Abstract.atIndex index) source _ rule ruleCheck related.sourceBase nowrap
      checked.2 pointers related.constants primitive
    obtain ⟨promoted,_chunk,result⟩ := StepEdges.execute frame code host context index source target bounds nowrap related primitive
    rw [current] at afterState result primitive
    refine ⟨primitive,?_⟩
    rcases result with ⟨nextContext,nextIndex,nextBounds,nextRelated,member⟩ | endpoint
    · have nextPointers := PointerStep.edge frame _ _ rule source.machine instruction edgeCheck afterState (nextContext,nextIndex) member
      exact ih (Word.exec instruction source) (Word.execute promoted target) nextContext nextIndex nextBounds nextRelated
        (SourceRuntime.after code host source instruction sourceRuntime safe.1) nextPointers.1 nextPointers.2
        decoded.2 safe.2 inCode.2 publicBytes.2
    · cases rest with
      | nil => trivial
      | cons next tail =>
        have inside := inCode.2.1.2.1
        rw [endpoint.sourcePC] at inside
        have entryBase : (Word.exec instruction source).entry.input.imageBase = code+72 := sourceRuntime.entryCode
        rw [entryBase] at inside
        exact False.elim (sourceRuntime.hostOutside inside)

#print axioms path
end SPromote.PointerTrace
