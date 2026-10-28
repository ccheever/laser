import SClean.TargetDemandFacts19

namespace SClean.TargetDemandChecks19
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (304+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0304
  · exact TargetDemandFacts.block_0305
  · exact TargetDemandFacts.block_0306
  · exact TargetDemandFacts.block_0307
  · exact TargetDemandFacts.block_0308
  · exact TargetDemandFacts.block_0309
  · exact TargetDemandFacts.block_0310
  · exact TargetDemandFacts.block_0311
  · exact TargetDemandFacts.block_0312
  · exact TargetDemandFacts.block_0313
  · exact TargetDemandFacts.block_0314
  · exact TargetDemandFacts.block_0315
  · exact TargetDemandFacts.block_0316
  · exact TargetDemandFacts.block_0317
  · exact TargetDemandFacts.block_0318
  · exact TargetDemandFacts.block_0319

end SClean.TargetDemandChecks19
