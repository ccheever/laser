import SInline.Projection
import S4Shape.V2.RootJoint.Relation

/-!
[inferred] Reuse the existing root joint state relation at a stage boundary.
This transports state facts only. The actual inlined path and its transformed
continuation are separate obligations, never obtained by changing a todo list.
-- @ref LLP 0002.003#118-s4-the-route — retain V2's stage relation instead of duplicating its frozen invariants.
-/
namespace SInline.RootProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootMemory.Stages
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem stage_names (stage : Stage) :
    ∀ n ∈ readNames stage, n ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by
  cases stage <;> simp only [readNames] <;> decide +kernel

 theorem state_pair (a : EntryInput) (stage : Stage) (frozen oldTarget target : Config)
    (old : StatePair a stage frozen oldTarget)
    (targetLive : LiveFrame inlineRoot target)
    (publicState : Operational.PublicState oldTarget.state target.state)
    (buffers : target.frame.buffers = oldTarget.frame.buffers)
    (callers : target.callers = [])
    (reads : ∀ n ∈ readNames stage,
      oldTarget.frame.read oldTarget.state n = target.frame.read target.state n) :
    StatePair a stage frozen (Projection.config S4Shape.V2.shapeRoot.locals.length target) := by
  refine ⟨?_,?_,Projection.root_live target targetLive,callers,?_,?_⟩
  · intro address visible
    obtain ⟨memory,initialized⟩ := old.memory address visible
    exact ⟨memory.trans (congrFun publicState.memory address),
      initialized.trans (congrFun publicState.initialized address)⟩
  · intro name member
    exact (old.buffers name member).trans (by simp only [Projection.config,Projection.frame,Frame.buffer,buffers])
  · intro name member
    exact (old.reads name member).trans ((reads name member).trans
      (Projection.named_read S4Shape.V2.shapeRoot inlineRoot target root_original_locals targetLive.shape
        name (stage_names stage name member)).symm)
  · simpa only [Projection.config,Projection.frame,buffers] using old.bufferDistinct

#print axioms state_pair
end SInline.RootProjection
