import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0768 : TargetDemand.check 768 = true := by decide +kernel
theorem block_0769 : TargetDemand.check 769 = true := by decide +kernel
theorem block_0770 : TargetDemand.check 770 = true := by decide +kernel
theorem block_0771 : TargetDemand.check 771 = true := by decide +kernel
theorem block_0772 : TargetDemand.check 772 = true := by decide +kernel
theorem block_0773 : TargetDemand.check 773 = true := by decide +kernel
theorem block_0774 : TargetDemand.check 774 = true := by decide +kernel
theorem block_0775 : TargetDemand.check 775 = true := by decide +kernel
theorem block_0776 : TargetDemand.check 776 = true := by decide +kernel
theorem block_0777 : TargetDemand.check 777 = true := by decide +kernel
theorem block_0778 : TargetDemand.check 778 = true := by decide +kernel
theorem block_0779 : TargetDemand.check 779 = true := by decide +kernel
theorem block_0780 : TargetDemand.check 780 = true := by decide +kernel
theorem block_0781 : TargetDemand.check 781 = true := by decide +kernel
theorem block_0782 : TargetDemand.check 782 = true := by decide +kernel
theorem block_0783 : TargetDemand.check 783 = true := by decide +kernel

end SClean.TargetDemandFacts
