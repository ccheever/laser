import SClean.TargetDemandFacts06

namespace SClean.TargetDemandChecks06
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (96+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0096
  · exact TargetDemandFacts.block_0097
  · exact TargetDemandFacts.block_0098
  · exact TargetDemandFacts.block_0099
  · exact TargetDemandFacts.block_0100
  · exact TargetDemandFacts.block_0101
  · exact TargetDemandFacts.block_0102
  · exact TargetDemandFacts.block_0103
  · exact TargetDemandFacts.block_0104
  · exact TargetDemandFacts.block_0105
  · exact TargetDemandFacts.block_0106
  · exact TargetDemandFacts.block_0107
  · exact TargetDemandFacts.block_0108
  · exact TargetDemandFacts.block_0109
  · exact TargetDemandFacts.block_0110
  · exact TargetDemandFacts.block_0111

end SClean.TargetDemandChecks06
