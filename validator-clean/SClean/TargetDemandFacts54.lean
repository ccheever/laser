import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0864 : TargetDemand.check 864 = true := by decide +kernel
theorem block_0865 : TargetDemand.check 865 = true := by decide +kernel
theorem block_0866 : TargetDemand.check 866 = true := by decide +kernel
theorem block_0867 : TargetDemand.check 867 = true := by decide +kernel
theorem block_0868 : TargetDemand.check 868 = true := by decide +kernel
theorem block_0869 : TargetDemand.check 869 = true := by decide +kernel
theorem block_0870 : TargetDemand.check 870 = true := by decide +kernel
theorem block_0871 : TargetDemand.check 871 = true := by decide +kernel
theorem block_0872 : TargetDemand.check 872 = true := by decide +kernel
theorem block_0873 : TargetDemand.check 873 = true := by decide +kernel
theorem block_0874 : TargetDemand.check 874 = true := by decide +kernel
theorem block_0875 : TargetDemand.check 875 = true := by decide +kernel
theorem block_0876 : TargetDemand.check 876 = true := by decide +kernel
theorem block_0877 : TargetDemand.check 877 = true := by decide +kernel
theorem block_0878 : TargetDemand.check 878 = true := by decide +kernel
theorem block_0879 : TargetDemand.check 879 = true := by decide +kernel

end SClean.TargetDemandFacts
