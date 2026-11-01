import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk0 : chunkCheck 0 = true := by decide +kernel
theorem chunk1 : chunkCheck 1 = true := by decide +kernel
theorem chunk2 : chunkCheck 2 = true := by decide +kernel
theorem chunk3 : chunkCheck 3 = true := by decide +kernel
theorem chunk4 : chunkCheck 4 = true := by decide +kernel
theorem chunk5 : chunkCheck 5 = true := by decide +kernel
theorem chunk6 : chunkCheck 6 = true := by decide +kernel
theorem chunk7 : chunkCheck 7 = true := by decide +kernel
theorem chunk8 : chunkCheck 8 = true := by decide +kernel
theorem chunk9 : chunkCheck 9 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
