import CheckCost.Lz4.Table
import Lz4W.Paths.RWords

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.RWords
open Validator Arm64 Lz4W Lz4W.Paths.R
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem end_cmp_word : Image.instructions[236]? = some endCmp := by
  rw [array_lookup_eq]
  rfl

#print axioms end_cmp_word

theorem end_branch_word : Image.instructions[237]? = some endBranch := by
  rw [array_lookup_eq]
  rfl

#print axioms end_branch_word

theorem lit_cmp_word : Image.instructions[238]? = some litCmp := by
  rw [array_lookup_eq]
  rfl

#print axioms lit_cmp_word

theorem lit_branch_word : Image.instructions[239]? = some litBranch := by
  rw [array_lookup_eq]
  rfl

#print axioms lit_branch_word

theorem dist_sub_word : Image.instructions[240]? = some distSub := by
  rw [array_lookup_eq]
  rfl

#print axioms dist_sub_word

theorem dist_cmp_word : Image.instructions[241]? = some distCmp := by
  rw [array_lookup_eq]
  rfl

#print axioms dist_cmp_word

theorem dist_branch_word : Image.instructions[242]? = some distBranch := by
  rw [array_lookup_eq]
  rfl

#print axioms dist_branch_word

end CheckCost.Lz4.ArrayFacts.RWords
