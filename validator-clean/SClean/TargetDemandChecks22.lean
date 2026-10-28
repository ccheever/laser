import SClean.TargetDemandFacts22

namespace SClean.TargetDemandChecks22
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (352+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0352
  · exact TargetDemandFacts.block_0353
  · exact TargetDemandFacts.block_0354
  · exact TargetDemandFacts.block_0355
  · exact TargetDemandFacts.block_0356
  · exact TargetDemandFacts.block_0357
  · exact TargetDemandFacts.block_0358
  · exact TargetDemandFacts.block_0359
  · exact TargetDemandFacts.block_0360
  · exact TargetDemandFacts.block_0361
  · exact TargetDemandFacts.block_0362
  · exact TargetDemandFacts.block_0363
  · exact TargetDemandFacts.block_0364
  · exact TargetDemandFacts.block_0365
  · exact TargetDemandFacts.block_0366
  · exact TargetDemandFacts.block_0367

end SClean.TargetDemandChecks22
