import SClean.TargetDemandFacts04

namespace SClean.TargetDemandChecks04
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (64+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0064
  · exact TargetDemandFacts.block_0065
  · exact TargetDemandFacts.block_0066
  · exact TargetDemandFacts.block_0067
  · exact TargetDemandFacts.block_0068
  · exact TargetDemandFacts.block_0069
  · exact TargetDemandFacts.block_0070
  · exact TargetDemandFacts.block_0071
  · exact TargetDemandFacts.block_0072
  · exact TargetDemandFacts.block_0073
  · exact TargetDemandFacts.block_0074
  · exact TargetDemandFacts.block_0075
  · exact TargetDemandFacts.block_0076
  · exact TargetDemandFacts.block_0077
  · exact TargetDemandFacts.block_0078
  · exact TargetDemandFacts.block_0079

end SClean.TargetDemandChecks04
