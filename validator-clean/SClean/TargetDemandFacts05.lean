import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0080 : TargetDemand.check 80 = true := by decide +kernel
theorem block_0081 : TargetDemand.check 81 = true := by decide +kernel
theorem block_0082 : TargetDemand.check 82 = true := by decide +kernel
theorem block_0083 : TargetDemand.check 83 = true := by decide +kernel
theorem block_0084 : TargetDemand.check 84 = true := by decide +kernel
theorem block_0085 : TargetDemand.check 85 = true := by decide +kernel
theorem block_0086 : TargetDemand.check 86 = true := by decide +kernel
theorem block_0087 : TargetDemand.check 87 = true := by decide +kernel
theorem block_0088 : TargetDemand.check 88 = true := by decide +kernel
theorem block_0089 : TargetDemand.check 89 = true := by decide +kernel
theorem block_0090 : TargetDemand.check 90 = true := by decide +kernel
theorem block_0091 : TargetDemand.check 91 = true := by decide +kernel
theorem block_0092 : TargetDemand.check 92 = true := by decide +kernel
theorem block_0093 : TargetDemand.check 93 = true := by decide +kernel
theorem block_0094 : TargetDemand.check 94 = true := by decide +kernel
theorem block_0095 : TargetDemand.check 95 = true := by decide +kernel

end SClean.TargetDemandFacts
