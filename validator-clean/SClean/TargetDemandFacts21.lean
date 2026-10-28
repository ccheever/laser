import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0336 : TargetDemand.check 336 = true := by decide +kernel
theorem block_0337 : TargetDemand.check 337 = true := by decide +kernel
theorem block_0338 : TargetDemand.check 338 = true := by decide +kernel
theorem block_0339 : TargetDemand.check 339 = true := by decide +kernel
theorem block_0340 : TargetDemand.check 340 = true := by decide +kernel
theorem block_0341 : TargetDemand.check 341 = true := by decide +kernel
theorem block_0342 : TargetDemand.check 342 = true := by decide +kernel
theorem block_0343 : TargetDemand.check 343 = true := by decide +kernel
theorem block_0344 : TargetDemand.check 344 = true := by decide +kernel
theorem block_0345 : TargetDemand.check 345 = true := by decide +kernel
theorem block_0346 : TargetDemand.check 346 = true := by decide +kernel
theorem block_0347 : TargetDemand.check 347 = true := by decide +kernel
theorem block_0348 : TargetDemand.check 348 = true := by decide +kernel
theorem block_0349 : TargetDemand.check 349 = true := by decide +kernel
theorem block_0350 : TargetDemand.check 350 = true := by decide +kernel
theorem block_0351 : TargetDemand.check 351 = true := by decide +kernel

end SClean.TargetDemandFacts
