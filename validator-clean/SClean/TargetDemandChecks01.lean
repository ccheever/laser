import SClean.TargetDemandFacts01

namespace SClean.TargetDemandChecks01
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (16+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0016
  · exact TargetDemandFacts.block_0017
  · exact TargetDemandFacts.block_0018
  · exact TargetDemandFacts.block_0019
  · exact TargetDemandFacts.block_0020
  · exact TargetDemandFacts.block_0021
  · exact TargetDemandFacts.block_0022
  · exact TargetDemandFacts.block_0023
  · exact TargetDemandFacts.block_0024
  · exact TargetDemandFacts.block_0025
  · exact TargetDemandFacts.block_0026
  · exact TargetDemandFacts.block_0027
  · exact TargetDemandFacts.block_0028
  · exact TargetDemandFacts.block_0029
  · exact TargetDemandFacts.block_0030
  · exact TargetDemandFacts.block_0031

end SClean.TargetDemandChecks01
