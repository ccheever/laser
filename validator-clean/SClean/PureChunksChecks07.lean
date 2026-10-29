import SClean.PureFormsFacts07

namespace SClean.PureChunksChecks07
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : PureForms.blockCheck (112+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact PureFormsFacts.chunk_112
  · subst offset
    exact PureFormsFacts.chunk_113
  · subst offset
    exact PureFormsFacts.chunk_114
  · subst offset
    exact PureFormsFacts.chunk_115
  · subst offset
    exact PureFormsFacts.chunk_116
  · subst offset
    exact PureFormsFacts.chunk_117
  · subst offset
    exact PureFormsFacts.chunk_118
  · subst offset
    exact PureFormsFacts.chunk_119
  · subst offset
    exact PureFormsFacts.chunk_120
  · subst offset
    exact PureFormsFacts.chunk_121
  · subst offset
    exact PureFormsFacts.chunk_122
  · subst offset
    exact PureFormsFacts.chunk_123
  · subst offset
    exact PureFormsFacts.chunk_124
  · subst offset
    exact PureFormsFacts.chunk_125
  · subst offset
    exact PureFormsFacts.chunk_126
  · subst offset
    exact PureFormsFacts.chunk_127

end SClean.PureChunksChecks07
