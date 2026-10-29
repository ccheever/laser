import SClean.TargetDemandFacts38

namespace SClean.TargetDemandChecks38
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (608+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0608
  · exact TargetDemandFacts.block_0609
  · exact TargetDemandFacts.block_0610
  · exact TargetDemandFacts.block_0611
  · exact TargetDemandFacts.block_0612
  · exact TargetDemandFacts.block_0613
  · exact TargetDemandFacts.block_0614
  · exact TargetDemandFacts.block_0615
  · exact TargetDemandFacts.block_0616
  · exact TargetDemandFacts.block_0617
  · exact TargetDemandFacts.block_0618
  · exact TargetDemandFacts.block_0619
  · exact TargetDemandFacts.block_0620
  · exact TargetDemandFacts.block_0621
  · exact TargetDemandFacts.block_0622
  · exact TargetDemandFacts.block_0623

end SClean.TargetDemandChecks38
