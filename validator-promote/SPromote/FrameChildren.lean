import SPromote.ContextLookup
import SPromote.SuccessorBounds

/-!
[inferred] A selected child comes from the checked context tree and names the
actual caller/call index as its parent.
-- @ref LLP 0002.003#118-s4-the-route — match concrete BL steps to their proof-only call contexts.
-/
namespace SPromote.FrameChildren
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem parent (context call child : Nat) (selected : Context.child context call = some child) :
    child < Context.frames.size ∧ (Context.frame child).parent = some (context,call) := by
  unfold Context.child at selected
  cases found : Context.frames.toList.zipIdx.find? (fun pair => pair.1.parent == some (context,call)) with
  | none => simp only [found,Option.map_none] at selected; contradiction
  | some pair =>
    have same : pair.2 = child := Option.some.inj (by simpa only [found,Option.map_some] using selected)
    have member := List.mem_of_find?_eq_some found
    have atIndex := List.mem_zipIdx_iff_getElem?.mp member
    have matching := @List.find?_some (Context.Frame × Nat) (fun pair => pair.1.parent == some (context,call)) pair
      Context.frames.toList.zipIdx found
    have inside : pair.2 < Context.frames.size := by
      have bound := (List.getElem?_eq_some_iff.mp atIndex).1
      simpa only [Array.length_toList] using bound
    have owner : Context.frame pair.2 = pair.1 := by
      unfold Context.frame
      simpa only [Array.getElem?_toList,Option.getD_some] using congrArg (fun value : Option Context.Frame => value.getD default) atIndex
    rw [←same]
    exact ⟨inside,by rw [owner]; exact beq_iff_eq.mp matching⟩

theorem exists_child (position : Nat) (row : Context.Row) (offset : Addr)
    (valid : Checked.RowValid position row (.branch true offset)) :
    ∃ child, Context.child row.context row.index = some child ∧
      (Context.frame child).parent = some (row.context,row.index) ∧
      row.successors = [(child,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)] := by
  have switch := valid.switch
  change (match Context.child row.context row.index with
    | some next => Transfer.check _ _ _ _
    | none => false) = true at switch
  cases selected : Context.child row.context row.index with
  | none => rw [selected] at switch; contradiction
  | some child =>
    refine ⟨child,rfl,(parent row.context row.index child selected).2,?_⟩
    rw [valid.successors]
    change (match Context.child row.context row.index with
      | some context => [(context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
      | none => []) = _
    rw [selected]

#print axioms parent
#print axioms exists_child
end SPromote.FrameChildren
