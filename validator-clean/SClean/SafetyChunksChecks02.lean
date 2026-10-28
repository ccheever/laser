import SClean.SafetyFacts02

namespace SClean.SafetyChunksChecks02
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 16) : SafetyShape.blockCheck (32+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15
  · subst offset
    exact SafetyFacts02.chunk032
  · subst offset
    exact SafetyFacts02.chunk033
  · subst offset
    exact SafetyFacts02.chunk034
  · subst offset
    exact SafetyFacts02.chunk035
  · subst offset
    exact SafetyFacts02.chunk036
  · subst offset
    exact SafetyFacts02.chunk037
  · subst offset
    exact SafetyFacts02.chunk038
  · subst offset
    exact SafetyFacts02.chunk039
  · subst offset
    exact SafetyFacts02.chunk040
  · subst offset
    exact SafetyFacts02.chunk041
  · subst offset
    exact SafetyFacts02.chunk042
  · subst offset
    exact SafetyFacts02.chunk043
  · subst offset
    exact SafetyFacts02.chunk044
  · subst offset
    exact SafetyFacts02.chunk045
  · subst offset
    exact SafetyFacts02.chunk046
  · subst offset
    exact SafetyFacts02.chunk047

end SClean.SafetyChunksChecks02
