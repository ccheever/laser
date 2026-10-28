import SClean.PureFormsFacts01

namespace SClean.PureChunksChecks01
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : PureForms.blockCheck (16+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact PureFormsFacts.chunk_016
  · subst offset
    exact PureFormsFacts.chunk_017
  · subst offset
    exact PureFormsFacts.chunk_018
  · subst offset
    exact PureFormsFacts.chunk_019
  · subst offset
    exact PureFormsFacts.chunk_020
  · subst offset
    exact PureFormsFacts.chunk_021
  · subst offset
    exact PureFormsFacts.chunk_022
  · subst offset
    exact PureFormsFacts.chunk_023
  · subst offset
    exact PureFormsFacts.chunk_024
  · subst offset
    exact PureFormsFacts.chunk_025
  · subst offset
    exact PureFormsFacts.chunk_026
  · subst offset
    exact PureFormsFacts.chunk_027
  · subst offset
    exact PureFormsFacts.chunk_028
  · subst offset
    exact PureFormsFacts.chunk_029
  · subst offset
    exact PureFormsFacts.chunk_030
  · subst offset
    exact PureFormsFacts.chunk_031

end SClean.PureChunksChecks01
