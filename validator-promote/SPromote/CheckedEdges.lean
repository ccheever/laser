import SPromote.AbstractRows
import SPromote.LinkRows
import SPromote.SourcePlacement

/-!
[inferred] Reachability unlocks checked constant and return-origin edges.
-- @ref LLP 0002.003#118-s4-the-route — consume reachable edge checks without per-site proofs.
-/
namespace SPromote.CheckedEdges
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem links (context index : Nat) (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (reachable : (Links.atRow context index).reachable = true) :
    Links.edgeCheck (Links.atRow context index) (Context.rowAt context index) (Context.sourceInstruction index) = true ∧
    Links.returnCheck (Links.atRow context index) (Context.rowAt context index) (Context.sourceInstruction index) = true ∧
    (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true := by
  have checks := LinkRows.at_row context index contextBound lower upper
  have checked := checks.1
  simp only [Links.rowCheck,reachable,Bool.and_eq_true,ite_true] at checked
  exact ⟨checked.2.1,checked.2.2,checks.2⟩

theorem constant (facts : Abstract.Facts) (row : Static.Row) (instruction : Arm64.Instr) (next : Nat)
    (checked : Abstract.rowCheck facts row instruction = true) (reachable : facts.reachable = true)
    (member : next ∈ Abstract.selected facts row instruction) :
    Abstract.edgeCheck facts row instruction next = true := by
  simp only [Abstract.rowCheck,reachable,ite_true,Bool.and_eq_true] at checked
  exact List.all_eq_true.mp checked.2 next member

theorem pure_not_call (instruction : Arm64.Instr) (eligible : PureSound.supported instruction = true) :
    Static.isCall instruction = false := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

theorem pure_successors (index : Nat) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) (next : index+1 < Static.sourceCode.size) :
    Static.successorIndices index instruction = [index+1] := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;>
    first | contradiction | exact if_pos next

theorem pure_selected (facts : Abstract.Facts) (row : Static.Row) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) : Abstract.selected facts row instruction = row.successors := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

theorem pure_context (row : Context.Row) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) (next : row.index+1 < Static.sourceCode.size) :
    Context.successors row instruction = [(row.context,row.index+1)] := by
  have following := pure_successors row.index instruction eligible next
  have selected := pure_selected (Abstract.atIndex row.index)
    (⟨row.index,[],[],[],Static.successorIndices row.index instruction,[],false⟩ : Static.Row) instruction eligible
  have definition : Context.successors row instruction =
      (Abstract.selected (Abstract.atIndex row.index)
        (⟨row.index,[],[],[],Static.successorIndices row.index instruction,[],false⟩ : Static.Row) instruction).map (row.context,·) := by
    cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl
  rw [definition,selected]
  simpa only [List.map_cons,List.map_nil] using congrArg (List.map (row.context,·)) following

#print axioms links
#print axioms pure_context
end SPromote.CheckedEdges
