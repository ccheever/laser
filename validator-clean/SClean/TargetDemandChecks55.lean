import SClean.TargetDemandFacts55

namespace SClean.TargetDemandChecks55
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (880+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0880
  · exact TargetDemandFacts.block_0881
  · exact TargetDemandFacts.block_0882
  · exact TargetDemandFacts.block_0883
  · exact TargetDemandFacts.block_0884
  · exact TargetDemandFacts.block_0885
  · exact TargetDemandFacts.block_0886
  · exact TargetDemandFacts.block_0887
  · exact TargetDemandFacts.block_0888
  · exact TargetDemandFacts.block_0889
  · exact TargetDemandFacts.block_0890
  · exact TargetDemandFacts.block_0891
  · exact TargetDemandFacts.block_0892
  · exact TargetDemandFacts.block_0893
  · exact TargetDemandFacts.block_0894
  · exact TargetDemandFacts.block_0895

end SClean.TargetDemandChecks55
