import SClean.TargetDemandFacts28

namespace SClean.TargetDemandChecks28
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (448+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0448
  · exact TargetDemandFacts.block_0449
  · exact TargetDemandFacts.block_0450
  · exact TargetDemandFacts.block_0451
  · exact TargetDemandFacts.block_0452
  · exact TargetDemandFacts.block_0453
  · exact TargetDemandFacts.block_0454
  · exact TargetDemandFacts.block_0455
  · exact TargetDemandFacts.block_0456
  · exact TargetDemandFacts.block_0457
  · exact TargetDemandFacts.block_0458
  · exact TargetDemandFacts.block_0459
  · exact TargetDemandFacts.block_0460
  · exact TargetDemandFacts.block_0461
  · exact TargetDemandFacts.block_0462
  · exact TargetDemandFacts.block_0463

end SClean.TargetDemandChecks28
