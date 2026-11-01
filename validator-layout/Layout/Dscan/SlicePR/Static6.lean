import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk60 : chunkCheck 60 = true := by decide +kernel
theorem chunk61 : chunkCheck 61 = true := by decide +kernel
theorem chunk62 : chunkCheck 62 = true := by decide +kernel
theorem chunk63 : chunkCheck 63 = true := by decide +kernel
theorem chunk64 : chunkCheck 64 = true := by decide +kernel
theorem chunk65 : chunkCheck 65 = true := by decide +kernel
theorem chunk66 : chunkCheck 66 = true := by decide +kernel
theorem chunk67 : chunkCheck 67 = true := by decide +kernel
theorem chunk68 : chunkCheck 68 = true := by decide +kernel
theorem chunk69 : chunkCheck 69 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
