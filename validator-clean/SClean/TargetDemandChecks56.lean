import SClean.TargetDemandFacts56

namespace SClean.TargetDemandChecks56
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 5) : TargetDemand.check (896+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0896
  · exact TargetDemandFacts.block_0897
  · exact TargetDemandFacts.block_0898
  · exact TargetDemandFacts.block_0899
  · exact TargetDemandFacts.block_0900

end SClean.TargetDemandChecks56
