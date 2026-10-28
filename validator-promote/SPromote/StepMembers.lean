import SPromote.Step

/-!
[inferred] Actual successor membership, retained for extra source invariants
which are not part of the promotion boundary itself.
-- @ref LLP 0002.003#118-s4-the-route — transport independent source pointer facts along actual checked edges.
-/
namespace SPromote.StepMembers
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem sequential (context index : Nat) (instruction : Arm64.Instr) (bounds : SuccessorBounds.Valid context index)
    (actual : Context.sourceInstruction index = instruction) (eligible : Sequential.supported instruction = true)
    (reachable : (Abstract.atIndex index).reachable = true) (linkReachable : (Links.atRow context index).reachable = true) :
    (context,index+1) ∈ (Context.rowAt context index).successors := by
  obtain ⟨_,_,checked⟩ := Sequential.checked context index instruction bounds.contextBound bounds.lower bounds.upper actual eligible reachable linkReachable
  exact checked.next

theorem branch (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index)
    (eligible : ControlBoundary.supported (Context.sourceInstruction index) = true)
    (related : Boundary.Related frame code host context index source target) :
    (context,BranchSound.next index source.machine (Context.sourceInstruction index)) ∈ (Context.rowAt context index).successors := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ :=
    AbstractRows.exists_row index (SuccessorBounds.source context index bounds)
  subst instruction
  have selected := BranchSound.selected (Abstract.atIndex index) raw source.machine _ eligible
    (by simpa only [key] using rawSuccessors) related.constants
  rw [key] at selected
  have edges := BranchSound.context_edges (Context.rowAt context index) raw _ eligible (key.trans rowIndex.symm)
    (by simpa only [←key] using rawSuccessors)
  rw [valid.successors,edges,rowIndex]
  exact List.mem_map.mpr ⟨_,selected,by rw [rowContext]⟩

theorem returned (context index parent call : Nat) (bounds : SuccessorBounds.Valid context index)
    (actual : Context.sourceInstruction index = .branchReg 30 true)
    (selected : (Context.frame context).parent = some (parent,call)) :
    (parent,call+1) ∈ (Context.rowAt context index).successors := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  rw [actual] at valid
  have selected : (Context.frame (Context.rowAt context index).context).parent = some (parent,call) := by rw [rowContext]; exact selected
  rw [valid.successors]
  change (parent,call+1) ∈ (match (Context.frame (Context.rowAt context index).context).parent with
    | some (context,index) => [(context,index+1)]
    | none => [])
  rw [selected]
  exact List.mem_cons_self

end SPromote.StepMembers
