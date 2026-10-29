import SClean.TargetDemandFacts03

namespace SClean.TargetDemandChecks03
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (48+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0048
  · exact TargetDemandFacts.block_0049
  · exact TargetDemandFacts.block_0050
  · exact TargetDemandFacts.block_0051
  · exact TargetDemandFacts.block_0052
  · exact TargetDemandFacts.block_0053
  · exact TargetDemandFacts.block_0054
  · exact TargetDemandFacts.block_0055
  · exact TargetDemandFacts.block_0056
  · exact TargetDemandFacts.block_0057
  · exact TargetDemandFacts.block_0058
  · exact TargetDemandFacts.block_0059
  · exact TargetDemandFacts.block_0060
  · exact TargetDemandFacts.block_0061
  · exact TargetDemandFacts.block_0062
  · exact TargetDemandFacts.block_0063

end SClean.TargetDemandChecks03
