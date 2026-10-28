import SClean.TargetDemandFacts23

namespace SClean.TargetDemandChecks23
-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (offset : Nat) (bound : offset < 16) : TargetDemand.check (368+offset) = true := by
  have choices : offset = 0 ∨ offset = 1 ∨ offset = 2 ∨ offset = 3 ∨ offset = 4 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7 ∨ offset = 8 ∨ offset = 9 ∨ offset = 10 ∨ offset = 11 ∨ offset = 12 ∨ offset = 13 ∨ offset = 14 ∨ offset = 15 := by omega
  rcases choices with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact TargetDemandFacts.block_0368
  · exact TargetDemandFacts.block_0369
  · exact TargetDemandFacts.block_0370
  · exact TargetDemandFacts.block_0371
  · exact TargetDemandFacts.block_0372
  · exact TargetDemandFacts.block_0373
  · exact TargetDemandFacts.block_0374
  · exact TargetDemandFacts.block_0375
  · exact TargetDemandFacts.block_0376
  · exact TargetDemandFacts.block_0377
  · exact TargetDemandFacts.block_0378
  · exact TargetDemandFacts.block_0379
  · exact TargetDemandFacts.block_0380
  · exact TargetDemandFacts.block_0381
  · exact TargetDemandFacts.block_0382
  · exact TargetDemandFacts.block_0383

end SClean.TargetDemandChecks23
