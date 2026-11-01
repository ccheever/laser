import Layout.Dscan.SlicePF.Checks08

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_63 : chunk 63 = true := by decide +kernel
theorem chunk_64 : chunk 64 = true := by decide +kernel
theorem chunk_65 : chunk 65 = true := by decide +kernel
theorem chunk_66 : chunk 66 = true := by decide +kernel
theorem chunk_67 : chunk 67 = true := by decide +kernel
theorem chunk_68 : chunk 68 = true := by decide +kernel
theorem chunk_69 : chunk 69 = true := by decide +kernel

end Layout.Dscan.SlicePF
