import Layout.Dscan.SlicePF.Checks00

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_7 : chunk 7 = true := by decide +kernel
theorem chunk_8 : chunk 8 = true := by decide +kernel
theorem chunk_9 : chunk 9 = true := by decide +kernel
theorem chunk_10 : chunk 10 = true := by decide +kernel
theorem chunk_11 : chunk 11 = true := by decide +kernel
theorem chunk_12 : chunk 12 = true := by decide +kernel
theorem chunk_13 : chunk 13 = true := by decide +kernel

end Layout.Dscan.SlicePF
