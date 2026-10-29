import STune.Split.Safety.Complete
import SClean.Split.Control.Trace

/-! [inferred] Actual clean traversal cursors select precisely the checked
contextual rows. No coordinate, coverage, or live-set claim is assumed.
-- @ref LLP 0002.003#34-producers — connect certificate lookups to actual checked graph cursors.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

abbrev Cursor := SClean.Split.Control.Cursor

def Cursor.demand (cursor : Cursor) := Local.rowAt cursor.block.context cursor.index

theorem Cursor.local_checked (cursor : Cursor) : Local.rowCheck cursor.row = true := by
  obtain ⟨chunk,position,rows,within,chunkBound,found,lookup,_,_⟩ :=
    SClean.SourceRows.stored cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1
  have checked := Local.chunks chunk chunkBound
  unfold Local.chunkCheck at checked
  rw [found] at checked
  have row := Array.all_eq_true.mp checked position within
  simp only [Option.getD_some] at row
  rw [←lookup] at row
  exact row

theorem Cursor.forms_checked (cursor : Cursor) : Forms.row cursor.row = true := by
  obtain ⟨chunk,position,rows,within,chunkBound,found,lookup,_,_⟩ :=
    SClean.SourceRows.stored cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1
  have checked := Forms.rows chunk chunkBound
  unfold Forms.rowChunk at checked
  rw [found] at checked
  have row := Array.all_eq_true.mp checked position within
  simp only [Option.getD_some] at row
  rw [←lookup] at row
  exact row

theorem Forms.checked (index : Nat) (bound : index < 8985) : Forms.site index = true := by
  have chunk := Forms.sites (index/64) (by omega)
  have offset : index%64 < min 64 (8985-64*(index/64)) := by omega
  have row := Array.all_eq_true.mp chunk (index%64) (by simpa using offset)
  rw [Array.getElem_range,show 64*(index/64)+index%64 = index by omega] at row
  exact row

theorem Replay.checked (index : Nat) (bound : index < 901) : Replay.check index = true := by
  have chunk := Replay.chunks (index/8) (by omega)
  have offset : index%8 < min 8 (901-8*(index/8)) := by omega
  have row := Array.all_eq_true.mp chunk (index%8) (by simpa using offset)
  rw [Array.getElem_range,show 8*(index/8)+index%8 = index by omega] at row
  exact row

def RegisterBounds (registers : List Nat) : Prop :=
  ∀ q ∈ registers, q < 34 ∧ q ≠ 30 ∧ q ≠ 31

def MemoryBounds (slots : List Nat) : Prop :=
  ∀ offset ∈ slots, offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SClean.Links.proposal.links

structure RowFacts (node : SClean.Demand.Row) : Prop where
  owner : (Local.rowAt node.context node.index).owner < 901
  block : let row := Local.rowAt node.context node.index
    let block := SClean.BlockData.blocks[row.owner]?.getD default
    block.context = node.context ∧ block.start ≤ node.index ∧ node.index < block.stop
  sourceNeeds : let row := Local.rowAt node.context node.index
    ∀ q ∈ (Local.required row.owner node.index row.sourceOut row.targetOut row.memoryOut).1, q ∈ row.sourceLive
  targetNeeds : let row := Local.rowAt node.context node.index
    ∀ q ∈ (Local.required row.owner node.index row.sourceOut row.targetOut row.memoryOut).2.1, q ∈ row.targetLive
  memoryNeeds : let row := Local.rowAt node.context node.index
    ∀ q ∈ (Local.required row.owner node.index row.sourceOut row.targetOut row.memoryOut).2.2, q ∈ row.memoryLive
  sourceBounds : RegisterBounds (Local.rowAt node.context node.index).sourceLive
  targetBounds : RegisterBounds (Local.rowAt node.context node.index).targetLive
  memoryBounds : MemoryBounds (Local.rowAt node.context node.index).memoryLive
  sourceOutBounds : RegisterBounds (Local.rowAt node.context node.index).sourceOut
  targetOutBounds : RegisterBounds (Local.rowAt node.context node.index).targetOut
  memoryOutBounds : MemoryBounds (Local.rowAt node.context node.index).memoryOut
  edges : ∀ next ∈ node.successors,
    (∀ q ∈ (Local.rowAt next.1 next.2).sourceLive, q ∈ (Local.rowAt node.context node.index).sourceOut) ∧
    (∀ q ∈ (Local.rowAt next.1 next.2).targetLive, q ∈ (Local.rowAt node.context node.index).targetOut) ∧
    (∀ q ∈ (Local.rowAt next.1 next.2).memoryLive, q ∈ (Local.rowAt node.context node.index).memoryOut)

theorem row_facts (node : SClean.Demand.Row) (checked : Local.rowCheck node = true) : RowFacts node := by
  simp only [Local.rowCheck,Bool.and_eq_true,and_assoc] at checked
  obtain ⟨owner,sourceNeed,targetNeed,memoryNeed,sourceBound,targetBound,memoryBound,
    sourceOutBound,targetOutBound,memoryOutBound,edges⟩ := checked
  have coordinates := of_decide_eq_true owner
  refine ⟨coordinates.1,coordinates.2,?_,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  · simpa only [Local.subset,List.all_eq_true,decide_eq_true_eq] using sourceNeed
  · simpa only [Local.subset,List.all_eq_true,decide_eq_true_eq] using targetNeed
  · simpa only [Local.subset,List.all_eq_true,decide_eq_true_eq] using memoryNeed
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp sourceBound q member)
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp targetBound q member)
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp memoryBound q member)
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp sourceOutBound q member)
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp targetOutBound q member)
  · exact fun q member => of_decide_eq_true (List.all_eq_true.mp memoryOutBound q member)
  · intro next member
    have edge := List.all_eq_true.mp edges next member
    simpa only [Bool.and_eq_true,Local.subset,List.all_eq_true,decide_eq_true_eq,and_assoc] using edge

theorem Cursor.facts (cursor : Cursor) : RowFacts cursor.row := row_facts cursor.row cursor.local_checked

theorem Cursor.replay (cursor : Cursor) :
    (Local.tuneBlock cursor.block).claims.all (fun claim => decide (claim.1 < 31 ∧ claim.2 < 14)) = true ∧
    (if cursor.block.start = 0 then (Local.tuneBlock cursor.block).claims.isEmpty && (Local.tuneBlock cursor.block).flagsEqual else true) = true ∧
    (List.range (cursor.block.stop-cursor.block.start)).all (fun offset =>
      (Local.rowAt cursor.block.context (cursor.block.start+offset)).owner == cursor.blockIndex) = true ∧
    ∃ final, Replay.execute cursor.block = some final ∧ Replay.output cursor.block (Replay.interpret final) = true := by
  have checked := Replay.checked cursor.blockIndex cursor.blockBound
  unfold Replay.check at checked
  rw [cursor.blockFound] at checked
  simp only [Option.getD_some,Bool.and_eq_true,and_assoc] at checked
  obtain ⟨claims,root,_coordinates,owners,run⟩ := checked
  refine ⟨claims,root,owners,?_⟩
  cases found : Replay.execute cursor.block with
  | none => rw [found] at run; contradiction
  | some final => exact ⟨final,rfl,by simpa only [found] using run⟩

theorem Cursor.owner (cursor : Cursor) : cursor.demand.owner = cursor.blockIndex := by
  have owners := cursor.replay.2.2.1
  have size := (SClean.BlockShapeSound.sizes cursor.block cursor.shape).1
  have within := cursor.within
  have member : cursor.offset ∈ List.range (cursor.block.stop-cursor.block.start) := List.mem_range.mpr (by omega)
  exact beq_iff_eq.mp (List.all_eq_true.mp owners cursor.offset member)

theorem union_member_left (left right : List Nat) (q : Nat) (member : q ∈ left) : q ∈ Local.union left right := by
  simpa only [Local.union,List.mem_eraseDups,List.mem_append] using Or.inl (b := q ∈ right) member

theorem union_member_right (left right : List Nat) (q : Nat) (member : q ∈ right) : q ∈ Local.union left right := by
  simpa only [Local.union,List.mem_eraseDups,List.mem_append] using Or.inr (a := q ∈ left) member

end STune.Split.Safety
