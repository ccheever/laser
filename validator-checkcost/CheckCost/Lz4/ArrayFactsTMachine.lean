import CheckCost.Lz4.Table
import Lz4W.Paths.TMachine

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.TMachine
open Validator Arm64 Lz4W Lz4W.Paths.T
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem ops_word : ∀ j ∈ [136,137,138,139,140,141,142,152,153,154,205,206,207,208,209,
    210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,
    231,232,233], Image.instructions[j]? = some (ops j) := by
  simp only [array_lookup_eq]
  decide

#print axioms ops_word

end CheckCost.Lz4.ArrayFacts.TMachine
