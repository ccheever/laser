import CheckCost.Lz4.Table
import Lz4W.Paths.WMachine

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.WMachine
open Validator Arm64 Lz4W Lz4W.Paths.W
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem code_word (j : Nat) (hj : j ∈ words) : Image.instructions[j]? = some (code j) := by
  rw [array_lookup_eq]
  simp only [words, List.mem_cons, List.not_mem_nil, or_false] at hj
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

#print axioms code_word

end CheckCost.Lz4.ArrayFacts.WMachine
