import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0256 : TargetDemand.check 256 = true := by decide +kernel
theorem block_0257 : TargetDemand.check 257 = true := by decide +kernel
theorem block_0258 : TargetDemand.check 258 = true := by decide +kernel
theorem block_0259 : TargetDemand.check 259 = true := by decide +kernel
theorem block_0260 : TargetDemand.check 260 = true := by decide +kernel
theorem block_0261 : TargetDemand.check 261 = true := by decide +kernel
theorem block_0262 : TargetDemand.check 262 = true := by decide +kernel
theorem block_0263 : TargetDemand.check 263 = true := by decide +kernel
theorem block_0264 : TargetDemand.check 264 = true := by decide +kernel
theorem block_0265 : TargetDemand.check 265 = true := by decide +kernel
theorem block_0266 : TargetDemand.check 266 = true := by decide +kernel
theorem block_0267 : TargetDemand.check 267 = true := by decide +kernel
theorem block_0268 : TargetDemand.check 268 = true := by decide +kernel
theorem block_0269 : TargetDemand.check 269 = true := by decide +kernel
theorem block_0270 : TargetDemand.check 270 = true := by decide +kernel
theorem block_0271 : TargetDemand.check 271 = true := by decide +kernel

end SClean.TargetDemandFacts
