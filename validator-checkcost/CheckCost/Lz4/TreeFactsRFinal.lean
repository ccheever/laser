import CheckCost.Lz4.Tree
import Lz4W.Paths.RFinal

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.TreeFacts.RFinal
open Validator Arm64 Lz4W Lz4W.Paths.R
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem success_word : Image.instructions[243]? = some successSub := by
  rw [lookup_eq]
  rfl

#print axioms success_word

theorem success_ret_word : Image.instructions[244]? = some (.branchReg 30 true) := by
  rw [lookup_eq]
  rfl

#print axioms success_ret_word

end CheckCost.Lz4.TreeFacts.RFinal
