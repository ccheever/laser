import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0736 : TargetDemand.check 736 = true := by decide +kernel
theorem block_0737 : TargetDemand.check 737 = true := by decide +kernel
theorem block_0738 : TargetDemand.check 738 = true := by decide +kernel
theorem block_0739 : TargetDemand.check 739 = true := by decide +kernel
theorem block_0740 : TargetDemand.check 740 = true := by decide +kernel
theorem block_0741 : TargetDemand.check 741 = true := by decide +kernel
theorem block_0742 : TargetDemand.check 742 = true := by decide +kernel
theorem block_0743 : TargetDemand.check 743 = true := by decide +kernel
theorem block_0744 : TargetDemand.check 744 = true := by decide +kernel
theorem block_0745 : TargetDemand.check 745 = true := by decide +kernel
theorem block_0746 : TargetDemand.check 746 = true := by decide +kernel
theorem block_0747 : TargetDemand.check 747 = true := by decide +kernel
theorem block_0748 : TargetDemand.check 748 = true := by decide +kernel
theorem block_0749 : TargetDemand.check 749 = true := by decide +kernel
theorem block_0750 : TargetDemand.check 750 = true := by decide +kernel
theorem block_0751 : TargetDemand.check 751 = true := by decide +kernel

end SClean.TargetDemandFacts
