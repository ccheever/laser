import Layout.Dscan.SlicePF.Static

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_0 : chunk 0 = true := by decide +kernel
theorem chunk_1 : chunk 1 = true := by decide +kernel
theorem chunk_2 : chunk 2 = true := by decide +kernel
theorem chunk_3 : chunk 3 = true := by decide +kernel
theorem chunk_4 : chunk 4 = true := by decide +kernel
theorem chunk_5 : chunk 5 = true := by decide +kernel
theorem chunk_6 : chunk 6 = true := by decide +kernel

end Layout.Dscan.SlicePF
