import Validator.Lower.FragmentV1.SyntaxEq

/-!
[inferred] StateRel v2 retains complete rank-erased continuations and source
frame shape. These projections connect that invariant to older head lemmas.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structural labels identify full continuations.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace ControlContext

theorem Node.head_matches (node : Node) (todo : List Task) (h : node.matches todo) :
    node.source.matches todo := by
  rcases node with ⟨path, source, tail⟩
  cases source <;> cases todo with
  | nil => simp_all [Node.matches, ControlPoint.matches]
  | cons task rest =>
    cases task <;> simp_all [Node.matches, ControlPoint.matches, point]

theorem Current.head (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : Current p image a ir s) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.source.matches ir.todo ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte := by
  obtain ⟨fn, _, source, _, node, hn, hf, _, hs, hm, hp⟩ := h
  exact ⟨node,hn,hf,hs.symm ▸ source.head_matches ir.todo hm,hp⟩

end ControlContext

#print axioms ControlContext.Node.head_matches
#print axioms ControlContext.Current.head
end Validator.Lower.FragmentV1
