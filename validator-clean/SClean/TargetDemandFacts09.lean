import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0144 : TargetDemand.check 144 = true := by decide +kernel
theorem block_0145 : TargetDemand.check 145 = true := by decide +kernel
theorem block_0146 : TargetDemand.check 146 = true := by decide +kernel
theorem block_0147 : TargetDemand.check 147 = true := by decide +kernel
theorem block_0148 : TargetDemand.check 148 = true := by decide +kernel
theorem block_0149 : TargetDemand.check 149 = true := by decide +kernel
theorem block_0150 : TargetDemand.check 150 = true := by decide +kernel
theorem block_0151 : TargetDemand.check 151 = true := by decide +kernel
theorem block_0152 : TargetDemand.check 152 = true := by decide +kernel
theorem block_0153 : TargetDemand.check 153 = true := by decide +kernel
theorem block_0154 : TargetDemand.check 154 = true := by decide +kernel
theorem block_0155 : TargetDemand.check 155 = true := by decide +kernel
theorem block_0156 : TargetDemand.check 156 = true := by decide +kernel
theorem block_0157 : TargetDemand.check 157 = true := by decide +kernel
theorem block_0158 : TargetDemand.check 158 = true := by decide +kernel
theorem block_0159 : TargetDemand.check 159 = true := by decide +kernel

end SClean.TargetDemandFacts
