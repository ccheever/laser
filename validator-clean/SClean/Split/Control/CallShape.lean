import SClean.Split.Control.CursorFacts

/-!
[inferred] Calls cannot occur inside a straight-line checked block. At a
block end, the separately checked child certificate supplies the child.
-- @ref LLP 0002.003#34-producers — discharge the nonempty call-successor premise from the finite graph.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal Position.source Position.target Position.point Position.kept

theorem Cursor.internal (cursor : Cursor) (inside : cursor.offset+1 < cursor.block.source.size) :
    Flow.internal cursor.index (Position.source cursor.index) = true := by
  have checked := cursor.flow.internal cursor.offset inside
  rw [Array.getElem?_eq_getElem cursor.within,Option.getD_some,cursor.source] at checked
  exact checked

theorem Cursor.call_child (cursor : Cursor) (offset : Addr)
    (source : Position.source cursor.index = .branch true offset) :
    ∃ child, Demand.child cursor.row.context cursor.row.index = some child := by
  have last : cursor.offset+1 = cursor.block.source.size := by
    have within := cursor.within
    by_cases internal : cursor.offset+1 < cursor.block.source.size
    · have impossible := cursor.internal internal
      rw [source] at impossible
      cases impossible
    · omega
  have inBlocks : cursor.blockIndex < BlockData.blocks.size := by rw [BlockCount.count]; exact cursor.blockBound
  have checked := Array.all_eq_true.mp call_children cursor.blockIndex inBlocks
  have found := Array.getElem?_eq_some_iff.mp cursor.blockFound
  rw [found.2] at checked
  unfold callChildCheck at checked
  rw [←cursor.last_index last,source] at checked
  change (Demand.child cursor.block.context cursor.index).isSome = true at checked
  rw [cursor.coordinates.1,cursor.coordinates.2]
  cases child : Demand.child cursor.block.context cursor.index with
  | none => rw [child] at checked; contradiction
  | some value => exact ⟨value,rfl⟩

#print axioms Cursor.call_child
end SClean.Split.Control
