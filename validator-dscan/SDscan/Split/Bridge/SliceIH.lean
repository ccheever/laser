import SDscan.Split.Bridge.SliceIH.Step

/-! [observed] Audit of the exact frozen I-helper slice.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the complete slice type and trusted axioms.
-/
namespace SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem ihelper_slice : IHelperSlice := by
  intro c slots _good _policy head instruction tail target split related pc
  exact SliceIH.helper_advance c slots head instruction tail target split related pc

#print axioms ihelper_slice
end SDscan.Split.Bridge
