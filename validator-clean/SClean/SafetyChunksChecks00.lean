import SClean.SafetyFacts00

namespace SClean.SafetyChunksChecks00
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : SafetyShape.blockCheck (0+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact SafetyFacts00.chunk000
  · subst offset
    exact SafetyFacts00.chunk001
  · subst offset
    exact SafetyFacts00.chunk002
  · subst offset
    exact SafetyFacts00.chunk003
  · subst offset
    exact SafetyFacts00.chunk004
  · subst offset
    exact SafetyFacts00.chunk005
  · subst offset
    exact SafetyFacts00.chunk006
  · subst offset
    exact SafetyFacts00.chunk007
  · subst offset
    exact SafetyFacts00.chunk008
  · subst offset
    exact SafetyFacts00.chunk009
  · subst offset
    exact SafetyFacts00.chunk010
  · subst offset
    exact SafetyFacts00.chunk011
  · subst offset
    exact SafetyFacts00.chunk012
  · subst offset
    exact SafetyFacts00.chunk013
  · subst offset
    exact SafetyFacts00.chunk014
  · subst offset
    exact SafetyFacts00.chunk015

end SClean.SafetyChunksChecks00
