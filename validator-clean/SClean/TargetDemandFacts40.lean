import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0640 : TargetDemand.check 640 = true := by decide +kernel
theorem block_0641 : TargetDemand.check 641 = true := by decide +kernel
theorem block_0642 : TargetDemand.check 642 = true := by decide +kernel
theorem block_0643 : TargetDemand.check 643 = true := by decide +kernel
theorem block_0644 : TargetDemand.check 644 = true := by decide +kernel
theorem block_0645 : TargetDemand.check 645 = true := by decide +kernel
theorem block_0646 : TargetDemand.check 646 = true := by decide +kernel
theorem block_0647 : TargetDemand.check 647 = true := by decide +kernel
theorem block_0648 : TargetDemand.check 648 = true := by decide +kernel
theorem block_0649 : TargetDemand.check 649 = true := by decide +kernel
theorem block_0650 : TargetDemand.check 650 = true := by decide +kernel
theorem block_0651 : TargetDemand.check 651 = true := by decide +kernel
theorem block_0652 : TargetDemand.check 652 = true := by decide +kernel
theorem block_0653 : TargetDemand.check 653 = true := by decide +kernel
theorem block_0654 : TargetDemand.check 654 = true := by decide +kernel
theorem block_0655 : TargetDemand.check 655 = true := by decide +kernel

end SClean.TargetDemandFacts
