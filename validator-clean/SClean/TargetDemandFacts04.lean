import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0064 : TargetDemand.check 64 = true := by decide +kernel
theorem block_0065 : TargetDemand.check 65 = true := by decide +kernel
theorem block_0066 : TargetDemand.check 66 = true := by decide +kernel
theorem block_0067 : TargetDemand.check 67 = true := by decide +kernel
theorem block_0068 : TargetDemand.check 68 = true := by decide +kernel
theorem block_0069 : TargetDemand.check 69 = true := by decide +kernel
theorem block_0070 : TargetDemand.check 70 = true := by decide +kernel
theorem block_0071 : TargetDemand.check 71 = true := by decide +kernel
theorem block_0072 : TargetDemand.check 72 = true := by decide +kernel
theorem block_0073 : TargetDemand.check 73 = true := by decide +kernel
theorem block_0074 : TargetDemand.check 74 = true := by decide +kernel
theorem block_0075 : TargetDemand.check 75 = true := by decide +kernel
theorem block_0076 : TargetDemand.check 76 = true := by decide +kernel
theorem block_0077 : TargetDemand.check 77 = true := by decide +kernel
theorem block_0078 : TargetDemand.check 78 = true := by decide +kernel
theorem block_0079 : TargetDemand.check 79 = true := by decide +kernel

end SClean.TargetDemandFacts
