import SClean.TargetDemandFacts25

namespace SClean.TargetDemandChecks25
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (400+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0400
  · exact TargetDemandFacts.block_0401
  · exact TargetDemandFacts.block_0402
  · exact TargetDemandFacts.block_0403
  · exact TargetDemandFacts.block_0404
  · exact TargetDemandFacts.block_0405
  · exact TargetDemandFacts.block_0406
  · exact TargetDemandFacts.block_0407
  · exact TargetDemandFacts.block_0408
  · exact TargetDemandFacts.block_0409
  · exact TargetDemandFacts.block_0410
  · exact TargetDemandFacts.block_0411
  · exact TargetDemandFacts.block_0412
  · exact TargetDemandFacts.block_0413
  · exact TargetDemandFacts.block_0414
  · exact TargetDemandFacts.block_0415

end SClean.TargetDemandChecks25
