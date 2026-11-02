import CheckCost.Lz4.Table
import Lz4W.Machine.Refusal

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.Refusal
open Validator Arm64 Lz4W Lz4W.Machine
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem fail_word : Image.instructions[234]? = some failMove := by
  rw [array_lookup_eq]
  rfl

#print axioms fail_word

theorem fail_ret_word : Image.instructions[235]? = some (.branchReg 30 true) := by
  rw [array_lookup_eq]
  rfl

#print axioms fail_ret_word

end CheckCost.Lz4.ArrayFacts.Refusal
