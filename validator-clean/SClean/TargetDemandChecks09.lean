import SClean.TargetDemandFacts09

namespace SClean.TargetDemandChecks09
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (144+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0144
  · exact TargetDemandFacts.block_0145
  · exact TargetDemandFacts.block_0146
  · exact TargetDemandFacts.block_0147
  · exact TargetDemandFacts.block_0148
  · exact TargetDemandFacts.block_0149
  · exact TargetDemandFacts.block_0150
  · exact TargetDemandFacts.block_0151
  · exact TargetDemandFacts.block_0152
  · exact TargetDemandFacts.block_0153
  · exact TargetDemandFacts.block_0154
  · exact TargetDemandFacts.block_0155
  · exact TargetDemandFacts.block_0156
  · exact TargetDemandFacts.block_0157
  · exact TargetDemandFacts.block_0158
  · exact TargetDemandFacts.block_0159

end SClean.TargetDemandChecks09
