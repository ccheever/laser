import SClean.TargetDemandFacts13

namespace SClean.TargetDemandChecks13
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (208+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0208
  · exact TargetDemandFacts.block_0209
  · exact TargetDemandFacts.block_0210
  · exact TargetDemandFacts.block_0211
  · exact TargetDemandFacts.block_0212
  · exact TargetDemandFacts.block_0213
  · exact TargetDemandFacts.block_0214
  · exact TargetDemandFacts.block_0215
  · exact TargetDemandFacts.block_0216
  · exact TargetDemandFacts.block_0217
  · exact TargetDemandFacts.block_0218
  · exact TargetDemandFacts.block_0219
  · exact TargetDemandFacts.block_0220
  · exact TargetDemandFacts.block_0221
  · exact TargetDemandFacts.block_0222
  · exact TargetDemandFacts.block_0223

end SClean.TargetDemandChecks13
