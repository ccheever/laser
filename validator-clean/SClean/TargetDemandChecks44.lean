import SClean.TargetDemandFacts44

namespace SClean.TargetDemandChecks44
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (704+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0704
  · exact TargetDemandFacts.block_0705
  · exact TargetDemandFacts.block_0706
  · exact TargetDemandFacts.block_0707
  · exact TargetDemandFacts.block_0708
  · exact TargetDemandFacts.block_0709
  · exact TargetDemandFacts.block_0710
  · exact TargetDemandFacts.block_0711
  · exact TargetDemandFacts.block_0712
  · exact TargetDemandFacts.block_0713
  · exact TargetDemandFacts.block_0714
  · exact TargetDemandFacts.block_0715
  · exact TargetDemandFacts.block_0716
  · exact TargetDemandFacts.block_0717
  · exact TargetDemandFacts.block_0718
  · exact TargetDemandFacts.block_0719

end SClean.TargetDemandChecks44
