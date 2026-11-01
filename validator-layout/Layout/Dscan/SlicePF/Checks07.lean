import Layout.Dscan.SlicePF.Checks06

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_49 : chunk 49 = true := by decide +kernel
theorem chunk_50 : chunk 50 = true := by decide +kernel
theorem chunk_51 : chunk 51 = true := by decide +kernel
theorem chunk_52 : chunk 52 = true := by decide +kernel
theorem chunk_53 : chunk 53 = true := by decide +kernel
theorem chunk_54 : chunk 54 = true := by decide +kernel
theorem chunk_55 : chunk 55 = true := by decide +kernel

end Layout.Dscan.SlicePF
