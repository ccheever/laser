import SClean.DataDemandFacts00
import SClean.DataDemandFacts01
import SClean.DataDemandFacts02
import SClean.DataDemandFacts03
import SClean.DataDemandFacts04
import SClean.DataDemandFacts05

namespace SClean.SourceDataChunksChecks03
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 32) : DataDemand.sourceCheck (96+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 ∨ offset = 16 ∨ offset = 17 ∨ offset = 18 ∨ offset = 19 ∨ offset = 20 ∨ offset = 21 ∨ offset = 22 ∨ offset = 23 ∨ offset = 24 ∨ offset = 25 ∨ offset = 26 ∨ offset = 27 ∨ offset = 28 ∨ offset = 29 ∨ offset = 30 ∨ offset = 31 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24 | h25 | h26 | h27 | h28 | h29 | h30 | h31
  · subst offset
    exact DataDemandFacts.source_096
  · subst offset
    exact DataDemandFacts.source_097
  · subst offset
    exact DataDemandFacts.source_098
  · subst offset
    exact DataDemandFacts.source_099
  · subst offset
    exact DataDemandFacts.source_100
  · subst offset
    exact DataDemandFacts.source_101
  · subst offset
    exact DataDemandFacts.source_102
  · subst offset
    exact DataDemandFacts.source_103
  · subst offset
    exact DataDemandFacts.source_104
  · subst offset
    exact DataDemandFacts.source_105
  · subst offset
    exact DataDemandFacts.source_106
  · subst offset
    exact DataDemandFacts.source_107
  · subst offset
    exact DataDemandFacts.source_108
  · subst offset
    exact DataDemandFacts.source_109
  · subst offset
    exact DataDemandFacts.source_110
  · subst offset
    exact DataDemandFacts.source_111
  · subst offset
    exact DataDemandFacts.source_112
  · subst offset
    exact DataDemandFacts.source_113
  · subst offset
    exact DataDemandFacts.source_114
  · subst offset
    exact DataDemandFacts.source_115
  · subst offset
    exact DataDemandFacts.source_116
  · subst offset
    exact DataDemandFacts.source_117
  · subst offset
    exact DataDemandFacts.source_118
  · subst offset
    exact DataDemandFacts.source_119
  · subst offset
    exact DataDemandFacts.source_120
  · subst offset
    exact DataDemandFacts.source_121
  · subst offset
    exact DataDemandFacts.source_122
  · subst offset
    exact DataDemandFacts.source_123
  · subst offset
    exact DataDemandFacts.source_124
  · subst offset
    exact DataDemandFacts.source_125
  · subst offset
    exact DataDemandFacts.source_126
  · subst offset
    exact DataDemandFacts.source_127

end SClean.SourceDataChunksChecks03
