import SClean.SourceDemandComplete
import SClean.RowCoverageComplete

/-!
[inferred] Every in-range source control coordinate retrieves a real checked
row, with that exact context and instruction index. Chunk and frame shapes
are kernel-derived from the literal proposal; no Python lookup is assumed.
-- @ref LLP 0002.003#34-producers — give the complete source demand graph a total typed lookup interface.
-/
namespace SClean.SourceRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal

theorem chunk (index : Nat) (bound : index < 135) : ∃ rows, Demand.proposal.rows[index]? = some rows ∧ rows.size = min 64 (8625-64*index) := by
  have checked := RowCoverage.rows
  simp only [RowCoverage.rowsShape,Bool.and_eq_true,decide_eq_true_eq] at checked
  have size := Array.all_eq_true.mp checked.2 index (by simpa using bound)
  rw [Array.getElem_range] at size
  have arrayBound : index < Demand.proposal.rows.size := by rw [checked.1]; exact bound
  exact ⟨Demand.proposal.rows[index],Array.getElem?_eq_getElem arrayBound,by simpa only [Array.getElem?_eq_getElem arrayBound,Option.getD_some,decide_eq_true_eq] using size⟩

theorem stored (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop) :
    ∃ (chunkIndex offset : Nat) (rows : Array Demand.Row) (within : offset < rows.size), chunkIndex < 135 ∧ Demand.proposal.rows[chunkIndex]? = some rows ∧
      Demand.rowAt context index = rows[offset]'within ∧
      chunkIndex = ((Demand.frame context).first+index-(Demand.frame context).entry)/64 ∧
      offset = ((Demand.frame context).first+index-(Demand.frame context).entry)%64 := by
  have covered := RowCoverageComplete.checked context contextBound
  simp only [RowCoverage.frameShape,Bool.and_eq_true,decide_eq_true_eq] at covered
  let position := (Demand.frame context).first+index-(Demand.frame context).entry
  have positionBound : position < 8625 := by dsimp [position]; omega
  have chunkBound : position/64 < 135 := by omega
  obtain ⟨rows,found,size⟩ := chunk (position/64) chunkBound
  have rowBound : position%64 < rows.size := by rw [size]; omega
  refine ⟨position/64,position%64,rows,rowBound,chunkBound,found,?_,rfl,rfl⟩
  unfold Demand.rowAt
  change (Demand.proposal.rows[position/64]?.getD #[])[position%64]?.getD default = _
  rw [found]
  simp only [Option.getD_some,Array.getElem?_eq_getElem rowBound]

theorem row (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop) :
    (Demand.rowAt context index).context = context ∧ (Demand.rowAt context index).index = index ∧
      Demand.rowCheck (Demand.rowAt context index) (Position.source index) = true := by
  have covered := RowCoverageComplete.checked context contextBound
  simp only [RowCoverage.frameShape,Bool.and_eq_true,decide_eq_true_eq] at covered
  have offsetBound : index-(Demand.frame context).entry < (Demand.frame context).stop-(Demand.frame context).entry := by omega
  have coordinates := Array.all_eq_true.mp covered.2 (index-(Demand.frame context).entry) (by simpa using offsetBound)
  rw [Array.getElem_range] at coordinates
  have restore : (Demand.frame context).entry+(index-(Demand.frame context).entry) = index := by omega
  simp only [restore,decide_eq_true_eq] at coordinates
  let position := (Demand.frame context).first+index-(Demand.frame context).entry
  have positionBound : position < 8625 := by dsimp [position]; omega
  have chunkBound : position/64 < 135 := by omega
  obtain ⟨rows,found,size⟩ := chunk (position/64) chunkBound
  have rowBound : position%64 < rows.size := by rw [size]; omega
  have lookup : Demand.rowAt context index = rows[position%64] := by
    unfold Demand.rowAt
    change (Demand.proposal.rows[position/64]?.getD #[])[position%64]?.getD default = _
    rw [found]
    simp only [Option.getD_some,Array.getElem?_eq_getElem rowBound]
  have checked := SourceDemandComplete.checked (position/64) chunkBound
  unfold Demand.blockCheck at checked
  rw [found] at checked
  have actual := Array.all_eq_true.mp checked (position%64) rowBound
  rw [←lookup,coordinates.2] at actual
  exact ⟨coordinates.1,coordinates.2,actual⟩

#print axioms row
end SClean.SourceRows
