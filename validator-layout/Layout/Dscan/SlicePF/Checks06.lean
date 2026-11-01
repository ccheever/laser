import Layout.Dscan.SlicePF.Checks05

-- [observed] Kernel checks on seven bounded chunks of the frozen final image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite checks bind instruction forms to encoded words.
namespace Layout.Dscan.SlicePF
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem chunk_42 : chunk 42 = true := by decide +kernel
theorem chunk_43 : chunk 43 = true := by decide +kernel
theorem chunk_44 : chunk 44 = true := by decide +kernel
theorem chunk_45 : chunk 45 = true := by decide +kernel
theorem chunk_46 : chunk 46 = true := by decide +kernel
theorem chunk_47 : chunk 47 = true := by decide +kernel
theorem chunk_48 : chunk 48 = true := by decide +kernel

end Layout.Dscan.SlicePF
