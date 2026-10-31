import SDscan.Split.Bridge.SliceX2.Macro

/-! [observed] Public frozen-statement and axiom audit for lane X2.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the exact exported slice.
-/
namespace SDscan.Split.Bridge

theorem x2_slice : X2Slice := SliceX2.proof

#print x2_slice
#print axioms x2_slice

end SDscan.Split.Bridge
