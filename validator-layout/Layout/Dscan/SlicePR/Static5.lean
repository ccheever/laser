import Layout.Dscan.SlicePR.StaticDefs

/-! [observed] Kernel-checked final-image chunks.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

theorem chunk50 : chunkCheck 50 = true := by decide +kernel
theorem chunk51 : chunkCheck 51 = true := by decide +kernel
theorem chunk52 : chunkCheck 52 = true := by decide +kernel
theorem chunk53 : chunkCheck 53 = true := by decide +kernel
theorem chunk54 : chunkCheck 54 = true := by decide +kernel
theorem chunk55 : chunkCheck 55 = true := by decide +kernel
theorem chunk56 : chunkCheck 56 = true := by decide +kernel
theorem chunk57 : chunkCheck 57 = true := by decide +kernel
theorem chunk58 : chunkCheck 58 = true := by decide +kernel
theorem chunk59 : chunkCheck 59 = true := by decide +kernel

end Layout.Dscan.SlicePR.Static
