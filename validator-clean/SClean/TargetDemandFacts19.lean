import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0304 : TargetDemand.check 304 = true := by decide +kernel
theorem block_0305 : TargetDemand.check 305 = true := by decide +kernel
theorem block_0306 : TargetDemand.check 306 = true := by decide +kernel
theorem block_0307 : TargetDemand.check 307 = true := by decide +kernel
theorem block_0308 : TargetDemand.check 308 = true := by decide +kernel
theorem block_0309 : TargetDemand.check 309 = true := by decide +kernel
theorem block_0310 : TargetDemand.check 310 = true := by decide +kernel
theorem block_0311 : TargetDemand.check 311 = true := by decide +kernel
theorem block_0312 : TargetDemand.check 312 = true := by decide +kernel
theorem block_0313 : TargetDemand.check 313 = true := by decide +kernel
theorem block_0314 : TargetDemand.check 314 = true := by decide +kernel
theorem block_0315 : TargetDemand.check 315 = true := by decide +kernel
theorem block_0316 : TargetDemand.check 316 = true := by decide +kernel
theorem block_0317 : TargetDemand.check 317 = true := by decide +kernel
theorem block_0318 : TargetDemand.check 318 = true := by decide +kernel
theorem block_0319 : TargetDemand.check 319 = true := by decide +kernel

end SClean.TargetDemandFacts
