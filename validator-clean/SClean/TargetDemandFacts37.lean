import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0592 : TargetDemand.check 592 = true := by decide +kernel
theorem block_0593 : TargetDemand.check 593 = true := by decide +kernel
theorem block_0594 : TargetDemand.check 594 = true := by decide +kernel
theorem block_0595 : TargetDemand.check 595 = true := by decide +kernel
theorem block_0596 : TargetDemand.check 596 = true := by decide +kernel
theorem block_0597 : TargetDemand.check 597 = true := by decide +kernel
theorem block_0598 : TargetDemand.check 598 = true := by decide +kernel
theorem block_0599 : TargetDemand.check 599 = true := by decide +kernel
theorem block_0600 : TargetDemand.check 600 = true := by decide +kernel
theorem block_0601 : TargetDemand.check 601 = true := by decide +kernel
theorem block_0602 : TargetDemand.check 602 = true := by decide +kernel
theorem block_0603 : TargetDemand.check 603 = true := by decide +kernel
theorem block_0604 : TargetDemand.check 604 = true := by decide +kernel
theorem block_0605 : TargetDemand.check 605 = true := by decide +kernel
theorem block_0606 : TargetDemand.check 606 = true := by decide +kernel
theorem block_0607 : TargetDemand.check 607 = true := by decide +kernel

end SClean.TargetDemandFacts
