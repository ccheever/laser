import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0048 : TargetDemand.check 48 = true := by decide +kernel
theorem block_0049 : TargetDemand.check 49 = true := by decide +kernel
theorem block_0050 : TargetDemand.check 50 = true := by decide +kernel
theorem block_0051 : TargetDemand.check 51 = true := by decide +kernel
theorem block_0052 : TargetDemand.check 52 = true := by decide +kernel
theorem block_0053 : TargetDemand.check 53 = true := by decide +kernel
theorem block_0054 : TargetDemand.check 54 = true := by decide +kernel
theorem block_0055 : TargetDemand.check 55 = true := by decide +kernel
theorem block_0056 : TargetDemand.check 56 = true := by decide +kernel
theorem block_0057 : TargetDemand.check 57 = true := by decide +kernel
theorem block_0058 : TargetDemand.check 58 = true := by decide +kernel
theorem block_0059 : TargetDemand.check 59 = true := by decide +kernel
theorem block_0060 : TargetDemand.check 60 = true := by decide +kernel
theorem block_0061 : TargetDemand.check 61 = true := by decide +kernel
theorem block_0062 : TargetDemand.check 62 = true := by decide +kernel
theorem block_0063 : TargetDemand.check 63 = true := by decide +kernel

end SClean.TargetDemandFacts
