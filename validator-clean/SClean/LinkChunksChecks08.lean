import SClean.LinkFacts08

namespace SClean.LinkChunksChecks08
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 7) : Links.blockCheck (128+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6
  · subst offset
    exact LinkFacts08.chunk128
  · subst offset
    exact LinkFacts08.chunk129
  · subst offset
    exact LinkFacts08.chunk130
  · subst offset
    exact LinkFacts08.chunk131
  · subst offset
    exact LinkFacts08.chunk132
  · subst offset
    exact LinkFacts08.chunk133
  · subst offset
    exact LinkFacts08.chunk134

end SClean.LinkChunksChecks08
