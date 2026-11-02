import CheckCost.Lz4.Table
import Lz4W.Paths.XTrace

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.XTrace
open Validator Arm64 Lz4W Lz4W.Paths.X
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem xInstr_word (j : Nat) (h : j ∈ xWords) :
    Image.instructions[j]? = some (xInstr j) := by
  rw [array_lookup_eq]
  simp only [xWords, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at h
  rcases h with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

#print axioms xInstr_word

end CheckCost.Lz4.ArrayFacts.XTrace
