import SClean.DataDemandFacts00
import SClean.DataDemandFacts01
import SClean.DataDemandFacts02
import SClean.DataDemandFacts03
import SClean.DataDemandFacts04
import SClean.DataDemandFacts05

namespace SClean.TargetDataChunksChecks00
-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem checked (offset : Nat) (bound : offset < 32) : DataDemand.targetCheck (0+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 ∨ offset = 16 ∨ offset = 17 ∨ offset = 18 ∨ offset = 19 ∨ offset = 20 ∨ offset = 21 ∨ offset = 22 ∨ offset = 23 ∨ offset = 24 ∨ offset = 25 ∨ offset = 26 ∨ offset = 27 ∨ offset = 28 ∨ offset = 29 ∨ offset = 30 ∨ offset = 31 := by omega
  rcases choices with h0 | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 | h11 | h12 | h13 | h14 | h15 | h16 | h17 | h18 | h19 | h20 | h21 | h22 | h23 | h24 | h25 | h26 | h27 | h28 | h29 | h30 | h31
  · subst offset
    exact DataDemandFacts.target_000
  · subst offset
    exact DataDemandFacts.target_001
  · subst offset
    exact DataDemandFacts.target_002
  · subst offset
    exact DataDemandFacts.target_003
  · subst offset
    exact DataDemandFacts.target_004
  · subst offset
    exact DataDemandFacts.target_005
  · subst offset
    exact DataDemandFacts.target_006
  · subst offset
    exact DataDemandFacts.target_007
  · subst offset
    exact DataDemandFacts.target_008
  · subst offset
    exact DataDemandFacts.target_009
  · subst offset
    exact DataDemandFacts.target_010
  · subst offset
    exact DataDemandFacts.target_011
  · subst offset
    exact DataDemandFacts.target_012
  · subst offset
    exact DataDemandFacts.target_013
  · subst offset
    exact DataDemandFacts.target_014
  · subst offset
    exact DataDemandFacts.target_015
  · subst offset
    exact DataDemandFacts.target_016
  · subst offset
    exact DataDemandFacts.target_017
  · subst offset
    exact DataDemandFacts.target_018
  · subst offset
    exact DataDemandFacts.target_019
  · subst offset
    exact DataDemandFacts.target_020
  · subst offset
    exact DataDemandFacts.target_021
  · subst offset
    exact DataDemandFacts.target_022
  · subst offset
    exact DataDemandFacts.target_023
  · subst offset
    exact DataDemandFacts.target_024
  · subst offset
    exact DataDemandFacts.target_025
  · subst offset
    exact DataDemandFacts.target_026
  · subst offset
    exact DataDemandFacts.target_027
  · subst offset
    exact DataDemandFacts.target_028
  · subst offset
    exact DataDemandFacts.target_029
  · subst offset
    exact DataDemandFacts.target_030
  · subst offset
    exact DataDemandFacts.target_031

end SClean.TargetDataChunksChecks00
