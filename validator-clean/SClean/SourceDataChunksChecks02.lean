import SClean.DataDemandFacts00
import SClean.DataDemandFacts01
import SClean.DataDemandFacts02
import SClean.DataDemandFacts03
import SClean.DataDemandFacts04
import SClean.DataDemandFacts05

namespace SClean.SourceDataChunksChecks02
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 32) : DataDemand.sourceCheck (64+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 ∨ offset = 16 ∨ offset = 17 ∨ offset = 18 ∨ offset = 19 ∨ offset = 20 ∨ offset = 21 ∨ offset = 22 ∨ offset = 23 ∨ offset = 24 ∨ offset = 25 ∨ offset = 26 ∨ offset = 27 ∨ offset = 28 ∨ offset = 29 ∨ offset = 30 ∨ offset = 31 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24 | h25 | h26 | h27 | h28 | h29 | h30 | h31
  · subst offset
    exact DataDemandFacts.source_064
  · subst offset
    exact DataDemandFacts.source_065
  · subst offset
    exact DataDemandFacts.source_066
  · subst offset
    exact DataDemandFacts.source_067
  · subst offset
    exact DataDemandFacts.source_068
  · subst offset
    exact DataDemandFacts.source_069
  · subst offset
    exact DataDemandFacts.source_070
  · subst offset
    exact DataDemandFacts.source_071
  · subst offset
    exact DataDemandFacts.source_072
  · subst offset
    exact DataDemandFacts.source_073
  · subst offset
    exact DataDemandFacts.source_074
  · subst offset
    exact DataDemandFacts.source_075
  · subst offset
    exact DataDemandFacts.source_076
  · subst offset
    exact DataDemandFacts.source_077
  · subst offset
    exact DataDemandFacts.source_078
  · subst offset
    exact DataDemandFacts.source_079
  · subst offset
    exact DataDemandFacts.source_080
  · subst offset
    exact DataDemandFacts.source_081
  · subst offset
    exact DataDemandFacts.source_082
  · subst offset
    exact DataDemandFacts.source_083
  · subst offset
    exact DataDemandFacts.source_084
  · subst offset
    exact DataDemandFacts.source_085
  · subst offset
    exact DataDemandFacts.source_086
  · subst offset
    exact DataDemandFacts.source_087
  · subst offset
    exact DataDemandFacts.source_088
  · subst offset
    exact DataDemandFacts.source_089
  · subst offset
    exact DataDemandFacts.source_090
  · subst offset
    exact DataDemandFacts.source_091
  · subst offset
    exact DataDemandFacts.source_092
  · subst offset
    exact DataDemandFacts.source_093
  · subst offset
    exact DataDemandFacts.source_094
  · subst offset
    exact DataDemandFacts.source_095

end SClean.SourceDataChunksChecks02
