import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0880 : TargetDemand.check 880 = true := by decide +kernel
theorem block_0881 : TargetDemand.check 881 = true := by decide +kernel
theorem block_0882 : TargetDemand.check 882 = true := by decide +kernel
theorem block_0883 : TargetDemand.check 883 = true := by decide +kernel
theorem block_0884 : TargetDemand.check 884 = true := by decide +kernel
theorem block_0885 : TargetDemand.check 885 = true := by decide +kernel
theorem block_0886 : TargetDemand.check 886 = true := by decide +kernel
theorem block_0887 : TargetDemand.check 887 = true := by decide +kernel
theorem block_0888 : TargetDemand.check 888 = true := by decide +kernel
theorem block_0889 : TargetDemand.check 889 = true := by decide +kernel
theorem block_0890 : TargetDemand.check 890 = true := by decide +kernel
theorem block_0891 : TargetDemand.check 891 = true := by decide +kernel
theorem block_0892 : TargetDemand.check 892 = true := by decide +kernel
theorem block_0893 : TargetDemand.check 893 = true := by decide +kernel
theorem block_0894 : TargetDemand.check 894 = true := by decide +kernel
theorem block_0895 : TargetDemand.check 895 = true := by decide +kernel

end SClean.TargetDemandFacts
