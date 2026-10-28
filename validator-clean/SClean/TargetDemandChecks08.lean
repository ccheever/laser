import SClean.TargetDemandFacts08

namespace SClean.TargetDemandChecks08
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (128+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0128
  · exact TargetDemandFacts.block_0129
  · exact TargetDemandFacts.block_0130
  · exact TargetDemandFacts.block_0131
  · exact TargetDemandFacts.block_0132
  · exact TargetDemandFacts.block_0133
  · exact TargetDemandFacts.block_0134
  · exact TargetDemandFacts.block_0135
  · exact TargetDemandFacts.block_0136
  · exact TargetDemandFacts.block_0137
  · exact TargetDemandFacts.block_0138
  · exact TargetDemandFacts.block_0139
  · exact TargetDemandFacts.block_0140
  · exact TargetDemandFacts.block_0141
  · exact TargetDemandFacts.block_0142
  · exact TargetDemandFacts.block_0143

end SClean.TargetDemandChecks08
