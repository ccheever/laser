import SPromote.PureBoundary
import SPromote.CheckedEdges
import SPromote.ShapeSound
import SPromote.RewriteSound

/-!
[inferred] The actual source image discharges every finite ALU premise.
-- @ref LLP 0002.003#118-s4-the-route — instantiate the generic ALU simulation at any checked context row.
-/
namespace SPromote.InstancePure
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (eligible : PureSound.supported (Context.sourceInstruction index) = true)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Context.sourceInstruction index) target) := by
  have sourceBound : index < 8967 := by
    have bound := (FrameKeys.source_bound context contextBound).2
    omega
  have nextBound : index+1 < Static.sourceCode.size := by
    rw [InstanceCheck.source_code_size]
    have notLast : index ≠ 8966 := by
      intro same
      rw [same,SourcePlacement.last_not_pure] at eligible
      contradiction
    omega
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ :=
    AbstractRows.exists_row index sourceBound
  subst instruction
  have notCall : raw.call = false := rawCall.trans (CheckedEdges.pure_not_call _ eligible)
  have safeShape := ShapeSound.valid raw _ shape
  have noLink := ShapeSound.pure_links raw _ eligible safeShape.linkUse
  have links := CheckedEdges.links context index contextBound lower upper related.linkReachable
  have edge := CheckedEdges.constant (Abstract.atIndex index) raw _ (index+1) constants related.reachable
    (by
      rw [CheckedEdges.pure_selected _ _ _ eligible,rawSuccessors,
        CheckedEdges.pure_successors index _ eligible nextBound]
      exact List.mem_cons_self)
  have next : (context,index+1) ∈ (Context.rowAt context index).successors := by
    rw [valid.successors,CheckedEdges.pure_context _ _ eligible (by simpa only [rowIndex] using nextBound),
      rowContext,rowIndex]
    exact List.mem_cons_self
  have point := (RewriteSound.noncall raw _ rewrite notCall).2
  rw [key] at point
  exact PureBoundary.execute frame code host context index source target _ ⟨raw.uses,raw.definitions⟩
    position (Context.rowAt context index) raw rfl rowContext rowIndex valid eligible rawShape rawShape
    noLink.1 noLink.2 safeShape.noBase safeShape.noReserved18 (safeShape.noReserved29 notCall)
    (fun state => (SourcePlacement.reserved index sourceBound state).1) links.2.2 links.1 edge next point related

#print axioms execute
end SPromote.InstancePure
