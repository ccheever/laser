import SClean.TargetDemandFacts14

namespace SClean.TargetDemandChecks14
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (224+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0224
  · exact TargetDemandFacts.block_0225
  · exact TargetDemandFacts.block_0226
  · exact TargetDemandFacts.block_0227
  · exact TargetDemandFacts.block_0228
  · exact TargetDemandFacts.block_0229
  · exact TargetDemandFacts.block_0230
  · exact TargetDemandFacts.block_0231
  · exact TargetDemandFacts.block_0232
  · exact TargetDemandFacts.block_0233
  · exact TargetDemandFacts.block_0234
  · exact TargetDemandFacts.block_0235
  · exact TargetDemandFacts.block_0236
  · exact TargetDemandFacts.block_0237
  · exact TargetDemandFacts.block_0238
  · exact TargetDemandFacts.block_0239

end SClean.TargetDemandChecks14
