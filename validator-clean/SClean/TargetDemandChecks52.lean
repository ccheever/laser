import SClean.TargetDemandFacts52

namespace SClean.TargetDemandChecks52
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (832+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0832
  · exact TargetDemandFacts.block_0833
  · exact TargetDemandFacts.block_0834
  · exact TargetDemandFacts.block_0835
  · exact TargetDemandFacts.block_0836
  · exact TargetDemandFacts.block_0837
  · exact TargetDemandFacts.block_0838
  · exact TargetDemandFacts.block_0839
  · exact TargetDemandFacts.block_0840
  · exact TargetDemandFacts.block_0841
  · exact TargetDemandFacts.block_0842
  · exact TargetDemandFacts.block_0843
  · exact TargetDemandFacts.block_0844
  · exact TargetDemandFacts.block_0845
  · exact TargetDemandFacts.block_0846
  · exact TargetDemandFacts.block_0847

end SClean.TargetDemandChecks52
