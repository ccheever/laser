import Layout.Dscan.SlicePF.Checks01

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_14 : chunk 14 = true := by decide +kernel
theorem chunk_15 : chunk 15 = true := by decide +kernel
theorem chunk_16 : chunk 16 = true := by decide +kernel
theorem chunk_17 : chunk 17 = true := by decide +kernel
theorem chunk_18 : chunk 18 = true := by decide +kernel
theorem chunk_19 : chunk 19 = true := by decide +kernel
theorem chunk_20 : chunk 20 = true := by decide +kernel

end Layout.Dscan.SlicePF
