import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0560 : TargetDemand.check 560 = true := by decide +kernel
theorem block_0561 : TargetDemand.check 561 = true := by decide +kernel
theorem block_0562 : TargetDemand.check 562 = true := by decide +kernel
theorem block_0563 : TargetDemand.check 563 = true := by decide +kernel
theorem block_0564 : TargetDemand.check 564 = true := by decide +kernel
theorem block_0565 : TargetDemand.check 565 = true := by decide +kernel
theorem block_0566 : TargetDemand.check 566 = true := by decide +kernel
theorem block_0567 : TargetDemand.check 567 = true := by decide +kernel
theorem block_0568 : TargetDemand.check 568 = true := by decide +kernel
theorem block_0569 : TargetDemand.check 569 = true := by decide +kernel
theorem block_0570 : TargetDemand.check 570 = true := by decide +kernel
theorem block_0571 : TargetDemand.check 571 = true := by decide +kernel
theorem block_0572 : TargetDemand.check 572 = true := by decide +kernel
theorem block_0573 : TargetDemand.check 573 = true := by decide +kernel
theorem block_0574 : TargetDemand.check 574 = true := by decide +kernel
theorem block_0575 : TargetDemand.check 575 = true := by decide +kernel

end SClean.TargetDemandFacts
