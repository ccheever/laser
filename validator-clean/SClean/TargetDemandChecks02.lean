import SClean.TargetDemandFacts02

namespace SClean.TargetDemandChecks02
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (32+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0032
  · exact TargetDemandFacts.block_0033
  · exact TargetDemandFacts.block_0034
  · exact TargetDemandFacts.block_0035
  · exact TargetDemandFacts.block_0036
  · exact TargetDemandFacts.block_0037
  · exact TargetDemandFacts.block_0038
  · exact TargetDemandFacts.block_0039
  · exact TargetDemandFacts.block_0040
  · exact TargetDemandFacts.block_0041
  · exact TargetDemandFacts.block_0042
  · exact TargetDemandFacts.block_0043
  · exact TargetDemandFacts.block_0044
  · exact TargetDemandFacts.block_0045
  · exact TargetDemandFacts.block_0046
  · exact TargetDemandFacts.block_0047

end SClean.TargetDemandChecks02
