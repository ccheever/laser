import SClean.TargetDemandFacts21

namespace SClean.TargetDemandChecks21
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (336+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0336
  · exact TargetDemandFacts.block_0337
  · exact TargetDemandFacts.block_0338
  · exact TargetDemandFacts.block_0339
  · exact TargetDemandFacts.block_0340
  · exact TargetDemandFacts.block_0341
  · exact TargetDemandFacts.block_0342
  · exact TargetDemandFacts.block_0343
  · exact TargetDemandFacts.block_0344
  · exact TargetDemandFacts.block_0345
  · exact TargetDemandFacts.block_0346
  · exact TargetDemandFacts.block_0347
  · exact TargetDemandFacts.block_0348
  · exact TargetDemandFacts.block_0349
  · exact TargetDemandFacts.block_0350
  · exact TargetDemandFacts.block_0351

end SClean.TargetDemandChecks21
