import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0096 : TargetDemand.check 96 = true := by decide +kernel
theorem block_0097 : TargetDemand.check 97 = true := by decide +kernel
theorem block_0098 : TargetDemand.check 98 = true := by decide +kernel
theorem block_0099 : TargetDemand.check 99 = true := by decide +kernel
theorem block_0100 : TargetDemand.check 100 = true := by decide +kernel
theorem block_0101 : TargetDemand.check 101 = true := by decide +kernel
theorem block_0102 : TargetDemand.check 102 = true := by decide +kernel
theorem block_0103 : TargetDemand.check 103 = true := by decide +kernel
theorem block_0104 : TargetDemand.check 104 = true := by decide +kernel
theorem block_0105 : TargetDemand.check 105 = true := by decide +kernel
theorem block_0106 : TargetDemand.check 106 = true := by decide +kernel
theorem block_0107 : TargetDemand.check 107 = true := by decide +kernel
theorem block_0108 : TargetDemand.check 108 = true := by decide +kernel
theorem block_0109 : TargetDemand.check 109 = true := by decide +kernel
theorem block_0110 : TargetDemand.check 110 = true := by decide +kernel
theorem block_0111 : TargetDemand.check 111 = true := by decide +kernel

end SClean.TargetDemandFacts
