import SClean.TargetDemandFacts16

namespace SClean.TargetDemandChecks16
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (256+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0256
  · exact TargetDemandFacts.block_0257
  · exact TargetDemandFacts.block_0258
  · exact TargetDemandFacts.block_0259
  · exact TargetDemandFacts.block_0260
  · exact TargetDemandFacts.block_0261
  · exact TargetDemandFacts.block_0262
  · exact TargetDemandFacts.block_0263
  · exact TargetDemandFacts.block_0264
  · exact TargetDemandFacts.block_0265
  · exact TargetDemandFacts.block_0266
  · exact TargetDemandFacts.block_0267
  · exact TargetDemandFacts.block_0268
  · exact TargetDemandFacts.block_0269
  · exact TargetDemandFacts.block_0270
  · exact TargetDemandFacts.block_0271

end SClean.TargetDemandChecks16
