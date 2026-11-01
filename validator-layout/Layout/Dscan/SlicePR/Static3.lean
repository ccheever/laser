import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk30 : chunkCheck 30 = true := by decide +kernel
theorem chunk31 : chunkCheck 31 = true := by decide +kernel
theorem chunk32 : chunkCheck 32 = true := by decide +kernel
theorem chunk33 : chunkCheck 33 = true := by decide +kernel
theorem chunk34 : chunkCheck 34 = true := by decide +kernel
theorem chunk35 : chunkCheck 35 = true := by decide +kernel
theorem chunk36 : chunkCheck 36 = true := by decide +kernel
theorem chunk37 : chunkCheck 37 = true := by decide +kernel
theorem chunk38 : chunkCheck 38 = true := by decide +kernel
theorem chunk39 : chunkCheck 39 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
