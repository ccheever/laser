import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0832 : TargetDemand.check 832 = true := by decide +kernel
theorem block_0833 : TargetDemand.check 833 = true := by decide +kernel
theorem block_0834 : TargetDemand.check 834 = true := by decide +kernel
theorem block_0835 : TargetDemand.check 835 = true := by decide +kernel
theorem block_0836 : TargetDemand.check 836 = true := by decide +kernel
theorem block_0837 : TargetDemand.check 837 = true := by decide +kernel
theorem block_0838 : TargetDemand.check 838 = true := by decide +kernel
theorem block_0839 : TargetDemand.check 839 = true := by decide +kernel
theorem block_0840 : TargetDemand.check 840 = true := by decide +kernel
theorem block_0841 : TargetDemand.check 841 = true := by decide +kernel
theorem block_0842 : TargetDemand.check 842 = true := by decide +kernel
theorem block_0843 : TargetDemand.check 843 = true := by decide +kernel
theorem block_0844 : TargetDemand.check 844 = true := by decide +kernel
theorem block_0845 : TargetDemand.check 845 = true := by decide +kernel
theorem block_0846 : TargetDemand.check 846 = true := by decide +kernel
theorem block_0847 : TargetDemand.check 847 = true := by decide +kernel

end SClean.TargetDemandFacts
