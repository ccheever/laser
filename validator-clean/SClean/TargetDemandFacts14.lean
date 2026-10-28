import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0224 : TargetDemand.check 224 = true := by decide +kernel
theorem block_0225 : TargetDemand.check 225 = true := by decide +kernel
theorem block_0226 : TargetDemand.check 226 = true := by decide +kernel
theorem block_0227 : TargetDemand.check 227 = true := by decide +kernel
theorem block_0228 : TargetDemand.check 228 = true := by decide +kernel
theorem block_0229 : TargetDemand.check 229 = true := by decide +kernel
theorem block_0230 : TargetDemand.check 230 = true := by decide +kernel
theorem block_0231 : TargetDemand.check 231 = true := by decide +kernel
theorem block_0232 : TargetDemand.check 232 = true := by decide +kernel
theorem block_0233 : TargetDemand.check 233 = true := by decide +kernel
theorem block_0234 : TargetDemand.check 234 = true := by decide +kernel
theorem block_0235 : TargetDemand.check 235 = true := by decide +kernel
theorem block_0236 : TargetDemand.check 236 = true := by decide +kernel
theorem block_0237 : TargetDemand.check 237 = true := by decide +kernel
theorem block_0238 : TargetDemand.check 238 = true := by decide +kernel
theorem block_0239 : TargetDemand.check 239 = true := by decide +kernel

end SClean.TargetDemandFacts
