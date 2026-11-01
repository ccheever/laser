import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk40 : chunkCheck 40 = true := by decide +kernel
theorem chunk41 : chunkCheck 41 = true := by decide +kernel
theorem chunk42 : chunkCheck 42 = true := by decide +kernel
theorem chunk43 : chunkCheck 43 = true := by decide +kernel
theorem chunk44 : chunkCheck 44 = true := by decide +kernel
theorem chunk45 : chunkCheck 45 = true := by decide +kernel
theorem chunk46 : chunkCheck 46 = true := by decide +kernel
theorem chunk47 : chunkCheck 47 = true := by decide +kernel
theorem chunk48 : chunkCheck 48 = true := by decide +kernel
theorem chunk49 : chunkCheck 49 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
