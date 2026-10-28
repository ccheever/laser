import SClean.DataDemandFacts00
import SClean.DataDemandFacts01
import SClean.DataDemandFacts02
import SClean.DataDemandFacts03
import SClean.DataDemandFacts04
import SClean.DataDemandFacts05

namespace SClean.SourceDataChunksChecks04
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 7) : DataDemand.sourceCheck (128+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6
  · subst offset
    exact DataDemandFacts.source_128
  · subst offset
    exact DataDemandFacts.source_129
  · subst offset
    exact DataDemandFacts.source_130
  · subst offset
    exact DataDemandFacts.source_131
  · subst offset
    exact DataDemandFacts.source_132
  · subst offset
    exact DataDemandFacts.source_133
  · subst offset
    exact DataDemandFacts.source_134

end SClean.SourceDataChunksChecks04
