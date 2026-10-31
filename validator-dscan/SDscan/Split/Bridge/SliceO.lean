import SDscan.Split.Bridge.SliceO.Ordinary

/-! [inferred] Row O supplies exactly the frozen entry and ordinary-step
fields, conditional only on the supplied shape policy.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the complete frozen slice.
-/
namespace SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem o_slice : OSlice := ⟨SliceO.initial,SliceO.ordinary⟩

#print axioms SliceO.initial
#print axioms SliceO.ordinary
#print axioms o_slice
end SDscan.Split.Bridge
