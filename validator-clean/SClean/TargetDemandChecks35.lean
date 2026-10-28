import SClean.TargetDemandFacts35

namespace SClean.TargetDemandChecks35
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (560+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0560
  · exact TargetDemandFacts.block_0561
  · exact TargetDemandFacts.block_0562
  · exact TargetDemandFacts.block_0563
  · exact TargetDemandFacts.block_0564
  · exact TargetDemandFacts.block_0565
  · exact TargetDemandFacts.block_0566
  · exact TargetDemandFacts.block_0567
  · exact TargetDemandFacts.block_0568
  · exact TargetDemandFacts.block_0569
  · exact TargetDemandFacts.block_0570
  · exact TargetDemandFacts.block_0571
  · exact TargetDemandFacts.block_0572
  · exact TargetDemandFacts.block_0573
  · exact TargetDemandFacts.block_0574
  · exact TargetDemandFacts.block_0575

end SClean.TargetDemandChecks35
