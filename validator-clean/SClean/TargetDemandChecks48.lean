import SClean.TargetDemandFacts48

namespace SClean.TargetDemandChecks48
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (768+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0768
  · exact TargetDemandFacts.block_0769
  · exact TargetDemandFacts.block_0770
  · exact TargetDemandFacts.block_0771
  · exact TargetDemandFacts.block_0772
  · exact TargetDemandFacts.block_0773
  · exact TargetDemandFacts.block_0774
  · exact TargetDemandFacts.block_0775
  · exact TargetDemandFacts.block_0776
  · exact TargetDemandFacts.block_0777
  · exact TargetDemandFacts.block_0778
  · exact TargetDemandFacts.block_0779
  · exact TargetDemandFacts.block_0780
  · exact TargetDemandFacts.block_0781
  · exact TargetDemandFacts.block_0782
  · exact TargetDemandFacts.block_0783

end SClean.TargetDemandChecks48
