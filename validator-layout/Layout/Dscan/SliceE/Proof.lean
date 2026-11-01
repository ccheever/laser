import Layout.Dscan.SliceE.Endpoint

/-! [observed] Slice E exports exactly the frozen endpoint proposition.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — print the final endpoint theorem's complete axiom inventory.
-/
namespace Layout.Dscan.SliceE
set_option autoImplicit false
set_option Elab.async false

theorem proof : EndpointSlice := endpoint

#print axioms proof
end Layout.Dscan.SliceE
