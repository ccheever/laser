import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0656 : TargetDemand.check 656 = true := by decide +kernel
theorem block_0657 : TargetDemand.check 657 = true := by decide +kernel
theorem block_0658 : TargetDemand.check 658 = true := by decide +kernel
theorem block_0659 : TargetDemand.check 659 = true := by decide +kernel
theorem block_0660 : TargetDemand.check 660 = true := by decide +kernel
theorem block_0661 : TargetDemand.check 661 = true := by decide +kernel
theorem block_0662 : TargetDemand.check 662 = true := by decide +kernel
theorem block_0663 : TargetDemand.check 663 = true := by decide +kernel
theorem block_0664 : TargetDemand.check 664 = true := by decide +kernel
theorem block_0665 : TargetDemand.check 665 = true := by decide +kernel
theorem block_0666 : TargetDemand.check 666 = true := by decide +kernel
theorem block_0667 : TargetDemand.check 667 = true := by decide +kernel
theorem block_0668 : TargetDemand.check 668 = true := by decide +kernel
theorem block_0669 : TargetDemand.check 669 = true := by decide +kernel
theorem block_0670 : TargetDemand.check 670 = true := by decide +kernel
theorem block_0671 : TargetDemand.check 671 = true := by decide +kernel

end SClean.TargetDemandFacts
