import SClean.TargetDemandFacts43

namespace SClean.TargetDemandChecks43
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (688+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0688
  · exact TargetDemandFacts.block_0689
  · exact TargetDemandFacts.block_0690
  · exact TargetDemandFacts.block_0691
  · exact TargetDemandFacts.block_0692
  · exact TargetDemandFacts.block_0693
  · exact TargetDemandFacts.block_0694
  · exact TargetDemandFacts.block_0695
  · exact TargetDemandFacts.block_0696
  · exact TargetDemandFacts.block_0697
  · exact TargetDemandFacts.block_0698
  · exact TargetDemandFacts.block_0699
  · exact TargetDemandFacts.block_0700
  · exact TargetDemandFacts.block_0701
  · exact TargetDemandFacts.block_0702
  · exact TargetDemandFacts.block_0703

end SClean.TargetDemandChecks43
