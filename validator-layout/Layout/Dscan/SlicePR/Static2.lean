import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk20 : chunkCheck 20 = true := by decide +kernel
theorem chunk21 : chunkCheck 21 = true := by decide +kernel
theorem chunk22 : chunkCheck 22 = true := by decide +kernel
theorem chunk23 : chunkCheck 23 = true := by decide +kernel
theorem chunk24 : chunkCheck 24 = true := by decide +kernel
theorem chunk25 : chunkCheck 25 = true := by decide +kernel
theorem chunk26 : chunkCheck 26 = true := by decide +kernel
theorem chunk27 : chunkCheck 27 = true := by decide +kernel
theorem chunk28 : chunkCheck 28 = true := by decide +kernel
theorem chunk29 : chunkCheck 29 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
