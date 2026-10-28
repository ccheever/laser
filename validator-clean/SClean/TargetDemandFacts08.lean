import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0128 : TargetDemand.check 128 = true := by decide +kernel
theorem block_0129 : TargetDemand.check 129 = true := by decide +kernel
theorem block_0130 : TargetDemand.check 130 = true := by decide +kernel
theorem block_0131 : TargetDemand.check 131 = true := by decide +kernel
theorem block_0132 : TargetDemand.check 132 = true := by decide +kernel
theorem block_0133 : TargetDemand.check 133 = true := by decide +kernel
theorem block_0134 : TargetDemand.check 134 = true := by decide +kernel
theorem block_0135 : TargetDemand.check 135 = true := by decide +kernel
theorem block_0136 : TargetDemand.check 136 = true := by decide +kernel
theorem block_0137 : TargetDemand.check 137 = true := by decide +kernel
theorem block_0138 : TargetDemand.check 138 = true := by decide +kernel
theorem block_0139 : TargetDemand.check 139 = true := by decide +kernel
theorem block_0140 : TargetDemand.check 140 = true := by decide +kernel
theorem block_0141 : TargetDemand.check 141 = true := by decide +kernel
theorem block_0142 : TargetDemand.check 142 = true := by decide +kernel
theorem block_0143 : TargetDemand.check 143 = true := by decide +kernel

end SClean.TargetDemandFacts
