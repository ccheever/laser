import SClean.TargetDemandFacts41

namespace SClean.TargetDemandChecks41
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (656+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0656
  · exact TargetDemandFacts.block_0657
  · exact TargetDemandFacts.block_0658
  · exact TargetDemandFacts.block_0659
  · exact TargetDemandFacts.block_0660
  · exact TargetDemandFacts.block_0661
  · exact TargetDemandFacts.block_0662
  · exact TargetDemandFacts.block_0663
  · exact TargetDemandFacts.block_0664
  · exact TargetDemandFacts.block_0665
  · exact TargetDemandFacts.block_0666
  · exact TargetDemandFacts.block_0667
  · exact TargetDemandFacts.block_0668
  · exact TargetDemandFacts.block_0669
  · exact TargetDemandFacts.block_0670
  · exact TargetDemandFacts.block_0671

end SClean.TargetDemandChecks41
