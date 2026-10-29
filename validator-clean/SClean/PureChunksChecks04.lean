import SClean.PureFormsFacts04

namespace SClean.PureChunksChecks04
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : PureForms.blockCheck (64+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact PureFormsFacts.chunk_064
  · subst offset
    exact PureFormsFacts.chunk_065
  · subst offset
    exact PureFormsFacts.chunk_066
  · subst offset
    exact PureFormsFacts.chunk_067
  · subst offset
    exact PureFormsFacts.chunk_068
  · subst offset
    exact PureFormsFacts.chunk_069
  · subst offset
    exact PureFormsFacts.chunk_070
  · subst offset
    exact PureFormsFacts.chunk_071
  · subst offset
    exact PureFormsFacts.chunk_072
  · subst offset
    exact PureFormsFacts.chunk_073
  · subst offset
    exact PureFormsFacts.chunk_074
  · subst offset
    exact PureFormsFacts.chunk_075
  · subst offset
    exact PureFormsFacts.chunk_076
  · subst offset
    exact PureFormsFacts.chunk_077
  · subst offset
    exact PureFormsFacts.chunk_078
  · subst offset
    exact PureFormsFacts.chunk_079

end SClean.PureChunksChecks04
