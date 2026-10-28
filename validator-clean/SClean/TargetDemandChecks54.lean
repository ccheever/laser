import SClean.TargetDemandFacts54

namespace SClean.TargetDemandChecks54
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (864+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0864
  · exact TargetDemandFacts.block_0865
  · exact TargetDemandFacts.block_0866
  · exact TargetDemandFacts.block_0867
  · exact TargetDemandFacts.block_0868
  · exact TargetDemandFacts.block_0869
  · exact TargetDemandFacts.block_0870
  · exact TargetDemandFacts.block_0871
  · exact TargetDemandFacts.block_0872
  · exact TargetDemandFacts.block_0873
  · exact TargetDemandFacts.block_0874
  · exact TargetDemandFacts.block_0875
  · exact TargetDemandFacts.block_0876
  · exact TargetDemandFacts.block_0877
  · exact TargetDemandFacts.block_0878
  · exact TargetDemandFacts.block_0879

end SClean.TargetDemandChecks54
