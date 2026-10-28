import SClean.TargetDemandFacts07

namespace SClean.TargetDemandChecks07
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (112+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0112
  · exact TargetDemandFacts.block_0113
  · exact TargetDemandFacts.block_0114
  · exact TargetDemandFacts.block_0115
  · exact TargetDemandFacts.block_0116
  · exact TargetDemandFacts.block_0117
  · exact TargetDemandFacts.block_0118
  · exact TargetDemandFacts.block_0119
  · exact TargetDemandFacts.block_0120
  · exact TargetDemandFacts.block_0121
  · exact TargetDemandFacts.block_0122
  · exact TargetDemandFacts.block_0123
  · exact TargetDemandFacts.block_0124
  · exact TargetDemandFacts.block_0125
  · exact TargetDemandFacts.block_0126
  · exact TargetDemandFacts.block_0127

end SClean.TargetDemandChecks07
