import SClean.TargetDemandFacts27

namespace SClean.TargetDemandChecks27
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (432+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0432
  · exact TargetDemandFacts.block_0433
  · exact TargetDemandFacts.block_0434
  · exact TargetDemandFacts.block_0435
  · exact TargetDemandFacts.block_0436
  · exact TargetDemandFacts.block_0437
  · exact TargetDemandFacts.block_0438
  · exact TargetDemandFacts.block_0439
  · exact TargetDemandFacts.block_0440
  · exact TargetDemandFacts.block_0441
  · exact TargetDemandFacts.block_0442
  · exact TargetDemandFacts.block_0443
  · exact TargetDemandFacts.block_0444
  · exact TargetDemandFacts.block_0445
  · exact TargetDemandFacts.block_0446
  · exact TargetDemandFacts.block_0447

end SClean.TargetDemandChecks27
