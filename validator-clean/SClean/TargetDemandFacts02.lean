import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0032 : TargetDemand.check 32 = true := by decide +kernel
theorem block_0033 : TargetDemand.check 33 = true := by decide +kernel
theorem block_0034 : TargetDemand.check 34 = true := by decide +kernel
theorem block_0035 : TargetDemand.check 35 = true := by decide +kernel
theorem block_0036 : TargetDemand.check 36 = true := by decide +kernel
theorem block_0037 : TargetDemand.check 37 = true := by decide +kernel
theorem block_0038 : TargetDemand.check 38 = true := by decide +kernel
theorem block_0039 : TargetDemand.check 39 = true := by decide +kernel
theorem block_0040 : TargetDemand.check 40 = true := by decide +kernel
theorem block_0041 : TargetDemand.check 41 = true := by decide +kernel
theorem block_0042 : TargetDemand.check 42 = true := by decide +kernel
theorem block_0043 : TargetDemand.check 43 = true := by decide +kernel
theorem block_0044 : TargetDemand.check 44 = true := by decide +kernel
theorem block_0045 : TargetDemand.check 45 = true := by decide +kernel
theorem block_0046 : TargetDemand.check 46 = true := by decide +kernel
theorem block_0047 : TargetDemand.check 47 = true := by decide +kernel

end SClean.TargetDemandFacts
