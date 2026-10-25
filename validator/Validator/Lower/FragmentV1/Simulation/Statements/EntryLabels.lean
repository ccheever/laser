import Validator.Lower.FragmentV1.Simulation.Statements.GlobalNodes

/-!
[inferred] Adjacent symbolic labels resolve to equal actual node entry bytes.
This is a syntactic image fact used by zero-instruction administrative steps.
-- @ref LLP 0002.003#34-producers — transport adjacent builder labels through global node resolution.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate

theorem adjacent_nodes {image : Image} (stream : Stream image) (first second : SymbolicNode)
    (hf : first ∈ stream.symbolic.nodes) (hs : second ∈ stream.symbolic.nodes)
    (before after : List Item)
    (items : stream.symbolic.items = before ++ .label first.startLabel :: .label second.startLabel :: after) :
    ∃ left right, left ∈ image.nodes ∧ right ∈ image.nodes ∧
      resolveNode stream.labels first = .ok left ∧ resolveNode stream.labels second = .ok right ∧
      left.code.startByte = right.code.startByte := by
  obtain ⟨left, hl, rl⟩ := mapM_source (resolveNode stream.labels) stream.nodes hf
  obtain ⟨right, hr, rr⟩ := mapM_source (resolveNode stream.labels) stream.nodes hs
  have gathered := stream.gathered
  rw [items] at gathered
  obtain ⟨prior, start, hp, ht⟩ := gatherLabels_split (head := before) gathered
  have hw := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty hp).1
  have same := gatherLabels_consecutive hw ht
  exact ⟨left, right, hl, hr, rl, rr,
    Option.some.inj ((resolveNode_start rl).symm.trans (same.trans (resolveNode_start rr)))⟩

#print axioms adjacent_nodes
end Validator.Lower.FragmentV1.Simulation.Statements
