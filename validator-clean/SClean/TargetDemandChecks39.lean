import SClean.TargetDemandFacts39

namespace SClean.TargetDemandChecks39
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (624+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0624
  · exact TargetDemandFacts.block_0625
  · exact TargetDemandFacts.block_0626
  · exact TargetDemandFacts.block_0627
  · exact TargetDemandFacts.block_0628
  · exact TargetDemandFacts.block_0629
  · exact TargetDemandFacts.block_0630
  · exact TargetDemandFacts.block_0631
  · exact TargetDemandFacts.block_0632
  · exact TargetDemandFacts.block_0633
  · exact TargetDemandFacts.block_0634
  · exact TargetDemandFacts.block_0635
  · exact TargetDemandFacts.block_0636
  · exact TargetDemandFacts.block_0637
  · exact TargetDemandFacts.block_0638
  · exact TargetDemandFacts.block_0639

end SClean.TargetDemandChecks39
