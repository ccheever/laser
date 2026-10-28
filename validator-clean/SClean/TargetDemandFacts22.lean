import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0352 : TargetDemand.check 352 = true := by decide +kernel
theorem block_0353 : TargetDemand.check 353 = true := by decide +kernel
theorem block_0354 : TargetDemand.check 354 = true := by decide +kernel
theorem block_0355 : TargetDemand.check 355 = true := by decide +kernel
theorem block_0356 : TargetDemand.check 356 = true := by decide +kernel
theorem block_0357 : TargetDemand.check 357 = true := by decide +kernel
theorem block_0358 : TargetDemand.check 358 = true := by decide +kernel
theorem block_0359 : TargetDemand.check 359 = true := by decide +kernel
theorem block_0360 : TargetDemand.check 360 = true := by decide +kernel
theorem block_0361 : TargetDemand.check 361 = true := by decide +kernel
theorem block_0362 : TargetDemand.check 362 = true := by decide +kernel
theorem block_0363 : TargetDemand.check 363 = true := by decide +kernel
theorem block_0364 : TargetDemand.check 364 = true := by decide +kernel
theorem block_0365 : TargetDemand.check 365 = true := by decide +kernel
theorem block_0366 : TargetDemand.check 366 = true := by decide +kernel
theorem block_0367 : TargetDemand.check 367 = true := by decide +kernel

end SClean.TargetDemandFacts
