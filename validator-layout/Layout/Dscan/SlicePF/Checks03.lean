import Layout.Dscan.SlicePF.Checks02

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_21 : chunk 21 = true := by decide +kernel
theorem chunk_22 : chunk 22 = true := by decide +kernel
theorem chunk_23 : chunk 23 = true := by decide +kernel
theorem chunk_24 : chunk 24 = true := by decide +kernel
theorem chunk_25 : chunk 25 = true := by decide +kernel
theorem chunk_26 : chunk 26 = true := by decide +kernel
theorem chunk_27 : chunk 27 = true := by decide +kernel

end Layout.Dscan.SlicePF
