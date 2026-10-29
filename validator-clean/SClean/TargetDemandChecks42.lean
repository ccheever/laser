import SClean.TargetDemandFacts42

namespace SClean.TargetDemandChecks42
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (672+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0672
  · exact TargetDemandFacts.block_0673
  · exact TargetDemandFacts.block_0674
  · exact TargetDemandFacts.block_0675
  · exact TargetDemandFacts.block_0676
  · exact TargetDemandFacts.block_0677
  · exact TargetDemandFacts.block_0678
  · exact TargetDemandFacts.block_0679
  · exact TargetDemandFacts.block_0680
  · exact TargetDemandFacts.block_0681
  · exact TargetDemandFacts.block_0682
  · exact TargetDemandFacts.block_0683
  · exact TargetDemandFacts.block_0684
  · exact TargetDemandFacts.block_0685
  · exact TargetDemandFacts.block_0686
  · exact TargetDemandFacts.block_0687

end SClean.TargetDemandChecks42
