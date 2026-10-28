import SClean.TargetDemandFacts47

namespace SClean.TargetDemandChecks47
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (752+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0752
  · exact TargetDemandFacts.block_0753
  · exact TargetDemandFacts.block_0754
  · exact TargetDemandFacts.block_0755
  · exact TargetDemandFacts.block_0756
  · exact TargetDemandFacts.block_0757
  · exact TargetDemandFacts.block_0758
  · exact TargetDemandFacts.block_0759
  · exact TargetDemandFacts.block_0760
  · exact TargetDemandFacts.block_0761
  · exact TargetDemandFacts.block_0762
  · exact TargetDemandFacts.block_0763
  · exact TargetDemandFacts.block_0764
  · exact TargetDemandFacts.block_0765
  · exact TargetDemandFacts.block_0766
  · exact TargetDemandFacts.block_0767

end SClean.TargetDemandChecks47
