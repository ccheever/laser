import CheckCost.Lz4.Table
import Lz4W.Image

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.Image
open Validator Arm64 Lz4W Lz4W.Image
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem decodes : words.map Arm64.decode = instructions.map some := by
  rw [← table_eq]
  exact decoded_eq

#print axioms decodes

theorem size_instructions : instructions.length = 250 := by
  rw [← table_eq]
  rfl

#print axioms size_instructions

end CheckCost.Lz4.ArrayFacts.Image
