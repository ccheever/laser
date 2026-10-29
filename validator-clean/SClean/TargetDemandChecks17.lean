import SClean.TargetDemandFacts17

namespace SClean.TargetDemandChecks17
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (272+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0272
  · exact TargetDemandFacts.block_0273
  · exact TargetDemandFacts.block_0274
  · exact TargetDemandFacts.block_0275
  · exact TargetDemandFacts.block_0276
  · exact TargetDemandFacts.block_0277
  · exact TargetDemandFacts.block_0278
  · exact TargetDemandFacts.block_0279
  · exact TargetDemandFacts.block_0280
  · exact TargetDemandFacts.block_0281
  · exact TargetDemandFacts.block_0282
  · exact TargetDemandFacts.block_0283
  · exact TargetDemandFacts.block_0284
  · exact TargetDemandFacts.block_0285
  · exact TargetDemandFacts.block_0286
  · exact TargetDemandFacts.block_0287

end SClean.TargetDemandChecks17
