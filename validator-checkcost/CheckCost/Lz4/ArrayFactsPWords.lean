import CheckCost.Lz4.Table
import Lz4W.Paths.PWords

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.PWords
open Validator Arm64 Lz4W Lz4W.Paths.P
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem pwords_checked :
    pindices.all (fun j => decide (Image.instructions[j]? = some (pword j))) = true := by
  simp only [array_lookup_eq]
  decide

#print axioms pwords_checked

end CheckCost.Lz4.ArrayFacts.PWords
