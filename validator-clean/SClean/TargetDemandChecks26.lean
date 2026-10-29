import SClean.TargetDemandFacts26

namespace SClean.TargetDemandChecks26
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (416+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0416
  · exact TargetDemandFacts.block_0417
  · exact TargetDemandFacts.block_0418
  · exact TargetDemandFacts.block_0419
  · exact TargetDemandFacts.block_0420
  · exact TargetDemandFacts.block_0421
  · exact TargetDemandFacts.block_0422
  · exact TargetDemandFacts.block_0423
  · exact TargetDemandFacts.block_0424
  · exact TargetDemandFacts.block_0425
  · exact TargetDemandFacts.block_0426
  · exact TargetDemandFacts.block_0427
  · exact TargetDemandFacts.block_0428
  · exact TargetDemandFacts.block_0429
  · exact TargetDemandFacts.block_0430
  · exact TargetDemandFacts.block_0431

end SClean.TargetDemandChecks26
