import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0112 : TargetDemand.check 112 = true := by decide +kernel
theorem block_0113 : TargetDemand.check 113 = true := by decide +kernel
theorem block_0114 : TargetDemand.check 114 = true := by decide +kernel
theorem block_0115 : TargetDemand.check 115 = true := by decide +kernel
theorem block_0116 : TargetDemand.check 116 = true := by decide +kernel
theorem block_0117 : TargetDemand.check 117 = true := by decide +kernel
theorem block_0118 : TargetDemand.check 118 = true := by decide +kernel
theorem block_0119 : TargetDemand.check 119 = true := by decide +kernel
theorem block_0120 : TargetDemand.check 120 = true := by decide +kernel
theorem block_0121 : TargetDemand.check 121 = true := by decide +kernel
theorem block_0122 : TargetDemand.check 122 = true := by decide +kernel
theorem block_0123 : TargetDemand.check 123 = true := by decide +kernel
theorem block_0124 : TargetDemand.check 124 = true := by decide +kernel
theorem block_0125 : TargetDemand.check 125 = true := by decide +kernel
theorem block_0126 : TargetDemand.check 126 = true := by decide +kernel
theorem block_0127 : TargetDemand.check 127 = true := by decide +kernel

end SClean.TargetDemandFacts
