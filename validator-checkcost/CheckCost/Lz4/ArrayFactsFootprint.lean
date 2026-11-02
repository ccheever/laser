import CheckCost.Lz4.Table
import Lz4W.Machine.Dependence

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.Footprint
open Validator Arm64 Lz4W Lz4W.Machine
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem image_footprint_form :
    Image.instructions.all (fun i => decide (FootprintForm i)) = true := by
  rw [← table_eq]
  decide

#print axioms image_footprint_form

end CheckCost.Lz4.ArrayFacts.Footprint
