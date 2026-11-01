import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk10 : chunkCheck 10 = true := by decide +kernel
theorem chunk11 : chunkCheck 11 = true := by decide +kernel
theorem chunk12 : chunkCheck 12 = true := by decide +kernel
theorem chunk13 : chunkCheck 13 = true := by decide +kernel
theorem chunk14 : chunkCheck 14 = true := by decide +kernel
theorem chunk15 : chunkCheck 15 = true := by decide +kernel
theorem chunk16 : chunkCheck 16 = true := by decide +kernel
theorem chunk17 : chunkCheck 17 = true := by decide +kernel
theorem chunk18 : chunkCheck 18 = true := by decide +kernel
theorem chunk19 : chunkCheck 19 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
