import Layout.Dscan.SlicePF.Checks04

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_35 : chunk 35 = true := by decide +kernel
theorem chunk_36 : chunk 36 = true := by decide +kernel
theorem chunk_37 : chunk 37 = true := by decide +kernel
theorem chunk_38 : chunk 38 = true := by decide +kernel
theorem chunk_39 : chunk 39 = true := by decide +kernel
theorem chunk_40 : chunk 40 = true := by decide +kernel
theorem chunk_41 : chunk 41 = true := by decide +kernel

end Layout.Dscan.SlicePF
