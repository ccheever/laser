import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0848 : TargetDemand.check 848 = true := by decide +kernel
theorem block_0849 : TargetDemand.check 849 = true := by decide +kernel
theorem block_0850 : TargetDemand.check 850 = true := by decide +kernel
theorem block_0851 : TargetDemand.check 851 = true := by decide +kernel
theorem block_0852 : TargetDemand.check 852 = true := by decide +kernel
theorem block_0853 : TargetDemand.check 853 = true := by decide +kernel
theorem block_0854 : TargetDemand.check 854 = true := by decide +kernel
theorem block_0855 : TargetDemand.check 855 = true := by decide +kernel
theorem block_0856 : TargetDemand.check 856 = true := by decide +kernel
theorem block_0857 : TargetDemand.check 857 = true := by decide +kernel
theorem block_0858 : TargetDemand.check 858 = true := by decide +kernel
theorem block_0859 : TargetDemand.check 859 = true := by decide +kernel
theorem block_0860 : TargetDemand.check 860 = true := by decide +kernel
theorem block_0861 : TargetDemand.check 861 = true := by decide +kernel
theorem block_0862 : TargetDemand.check 862 = true := by decide +kernel
theorem block_0863 : TargetDemand.check 863 = true := by decide +kernel

end SClean.TargetDemandFacts
