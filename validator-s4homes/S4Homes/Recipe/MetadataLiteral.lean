import S4Homes.Recipe.DeployedImage

/-!
[observed] These equalities pin every serialized Image metadata field to concrete
values, independently of the exporter's execution. `check_literal.py` reads these
theorem statements and `Literal.lean`, then checks both deployed export files.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind deployment metadata to the kernel-checked image.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe

set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem lexerImage_entryOffset_literal : lexerImage.entryOffset = 0 := by
  rw [lexerImage_eq]
  snapshot_rfl

theorem lexerImage_codeWords_literal : lexerImage.codeWords = 9946 := by
  rw [lexerImage_eq]
  snapshot_rfl

theorem lexerImage_codeBitmap_literal : lexerImage.codeBitmap =
    List.replicate 9946 true ++ List.replicate 78 false := by
  rw [lexerImage_eq]
  snapshot_rfl

theorem lexerImage_poolOffsets_literal : lexerImage.poolOffsets =
    [⟨"$threshold", 39784, 309⟩] := by
  rw [lexerImage_eq]
  snapshot_rfl

theorem lexerImage_frameBytes_literal : lexerImage.frameBytes = 25904 := by
  rw [lexerImage_eq]
  snapshot_rfl

theorem lexerImage_frameAlign_literal : lexerImage.frameAlign = 16 := by
  rw [lexerImage_eq]
  snapshot_rfl

#print axioms lexerImage_entryOffset_literal
#print axioms lexerImage_codeWords_literal
#print axioms lexerImage_codeBitmap_literal
#print axioms lexerImage_poolOffsets_literal
#print axioms lexerImage_frameBytes_literal
#print axioms lexerImage_frameAlign_literal

end Validator.Lower.FragmentV1.S4Homes.Recipe
