import S4Homes.R3.Control.Stream

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements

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
end Validator.Lower.FragmentV1.S4Homes.R3.Control
