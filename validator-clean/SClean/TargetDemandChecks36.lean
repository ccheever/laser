import SClean.TargetDemandFacts36

namespace SClean.TargetDemandChecks36
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (576+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0576
  · exact TargetDemandFacts.block_0577
  · exact TargetDemandFacts.block_0578
  · exact TargetDemandFacts.block_0579
  · exact TargetDemandFacts.block_0580
  · exact TargetDemandFacts.block_0581
  · exact TargetDemandFacts.block_0582
  · exact TargetDemandFacts.block_0583
  · exact TargetDemandFacts.block_0584
  · exact TargetDemandFacts.block_0585
  · exact TargetDemandFacts.block_0586
  · exact TargetDemandFacts.block_0587
  · exact TargetDemandFacts.block_0588
  · exact TargetDemandFacts.block_0589
  · exact TargetDemandFacts.block_0590
  · exact TargetDemandFacts.block_0591

end SClean.TargetDemandChecks36
