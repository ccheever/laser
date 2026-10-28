import SClean.TargetDemandFacts00

namespace SClean.TargetDemandChecks00
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (0+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0000
  · exact TargetDemandFacts.block_0001
  · exact TargetDemandFacts.block_0002
  · exact TargetDemandFacts.block_0003
  · exact TargetDemandFacts.block_0004
  · exact TargetDemandFacts.block_0005
  · exact TargetDemandFacts.block_0006
  · exact TargetDemandFacts.block_0007
  · exact TargetDemandFacts.block_0008
  · exact TargetDemandFacts.block_0009
  · exact TargetDemandFacts.block_0010
  · exact TargetDemandFacts.block_0011
  · exact TargetDemandFacts.block_0012
  · exact TargetDemandFacts.block_0013
  · exact TargetDemandFacts.block_0014
  · exact TargetDemandFacts.block_0015

end SClean.TargetDemandChecks00
