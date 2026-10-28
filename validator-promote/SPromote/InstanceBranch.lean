import SPromote.BranchTarget
import SPromote.RewriteSound
import SPromote.SuccessorBounds
import SPromote.AbstractRows
import SPromote.LinkRows

/-!
[inferred] Every ordinary/conditional branch in the real source image chooses
a checked successor, preserves the full boundary relation, and fetches the
exact relocated target instruction.
-- @ref LLP 0002.003#118-s4-the-route — instantiate real branch execution from literal checks and live predicates.
-/
namespace SPromote.InstanceBranch
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem not_call (instruction : Arm64.Instr) (eligible : ControlBoundary.supported instruction = true) : Static.isCall instruction = false := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | _ => rfl

theorem expected (instruction : Arm64.Instr) (eligible : ControlBoundary.supported instruction = true) : TargetCheck.expected instruction = instruction := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | _ => contradiction

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (eligible : ControlBoundary.supported (Context.sourceInstruction index) = true)
    (related : Boundary.Related frame code host context index source target) :
    let next := BranchSound.next index source.machine (Context.sourceInstruction index)
    SuccessorBounds.Valid context next ∧
    Boundary.Related frame code host context next (Word.exec (Context.sourceInstruction index) source)
      (Word.exec (Target.instructionAt (Target.point index)) target) := by
  have sourceBound : index < 8967 := by have := (FrameKeys.source_bound context contextBound).2; omega
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ :=
    AbstractRows.exists_row index sourceBound
  subst instruction
  have notCall : raw.call = false := rawCall.trans (not_call _ eligible)
  have geometry := RewriteSound.noncall raw _ rewrite notCall
  rw [key] at geometry
  have selected := BranchSound.selected (Abstract.atIndex index) raw source.machine _ eligible (by simpa only [key] using rawSuccessors) related.constants
  rw [key] at selected
  have edges := BranchSound.context_edges (Context.rowAt context index) raw _ eligible (key.trans rowIndex.symm) (by simpa only [←key] using rawSuccessors)
  have member : (context,BranchSound.next index source.machine (Context.sourceInstruction index)) ∈ (Context.rowAt context index).successors := by
    rw [valid.successors,edges,rowIndex]
    exact List.mem_map.mpr ⟨_,selected,by rw [rowContext]⟩
  have bounds := SuccessorBounds.checked _ valid.edge _ _ member
  have sourceForm := FormsSound.checked index sourceBound
  have inputs := BranchInputs.equal position _ raw _ eligible valid rawShape shape frame source.machine target.machine
    (by simpa only [rowContext] using related.live)
  have links := CheckedEdges.links context index contextBound lower upper related.linkReachable
  have constantEdge := CheckedEdges.constant (Abstract.atIndex index) raw _ _ constants related.reachable selected
  have sourcePC := BranchSound.source_pc source.machine code index _ eligible (FormsSound.alignment _ sourceForm) related.sourcePC
  have targetPC := BranchTarget.pc code index raw _ eligible sourceForm rawShape source.machine target.machine inputs related.stack
    related.targetPC geometry.2 (SuccessorBounds.source _ _ bounds)
  have step := ControlBoundary.execute frame code host context index _ source target _ position _ raw rfl rowContext valid eligible
    rawShape constantEdge links.1 member sourcePC targetPC related
  have targetInstruction := RewriteSound.main raw _ rewrite
  rw [key,geometry.1,List.length_nil,Nat.add_zero,expected _ eligible] at targetInstruction
  refine ⟨bounds,?_⟩
  rw [targetInstruction]
  exact step

#print axioms execute
end SPromote.InstanceBranch
