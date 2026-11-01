import Layout.Dscan.SliceS.Replay

/-! [observed] Slice S proves exactly the frozen SourceSlice proposition.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — reuse the proved source replay through the fixed pairing boundary.
-/
namespace Layout.Dscan.SliceS
set_option autoImplicit false
set_option Elab.async false

theorem proof : SourceSlice := by
  intro c checked e p ir o started source
  exact replay p checked ir o started source

#print axioms proof
end Layout.Dscan.SliceS
