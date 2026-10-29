import SClean.SafetyFacts06

namespace SClean.SafetyChunksChecks06
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : SafetyShape.blockCheck (96+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact SafetyFacts06.chunk096
  · subst offset
    exact SafetyFacts06.chunk097
  · subst offset
    exact SafetyFacts06.chunk098
  · subst offset
    exact SafetyFacts06.chunk099
  · subst offset
    exact SafetyFacts06.chunk100
  · subst offset
    exact SafetyFacts06.chunk101
  · subst offset
    exact SafetyFacts06.chunk102
  · subst offset
    exact SafetyFacts06.chunk103
  · subst offset
    exact SafetyFacts06.chunk104
  · subst offset
    exact SafetyFacts06.chunk105
  · subst offset
    exact SafetyFacts06.chunk106
  · subst offset
    exact SafetyFacts06.chunk107
  · subst offset
    exact SafetyFacts06.chunk108
  · subst offset
    exact SafetyFacts06.chunk109
  · subst offset
    exact SafetyFacts06.chunk110
  · subst offset
    exact SafetyFacts06.chunk111

end SClean.SafetyChunksChecks06
