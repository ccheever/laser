import SClean.TargetDemandFacts45

namespace SClean.TargetDemandChecks45
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (720+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0720
  · exact TargetDemandFacts.block_0721
  · exact TargetDemandFacts.block_0722
  · exact TargetDemandFacts.block_0723
  · exact TargetDemandFacts.block_0724
  · exact TargetDemandFacts.block_0725
  · exact TargetDemandFacts.block_0726
  · exact TargetDemandFacts.block_0727
  · exact TargetDemandFacts.block_0728
  · exact TargetDemandFacts.block_0729
  · exact TargetDemandFacts.block_0730
  · exact TargetDemandFacts.block_0731
  · exact TargetDemandFacts.block_0732
  · exact TargetDemandFacts.block_0733
  · exact TargetDemandFacts.block_0734
  · exact TargetDemandFacts.block_0735

end SClean.TargetDemandChecks45
