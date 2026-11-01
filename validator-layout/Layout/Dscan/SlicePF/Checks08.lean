import Layout.Dscan.SlicePF.Checks07

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_56 : chunk 56 = true := by decide +kernel
theorem chunk_57 : chunk 57 = true := by decide +kernel
theorem chunk_58 : chunk 58 = true := by decide +kernel
theorem chunk_59 : chunk 59 = true := by decide +kernel
theorem chunk_60 : chunk 60 = true := by decide +kernel
theorem chunk_61 : chunk 61 = true := by decide +kernel
theorem chunk_62 : chunk 62 = true := by decide +kernel

end Layout.Dscan.SlicePF
