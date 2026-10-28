import SClean.TargetDemandFacts33

namespace SClean.TargetDemandChecks33
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (528+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0528
  · exact TargetDemandFacts.block_0529
  · exact TargetDemandFacts.block_0530
  · exact TargetDemandFacts.block_0531
  · exact TargetDemandFacts.block_0532
  · exact TargetDemandFacts.block_0533
  · exact TargetDemandFacts.block_0534
  · exact TargetDemandFacts.block_0535
  · exact TargetDemandFacts.block_0536
  · exact TargetDemandFacts.block_0537
  · exact TargetDemandFacts.block_0538
  · exact TargetDemandFacts.block_0539
  · exact TargetDemandFacts.block_0540
  · exact TargetDemandFacts.block_0541
  · exact TargetDemandFacts.block_0542
  · exact TargetDemandFacts.block_0543

end SClean.TargetDemandChecks33
