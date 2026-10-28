import SClean.PureFormsFacts08

namespace SClean.PureChunksChecks08
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 13) : PureForms.blockCheck (128+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12
  · subst offset
    exact PureFormsFacts.chunk_128
  · subst offset
    exact PureFormsFacts.chunk_129
  · subst offset
    exact PureFormsFacts.chunk_130
  · subst offset
    exact PureFormsFacts.chunk_131
  · subst offset
    exact PureFormsFacts.chunk_132
  · subst offset
    exact PureFormsFacts.chunk_133
  · subst offset
    exact PureFormsFacts.chunk_134
  · subst offset
    exact PureFormsFacts.chunk_135
  · subst offset
    exact PureFormsFacts.chunk_136
  · subst offset
    exact PureFormsFacts.chunk_137
  · subst offset
    exact PureFormsFacts.chunk_138
  · subst offset
    exact PureFormsFacts.chunk_139
  · subst offset
    exact PureFormsFacts.chunk_140

end SClean.PureChunksChecks08
