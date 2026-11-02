import CheckCost.Lz4.Table
import Lz4W.Paths.OWords

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.OWords
open Validator Arm64 Lz4W Lz4W.Paths.O
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem input_listed : listed inputPath := by
  unfold listed
  simp only [array_lookup_eq]
  decide

#print axioms input_listed

theorem offset_listed : listed offsetPath := by
  unfold listed
  simp only [array_lookup_eq]
  decide

#print axioms offset_listed

theorem depart_listed : listed departPath := by
  unfold listed
  simp only [array_lookup_eq]
  decide

#print axioms depart_listed

theorem short_listed : listed shortPath := by
  unfold listed
  simp only [array_lookup_eq]
  decide

#print axioms short_listed

theorem capacity_listed : listed capacityPath := by
  unfold listed
  simp only [array_lookup_eq]
  decide

#print axioms capacity_listed

end CheckCost.Lz4.ArrayFacts.OWords
