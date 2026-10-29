import SClean.TargetDemandFacts31

namespace SClean.TargetDemandChecks31
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (496+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0496
  · exact TargetDemandFacts.block_0497
  · exact TargetDemandFacts.block_0498
  · exact TargetDemandFacts.block_0499
  · exact TargetDemandFacts.block_0500
  · exact TargetDemandFacts.block_0501
  · exact TargetDemandFacts.block_0502
  · exact TargetDemandFacts.block_0503
  · exact TargetDemandFacts.block_0504
  · exact TargetDemandFacts.block_0505
  · exact TargetDemandFacts.block_0506
  · exact TargetDemandFacts.block_0507
  · exact TargetDemandFacts.block_0508
  · exact TargetDemandFacts.block_0509
  · exact TargetDemandFacts.block_0510
  · exact TargetDemandFacts.block_0511

end SClean.TargetDemandChecks31
