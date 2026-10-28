import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0480 : TargetDemand.check 480 = true := by decide +kernel
theorem block_0481 : TargetDemand.check 481 = true := by decide +kernel
theorem block_0482 : TargetDemand.check 482 = true := by decide +kernel
theorem block_0483 : TargetDemand.check 483 = true := by decide +kernel
theorem block_0484 : TargetDemand.check 484 = true := by decide +kernel
theorem block_0485 : TargetDemand.check 485 = true := by decide +kernel
theorem block_0486 : TargetDemand.check 486 = true := by decide +kernel
theorem block_0487 : TargetDemand.check 487 = true := by decide +kernel
theorem block_0488 : TargetDemand.check 488 = true := by decide +kernel
theorem block_0489 : TargetDemand.check 489 = true := by decide +kernel
theorem block_0490 : TargetDemand.check 490 = true := by decide +kernel
theorem block_0491 : TargetDemand.check 491 = true := by decide +kernel
theorem block_0492 : TargetDemand.check 492 = true := by decide +kernel
theorem block_0493 : TargetDemand.check 493 = true := by decide +kernel
theorem block_0494 : TargetDemand.check 494 = true := by decide +kernel
theorem block_0495 : TargetDemand.check 495 = true := by decide +kernel

end SClean.TargetDemandFacts
