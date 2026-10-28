import SClean.TargetDemandFacts53

namespace SClean.TargetDemandChecks53
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (848+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0848
  · exact TargetDemandFacts.block_0849
  · exact TargetDemandFacts.block_0850
  · exact TargetDemandFacts.block_0851
  · exact TargetDemandFacts.block_0852
  · exact TargetDemandFacts.block_0853
  · exact TargetDemandFacts.block_0854
  · exact TargetDemandFacts.block_0855
  · exact TargetDemandFacts.block_0856
  · exact TargetDemandFacts.block_0857
  · exact TargetDemandFacts.block_0858
  · exact TargetDemandFacts.block_0859
  · exact TargetDemandFacts.block_0860
  · exact TargetDemandFacts.block_0861
  · exact TargetDemandFacts.block_0862
  · exact TargetDemandFacts.block_0863

end SClean.TargetDemandChecks53
