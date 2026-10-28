import SClean.PureFormsFacts02

namespace SClean.PureChunksChecks02
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : PureForms.blockCheck (32+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact PureFormsFacts.chunk_032
  · subst offset
    exact PureFormsFacts.chunk_033
  · subst offset
    exact PureFormsFacts.chunk_034
  · subst offset
    exact PureFormsFacts.chunk_035
  · subst offset
    exact PureFormsFacts.chunk_036
  · subst offset
    exact PureFormsFacts.chunk_037
  · subst offset
    exact PureFormsFacts.chunk_038
  · subst offset
    exact PureFormsFacts.chunk_039
  · subst offset
    exact PureFormsFacts.chunk_040
  · subst offset
    exact PureFormsFacts.chunk_041
  · subst offset
    exact PureFormsFacts.chunk_042
  · subst offset
    exact PureFormsFacts.chunk_043
  · subst offset
    exact PureFormsFacts.chunk_044
  · subst offset
    exact PureFormsFacts.chunk_045
  · subst offset
    exact PureFormsFacts.chunk_046
  · subst offset
    exact PureFormsFacts.chunk_047

end SClean.PureChunksChecks02
