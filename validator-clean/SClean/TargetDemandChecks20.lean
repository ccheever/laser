import SClean.TargetDemandFacts20

namespace SClean.TargetDemandChecks20
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (320+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0320
  · exact TargetDemandFacts.block_0321
  · exact TargetDemandFacts.block_0322
  · exact TargetDemandFacts.block_0323
  · exact TargetDemandFacts.block_0324
  · exact TargetDemandFacts.block_0325
  · exact TargetDemandFacts.block_0326
  · exact TargetDemandFacts.block_0327
  · exact TargetDemandFacts.block_0328
  · exact TargetDemandFacts.block_0329
  · exact TargetDemandFacts.block_0330
  · exact TargetDemandFacts.block_0331
  · exact TargetDemandFacts.block_0332
  · exact TargetDemandFacts.block_0333
  · exact TargetDemandFacts.block_0334
  · exact TargetDemandFacts.block_0335

end SClean.TargetDemandChecks20
