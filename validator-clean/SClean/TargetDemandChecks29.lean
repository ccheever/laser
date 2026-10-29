import SClean.TargetDemandFacts29

namespace SClean.TargetDemandChecks29
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (464+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0464
  · exact TargetDemandFacts.block_0465
  · exact TargetDemandFacts.block_0466
  · exact TargetDemandFacts.block_0467
  · exact TargetDemandFacts.block_0468
  · exact TargetDemandFacts.block_0469
  · exact TargetDemandFacts.block_0470
  · exact TargetDemandFacts.block_0471
  · exact TargetDemandFacts.block_0472
  · exact TargetDemandFacts.block_0473
  · exact TargetDemandFacts.block_0474
  · exact TargetDemandFacts.block_0475
  · exact TargetDemandFacts.block_0476
  · exact TargetDemandFacts.block_0477
  · exact TargetDemandFacts.block_0478
  · exact TargetDemandFacts.block_0479

end SClean.TargetDemandChecks29
