import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.SliceP.Shape

/-! [observed] The exact frozen P slice, with no open slice hypothesis.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the complete shape policy against its frozen task type.
-/
namespace SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem p_slice : PSlice := SliceP.shaped_policy

#print p_slice
#print axioms p_slice
#print axioms quote_qload_public
end SDscan.Split.Bridge
