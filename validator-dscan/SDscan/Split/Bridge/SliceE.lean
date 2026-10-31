import SDscan.Split.Bridge.SliceE.Endpoint

/-! [observed] Slice E exports exactly the frozen endpoint task type.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the complete endpoint theorem's trusted axioms.
-/
namespace SDscan.Split.Bridge

theorem e_slice : ESlice := SliceE.proof

#print axioms SliceE.shape_endpoint
#print axioms SliceE.exit_callee_demand
#print axioms SliceE.entry_register
#print axioms SliceE.entry_stack
#print axioms SliceE.entry_vector
#print axioms SliceE.proof
#print axioms e_slice

end SDscan.Split.Bridge
