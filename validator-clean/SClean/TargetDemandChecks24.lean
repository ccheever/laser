import SClean.TargetDemandFacts24

namespace SClean.TargetDemandChecks24
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (384+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0384
  · exact TargetDemandFacts.block_0385
  · exact TargetDemandFacts.block_0386
  · exact TargetDemandFacts.block_0387
  · exact TargetDemandFacts.block_0388
  · exact TargetDemandFacts.block_0389
  · exact TargetDemandFacts.block_0390
  · exact TargetDemandFacts.block_0391
  · exact TargetDemandFacts.block_0392
  · exact TargetDemandFacts.block_0393
  · exact TargetDemandFacts.block_0394
  · exact TargetDemandFacts.block_0395
  · exact TargetDemandFacts.block_0396
  · exact TargetDemandFacts.block_0397
  · exact TargetDemandFacts.block_0398
  · exact TargetDemandFacts.block_0399

end SClean.TargetDemandChecks24
