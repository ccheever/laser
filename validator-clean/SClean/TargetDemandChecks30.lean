import SClean.TargetDemandFacts30

namespace SClean.TargetDemandChecks30
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (480+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0480
  · exact TargetDemandFacts.block_0481
  · exact TargetDemandFacts.block_0482
  · exact TargetDemandFacts.block_0483
  · exact TargetDemandFacts.block_0484
  · exact TargetDemandFacts.block_0485
  · exact TargetDemandFacts.block_0486
  · exact TargetDemandFacts.block_0487
  · exact TargetDemandFacts.block_0488
  · exact TargetDemandFacts.block_0489
  · exact TargetDemandFacts.block_0490
  · exact TargetDemandFacts.block_0491
  · exact TargetDemandFacts.block_0492
  · exact TargetDemandFacts.block_0493
  · exact TargetDemandFacts.block_0494
  · exact TargetDemandFacts.block_0495

end SClean.TargetDemandChecks30
