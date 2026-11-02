import CheckCost.Lz4.Table
import Lz4W.Machine.ABI

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.ABI
open Validator Arm64 Lz4W Lz4W.Machine
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem image_formABI : Image.instructions.all (fun i => decide (FormABI i)) = true := by
  rw [← table_eq]
  decide

#print axioms image_formABI

end CheckCost.Lz4.ArrayFacts.ABI
