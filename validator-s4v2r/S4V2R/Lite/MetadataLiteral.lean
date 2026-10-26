import S4V2R.Lite.DeployedImage

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pin exact code/pool extent and frame metadata.
namespace S4V2R.Lite
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem liteRecipeImage_entryOffset_literal : liteRecipeImage.entryOffset = 0 := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_entryOffset_literal

theorem liteRecipeImage_codeWords_literal : liteRecipeImage.codeWords = 9645 := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_codeWords_literal

theorem liteRecipeImage_codeBitmap_literal : liteRecipeImage.codeBitmap = List.replicate 9645 true ++ List.replicate 78 false := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_codeBitmap_literal

theorem liteRecipeImage_poolOffsets_literal : liteRecipeImage.poolOffsets = [⟨"$threshold", 38580, 309⟩] := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_poolOffsets_literal

theorem liteRecipeImage_frameBytes_literal : liteRecipeImage.frameBytes = 25904 := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_frameBytes_literal

theorem liteRecipeImage_frameAlign_literal : liteRecipeImage.frameAlign = 16 := by
  rw [liteRecipeImage_eq]
  snapshot_rfl
#print axioms liteRecipeImage_frameAlign_literal

end S4V2R.Lite
