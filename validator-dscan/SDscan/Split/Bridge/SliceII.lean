import SDscan.Split.Bridge.SliceII.Step

/-! [observed] The exact frozen I-inline statement and its axiom inventory.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the exported slice without changing its type.
-/
#check (SDscan.Split.Bridge.i_inline_slice : SDscan.Split.Bridge.IInlineSlice)
#print axioms SDscan.Split.Bridge.i_inline_slice
