import Layout.Dscan.SlicePF.Checks03

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_28 : chunk 28 = true := by decide +kernel
theorem chunk_29 : chunk 29 = true := by decide +kernel
theorem chunk_30 : chunk 30 = true := by decide +kernel
theorem chunk_31 : chunk 31 = true := by decide +kernel
theorem chunk_32 : chunk 32 = true := by decide +kernel
theorem chunk_33 : chunk 33 = true := by decide +kernel
theorem chunk_34 : chunk 34 = true := by decide +kernel

end Layout.Dscan.SlicePF
