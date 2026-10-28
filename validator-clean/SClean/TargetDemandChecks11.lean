import SClean.TargetDemandFacts11

namespace SClean.TargetDemandChecks11
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (176+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0176
  · exact TargetDemandFacts.block_0177
  · exact TargetDemandFacts.block_0178
  · exact TargetDemandFacts.block_0179
  · exact TargetDemandFacts.block_0180
  · exact TargetDemandFacts.block_0181
  · exact TargetDemandFacts.block_0182
  · exact TargetDemandFacts.block_0183
  · exact TargetDemandFacts.block_0184
  · exact TargetDemandFacts.block_0185
  · exact TargetDemandFacts.block_0186
  · exact TargetDemandFacts.block_0187
  · exact TargetDemandFacts.block_0188
  · exact TargetDemandFacts.block_0189
  · exact TargetDemandFacts.block_0190
  · exact TargetDemandFacts.block_0191

end SClean.TargetDemandChecks11
