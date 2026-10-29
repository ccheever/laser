import SClean.DataDemandFacts00
import SClean.DataDemandFacts01
import SClean.DataDemandFacts02
import SClean.DataDemandFacts03
import SClean.DataDemandFacts04
import SClean.DataDemandFacts05

namespace SClean.TargetDataChunksChecks01
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 25) : DataDemand.targetCheck (32+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 ∨ offset = 16 ∨ offset = 17 ∨ offset = 18 ∨ offset = 19 ∨ offset = 20 ∨ offset = 21 ∨ offset = 22 ∨ offset = 23 ∨ offset = 24 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24
  · subst offset
    exact DataDemandFacts.target_032
  · subst offset
    exact DataDemandFacts.target_033
  · subst offset
    exact DataDemandFacts.target_034
  · subst offset
    exact DataDemandFacts.target_035
  · subst offset
    exact DataDemandFacts.target_036
  · subst offset
    exact DataDemandFacts.target_037
  · subst offset
    exact DataDemandFacts.target_038
  · subst offset
    exact DataDemandFacts.target_039
  · subst offset
    exact DataDemandFacts.target_040
  · subst offset
    exact DataDemandFacts.target_041
  · subst offset
    exact DataDemandFacts.target_042
  · subst offset
    exact DataDemandFacts.target_043
  · subst offset
    exact DataDemandFacts.target_044
  · subst offset
    exact DataDemandFacts.target_045
  · subst offset
    exact DataDemandFacts.target_046
  · subst offset
    exact DataDemandFacts.target_047
  · subst offset
    exact DataDemandFacts.target_048
  · subst offset
    exact DataDemandFacts.target_049
  · subst offset
    exact DataDemandFacts.target_050
  · subst offset
    exact DataDemandFacts.target_051
  · subst offset
    exact DataDemandFacts.target_052
  · subst offset
    exact DataDemandFacts.target_053
  · subst offset
    exact DataDemandFacts.target_054
  · subst offset
    exact DataDemandFacts.target_055
  · subst offset
    exact DataDemandFacts.target_056

end SClean.TargetDataChunksChecks01
