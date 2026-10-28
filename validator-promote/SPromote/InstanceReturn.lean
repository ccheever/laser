import SPromote.ReturnBoundary
import SPromote.RootReturn
import SPromote.ContextLookup
import SPromote.CheckedEdges
import SPromote.RewriteSound
import SPromote.SuccessorBounds

/-!
[inferred] Actual RET words select the context's unique caller continuation
or the host endpoint. Return checks determine both machines' raw LR values.
-- @ref LLP 0002.003#118-s4-the-route — instantiate matched returns and the real host return in the exact image.
-/
namespace SPromote.InstanceReturn
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem main (index : Nat) (bound : index < 8967) (actual : Context.sourceInstruction index = .branchReg 30 true) :
    Target.instructionAt (Target.point index) = .branchReg 30 true := by
  obtain ⟨raw,instruction,key,rawActual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ := AbstractRows.exists_row index bound
  rw [actual] at rawActual
  subst instruction
  have notCall : raw.call = false := rawCall
  have empty := (RewriteSound.noncall raw _ rewrite notCall).1
  have main := RewriteSound.main raw _ rewrite
  rw [key] at main empty
  rw [empty,List.length_nil,Nat.add_zero] at main
  exact main

theorem parent (frame code host : Addr) (context index parent call : Nat) (source target : FragmentV1Machine.State)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .branchReg 30 true)
    (selected : (Context.frame context).parent = some (parent,call))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    SuccessorBounds.Valid parent (call+1) ∧
    Boundary.Related frame code host parent (call+1) (Word.exec (Context.sourceInstruction index) source)
      (Word.execute (Target.instructionAt (Target.point index)::(Transfers.reloads call).map Copy.instruction) target) := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  rw [actual] at valid
  have selected : (Context.frame (Context.rowAt context index).context).parent = some (parent,call) := by
    rw [rowContext]
    exact selected
  have successors : (Context.rowAt context index).successors = [(parent,call+1)] := by
    rw [valid.successors]
    change (match (Context.frame (Context.rowAt context index).context).parent with
      | some (context,index) => [(context,index+1)]
      | none => []) = _
    rw [selected]
  have member : (parent,call+1) ∈ (Context.rowAt context index).successors := by rw [successors]; exact List.mem_cons_self
  have bounds := SuccessorBounds.checked _ valid.edge parent (call+1) member
  have links := CheckedEdges.links context index contextBound lower upper related.linkReachable
  rw [actual] at links
  have callBound : call < 8967 := by have := SuccessorBounds.source parent (call+1) bounds; omega
  have step := ReturnBoundary.execute frame code host context index parent call source target position _ rfl rowContext valid
    selected member callBound links.2.2 links.1 links.2.1 nowrap related
  refine ⟨bounds,?_⟩
  rw [actual,main index (by have := (FrameKeys.source_bound context contextBound).2; omega) actual]
  exact step

theorem root (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .branchReg 30 true)
    (selected : (Context.frame context).parent = none)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Returned frame code host (Word.exec (Context.sourceInstruction index) source)
      (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  rw [actual] at valid
  have links := CheckedEdges.links context index contextBound lower upper related.linkReachable
  rw [actual] at links
  rw [actual,main index (by have := (FrameKeys.source_bound context contextBound).2; omega) actual]
  exact RootReturn.execute frame code host context index source target position _ rfl rowContext valid
    (by simpa only [rowContext] using selected) links.2.1 related

#print axioms parent
#print axioms root
end SPromote.InstanceReturn
