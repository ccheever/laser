import SClean.PureChunksComplete
import SClean.SafetyChunksComplete

/-!
[inferred] Every source PC has checked compiler restrictions and store
retention. The kernel-proved chunk interfaces cover all 8,985 source code
words, including the final partial chunk.
-- @ref LLP 0002.003#34-producers — make actual per-position side conditions available to generic simulation rows.
-/
namespace SClean.InstructionRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem pure_form (index : Nat) (bound : index < 8985) : PureForms.rowCheck index = true := by
  have chunkBound : index/64 < 141 := by omega
  have checked := PureChunksComplete.checked (index/64) chunkBound
  unfold PureForms.blockCheck at checked
  have offsetBound : index%64 < (Array.range (min 64 (8985-64*(index/64)))).size := by simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (index%64) offsetBound
  rw [Array.getElem_range] at row
  have same : 64*(index/64)+index%64 = index := by omega
  simpa only [same] using row

theorem source_form (index : Nat) (bound : index < 8985) : PureForms.check (Position.source index) = true := by
  have checked := pure_form index bound
  simp only [PureForms.rowCheck,Bool.and_eq_true] at checked
  exact checked.1

theorem target_form (index : Nat) (bound : index < 8985) (retained : Position.kept index = true) :
    PureForms.check (Position.target (Position.point index)) = true := by
  have checked := pure_form index bound
  simp only [PureForms.rowCheck,retained,Bool.not_true,Bool.false_or,Bool.and_eq_true] at checked
  exact checked.2

theorem safety (index : Nat) (bound : index < 8985) : SafetyShape.rowCheck index = true := by
  have chunkBound : index/64 < 141 := by omega
  have checked := SafetyChunksComplete.checked (index/64) chunkBound
  unfold SafetyShape.blockCheck at checked
  have offsetBound : index%64 < (Array.range (min 64 (8985-64*(index/64)))).size := by simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (index%64) offsetBound
  rw [Array.getElem_range] at row
  have same : 64*(index/64)+index%64 = index := by omega
  simpa only [same] using row

#print axioms pure_form
#print axioms safety
end SClean.InstructionRows
