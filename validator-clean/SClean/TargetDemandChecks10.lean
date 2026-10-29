import SClean.TargetDemandFacts10

namespace SClean.TargetDemandChecks10
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (160+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0160
  · exact TargetDemandFacts.block_0161
  · exact TargetDemandFacts.block_0162
  · exact TargetDemandFacts.block_0163
  · exact TargetDemandFacts.block_0164
  · exact TargetDemandFacts.block_0165
  · exact TargetDemandFacts.block_0166
  · exact TargetDemandFacts.block_0167
  · exact TargetDemandFacts.block_0168
  · exact TargetDemandFacts.block_0169
  · exact TargetDemandFacts.block_0170
  · exact TargetDemandFacts.block_0171
  · exact TargetDemandFacts.block_0172
  · exact TargetDemandFacts.block_0173
  · exact TargetDemandFacts.block_0174
  · exact TargetDemandFacts.block_0175

end SClean.TargetDemandChecks10
