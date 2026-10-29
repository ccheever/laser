import SClean.TargetDemandFacts18

namespace SClean.TargetDemandChecks18
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (288+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0288
  · exact TargetDemandFacts.block_0289
  · exact TargetDemandFacts.block_0290
  · exact TargetDemandFacts.block_0291
  · exact TargetDemandFacts.block_0292
  · exact TargetDemandFacts.block_0293
  · exact TargetDemandFacts.block_0294
  · exact TargetDemandFacts.block_0295
  · exact TargetDemandFacts.block_0296
  · exact TargetDemandFacts.block_0297
  · exact TargetDemandFacts.block_0298
  · exact TargetDemandFacts.block_0299
  · exact TargetDemandFacts.block_0300
  · exact TargetDemandFacts.block_0301
  · exact TargetDemandFacts.block_0302
  · exact TargetDemandFacts.block_0303

end SClean.TargetDemandChecks18
