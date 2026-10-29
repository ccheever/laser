import SClean.TargetDemandFacts49

namespace SClean.TargetDemandChecks49
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (784+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0784
  · exact TargetDemandFacts.block_0785
  · exact TargetDemandFacts.block_0786
  · exact TargetDemandFacts.block_0787
  · exact TargetDemandFacts.block_0788
  · exact TargetDemandFacts.block_0789
  · exact TargetDemandFacts.block_0790
  · exact TargetDemandFacts.block_0791
  · exact TargetDemandFacts.block_0792
  · exact TargetDemandFacts.block_0793
  · exact TargetDemandFacts.block_0794
  · exact TargetDemandFacts.block_0795
  · exact TargetDemandFacts.block_0796
  · exact TargetDemandFacts.block_0797
  · exact TargetDemandFacts.block_0798
  · exact TargetDemandFacts.block_0799

end SClean.TargetDemandChecks49
