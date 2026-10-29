import SClean.TargetDemandFacts32

namespace SClean.TargetDemandChecks32
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (512+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0512
  · exact TargetDemandFacts.block_0513
  · exact TargetDemandFacts.block_0514
  · exact TargetDemandFacts.block_0515
  · exact TargetDemandFacts.block_0516
  · exact TargetDemandFacts.block_0517
  · exact TargetDemandFacts.block_0518
  · exact TargetDemandFacts.block_0519
  · exact TargetDemandFacts.block_0520
  · exact TargetDemandFacts.block_0521
  · exact TargetDemandFacts.block_0522
  · exact TargetDemandFacts.block_0523
  · exact TargetDemandFacts.block_0524
  · exact TargetDemandFacts.block_0525
  · exact TargetDemandFacts.block_0526
  · exact TargetDemandFacts.block_0527

end SClean.TargetDemandChecks32
