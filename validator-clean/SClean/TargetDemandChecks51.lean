import SClean.TargetDemandFacts51

namespace SClean.TargetDemandChecks51
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (816+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0816
  · exact TargetDemandFacts.block_0817
  · exact TargetDemandFacts.block_0818
  · exact TargetDemandFacts.block_0819
  · exact TargetDemandFacts.block_0820
  · exact TargetDemandFacts.block_0821
  · exact TargetDemandFacts.block_0822
  · exact TargetDemandFacts.block_0823
  · exact TargetDemandFacts.block_0824
  · exact TargetDemandFacts.block_0825
  · exact TargetDemandFacts.block_0826
  · exact TargetDemandFacts.block_0827
  · exact TargetDemandFacts.block_0828
  · exact TargetDemandFacts.block_0829
  · exact TargetDemandFacts.block_0830
  · exact TargetDemandFacts.block_0831

end SClean.TargetDemandChecks51
