import SPromote.CallBoundary
import SPromote.FrameChildren
import SPromote.AbstractRows
import SPromote.LinkRows
import SPromote.FormsSound
import SPromote.BranchSound
import SPromote.RewriteSound

/-!
[inferred] Actual BL sites instantiate the generic call boundary using the
checked context child, aligned displacement, source and target literal rows.
-- @ref LLP 0002.003#118-s4-the-route — bind real inserted saves and BL to matched child contexts.
-/
namespace SPromote.InstanceCall
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def code (index : Nat) : List Arm64.Instr :=
  (Transfers.saves index).map Copy.instruction ++ [Target.instructionAt (Target.point index+(Target.callAt index).length)]

theorem execute (frame codeBase host : Addr) (context index : Nat) (source target : FragmentV1Machine.State) (offset : Addr)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .branch true offset)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame codeBase host context index source target) :
    ∃ child entry, SuccessorBounds.Valid child entry ∧
      Boundary.Related frame codeBase host child entry (Word.exec (Context.sourceInstruction index) source)
        (Word.execute (code index) target) := by
  have sourceBound : index < 8967 := by have := (FrameKeys.source_bound context contextBound).2; omega
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  rw [actual] at valid
  obtain ⟨child,selected,parent,successors⟩ := FrameChildren.exists_child position _ offset valid
  have member : (child,BranchSound.destination index offset) ∈ (Context.rowAt context index).successors := by
    rw [successors,rowIndex]
    exact List.mem_cons_self
  have bounds := SuccessorBounds.checked _ valid.edge _ _ member
  have links := CheckedEdges.links context index contextBound lower upper related.linkReachable
  rw [actual] at links
  have form := FormsSound.checked index sourceBound
  rw [actual] at form
  have alignment := FormsSound.alignment _ form offset (Or.inl ⟨true,rfl⟩)
  have step := CallBoundary.execute frame codeBase host context index child (BranchSound.destination index offset) offset
    source target position _ rfl rowContext rowIndex valid selected
    (by simpa only [rowContext,rowIndex] using parent) member (SuccessorBounds.source _ _ bounds)
    (BranchSound.aligned index offset alignment) links.2.2 links.1 nowrap related
  obtain ⟨raw,instruction,key,rawActual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ := AbstractRows.exists_row index sourceBound
  rw [actual] at rawActual
  subst instruction
  have main := RewriteSound.main raw _ rewrite
  rw [key] at main
  refine ⟨child,BranchSound.destination index offset,bounds,?_⟩
  rw [actual]
  unfold code
  rw [Word.execute_append]
  change Boundary.Related _ _ _ _ _ _ (Word.exec (Target.instructionAt _) _)
  rw [main]
  exact step

#print axioms execute
end SPromote.InstanceCall
