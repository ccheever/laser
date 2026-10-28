import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0816 : TargetDemand.check 816 = true := by decide +kernel
theorem block_0817 : TargetDemand.check 817 = true := by decide +kernel
theorem block_0818 : TargetDemand.check 818 = true := by decide +kernel
theorem block_0819 : TargetDemand.check 819 = true := by decide +kernel
theorem block_0820 : TargetDemand.check 820 = true := by decide +kernel
theorem block_0821 : TargetDemand.check 821 = true := by decide +kernel
theorem block_0822 : TargetDemand.check 822 = true := by decide +kernel
theorem block_0823 : TargetDemand.check 823 = true := by decide +kernel
theorem block_0824 : TargetDemand.check 824 = true := by decide +kernel
theorem block_0825 : TargetDemand.check 825 = true := by decide +kernel
theorem block_0826 : TargetDemand.check 826 = true := by decide +kernel
theorem block_0827 : TargetDemand.check 827 = true := by decide +kernel
theorem block_0828 : TargetDemand.check 828 = true := by decide +kernel
theorem block_0829 : TargetDemand.check 829 = true := by decide +kernel
theorem block_0830 : TargetDemand.check 830 = true := by decide +kernel
theorem block_0831 : TargetDemand.check 831 = true := by decide +kernel

end SClean.TargetDemandFacts
