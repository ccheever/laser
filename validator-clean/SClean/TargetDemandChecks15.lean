import SClean.TargetDemandFacts15

namespace SClean.TargetDemandChecks15
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (240+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0240
  · exact TargetDemandFacts.block_0241
  · exact TargetDemandFacts.block_0242
  · exact TargetDemandFacts.block_0243
  · exact TargetDemandFacts.block_0244
  · exact TargetDemandFacts.block_0245
  · exact TargetDemandFacts.block_0246
  · exact TargetDemandFacts.block_0247
  · exact TargetDemandFacts.block_0248
  · exact TargetDemandFacts.block_0249
  · exact TargetDemandFacts.block_0250
  · exact TargetDemandFacts.block_0251
  · exact TargetDemandFacts.block_0252
  · exact TargetDemandFacts.block_0253
  · exact TargetDemandFacts.block_0254
  · exact TargetDemandFacts.block_0255

end SClean.TargetDemandChecks15
