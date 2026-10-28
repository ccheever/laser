import SClean.ReadChunksComplete

/-!
[inferred] The complete bounded read certificate yields an exact instruction
identity at every actual retained target load. Memory-safety transport can
therefore use its genuine source event and independent initialization invariant.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — consume read-schedule checking through a total kernel-derived interface.
-/
namespace SClean.ReadShapeSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem checked (index : Nat) (bound : index < 8985) : ReadShape.rowCheck index = true := by
  have chunkBound : index/64 < 141 := by omega
  have checked := ReadChunksComplete.checked (index/64) chunkBound
  unfold ReadShape.blockCheck at checked
  have offsetBound : index%64 < (Array.range (min 64 (8985-64*(index/64)))).size := by simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (index%64) offsetBound
  rw [Array.getElem_range] at row
  have same : 64*(index/64)+index%64 = index := by omega
  simpa only [same] using row

theorem retained (index : Nat) (bound : index < 8985) (kept : Position.kept index = true)
    (load : ReadShape.reads (Position.target (Position.point index)) = true) :
    Position.target (Position.point index) = Position.source index := by
  have checked := checked index bound
  simpa only [ReadShape.rowCheck,kept,load,Bool.not_true,Bool.false_or,decide_eq_true_eq] using checked

#print axioms retained
end SClean.ReadShapeSound
