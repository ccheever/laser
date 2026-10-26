import S4V2R.V2.DeployedImage

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pin exact code/pool extent and frame metadata.
namespace S4V2R.V2
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem shapeRecipeImage_entryOffset_literal : shapeRecipeImage.entryOffset = 0 := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_entryOffset_literal

theorem shapeRecipeImage_codeWords_literal : shapeRecipeImage.codeWords = 8246 := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_codeWords_literal

theorem shapeRecipeImage_codeBitmap_literal : shapeRecipeImage.codeBitmap = List.replicate 8246 true ++ List.replicate 78 false := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_codeBitmap_literal

theorem shapeRecipeImage_poolOffsets_literal : shapeRecipeImage.poolOffsets = [⟨"$threshold", 32984, 309⟩] := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_poolOffsets_literal

theorem shapeRecipeImage_frameBytes_literal : shapeRecipeImage.frameBytes = 25904 := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_frameBytes_literal

theorem shapeRecipeImage_frameAlign_literal : shapeRecipeImage.frameAlign = 16 := by
  rw [shapeRecipeImage_eq]
  snapshot_rfl
#print axioms shapeRecipeImage_frameAlign_literal

end S4V2R.V2
