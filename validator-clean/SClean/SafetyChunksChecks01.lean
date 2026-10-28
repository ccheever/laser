import SClean.SafetyFacts01

namespace SClean.SafetyChunksChecks01
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : SafetyShape.blockCheck (16+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact SafetyFacts01.chunk016
  · subst offset
    exact SafetyFacts01.chunk017
  · subst offset
    exact SafetyFacts01.chunk018
  · subst offset
    exact SafetyFacts01.chunk019
  · subst offset
    exact SafetyFacts01.chunk020
  · subst offset
    exact SafetyFacts01.chunk021
  · subst offset
    exact SafetyFacts01.chunk022
  · subst offset
    exact SafetyFacts01.chunk023
  · subst offset
    exact SafetyFacts01.chunk024
  · subst offset
    exact SafetyFacts01.chunk025
  · subst offset
    exact SafetyFacts01.chunk026
  · subst offset
    exact SafetyFacts01.chunk027
  · subst offset
    exact SafetyFacts01.chunk028
  · subst offset
    exact SafetyFacts01.chunk029
  · subst offset
    exact SafetyFacts01.chunk030
  · subst offset
    exact SafetyFacts01.chunk031

end SClean.SafetyChunksChecks01
