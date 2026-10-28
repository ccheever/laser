import SClean.TargetDemandFacts40

namespace SClean.TargetDemandChecks40
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (640+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0640
  · exact TargetDemandFacts.block_0641
  · exact TargetDemandFacts.block_0642
  · exact TargetDemandFacts.block_0643
  · exact TargetDemandFacts.block_0644
  · exact TargetDemandFacts.block_0645
  · exact TargetDemandFacts.block_0646
  · exact TargetDemandFacts.block_0647
  · exact TargetDemandFacts.block_0648
  · exact TargetDemandFacts.block_0649
  · exact TargetDemandFacts.block_0650
  · exact TargetDemandFacts.block_0651
  · exact TargetDemandFacts.block_0652
  · exact TargetDemandFacts.block_0653
  · exact TargetDemandFacts.block_0654
  · exact TargetDemandFacts.block_0655

end SClean.TargetDemandChecks40
