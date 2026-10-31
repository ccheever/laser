import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.SliceX1.Ordinary
import SDscan.Split.Bridge.SliceX1.Terminal

/-! [inferred] The exact frozen X1 slice, with no additional premises.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the ordinary and terminal image-2-to-3 footprint bridge.
-/
namespace SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem x1_slice : X1Slice := ⟨SliceX1.ordinary,SliceX1.terminal⟩

#print axioms SliceX1.ordinary
#print axioms SliceX1.terminal
#print axioms x1_slice

end SDscan.Split.Bridge
