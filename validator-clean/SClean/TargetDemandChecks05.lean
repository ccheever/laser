import SClean.TargetDemandFacts05

namespace SClean.TargetDemandChecks05
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (80+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0080
  · exact TargetDemandFacts.block_0081
  · exact TargetDemandFacts.block_0082
  · exact TargetDemandFacts.block_0083
  · exact TargetDemandFacts.block_0084
  · exact TargetDemandFacts.block_0085
  · exact TargetDemandFacts.block_0086
  · exact TargetDemandFacts.block_0087
  · exact TargetDemandFacts.block_0088
  · exact TargetDemandFacts.block_0089
  · exact TargetDemandFacts.block_0090
  · exact TargetDemandFacts.block_0091
  · exact TargetDemandFacts.block_0092
  · exact TargetDemandFacts.block_0093
  · exact TargetDemandFacts.block_0094
  · exact TargetDemandFacts.block_0095

end SClean.TargetDemandChecks05
