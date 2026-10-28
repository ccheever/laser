import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0384 : TargetDemand.check 384 = true := by decide +kernel
theorem block_0385 : TargetDemand.check 385 = true := by decide +kernel
theorem block_0386 : TargetDemand.check 386 = true := by decide +kernel
theorem block_0387 : TargetDemand.check 387 = true := by decide +kernel
theorem block_0388 : TargetDemand.check 388 = true := by decide +kernel
theorem block_0389 : TargetDemand.check 389 = true := by decide +kernel
theorem block_0390 : TargetDemand.check 390 = true := by decide +kernel
theorem block_0391 : TargetDemand.check 391 = true := by decide +kernel
theorem block_0392 : TargetDemand.check 392 = true := by decide +kernel
theorem block_0393 : TargetDemand.check 393 = true := by decide +kernel
theorem block_0394 : TargetDemand.check 394 = true := by decide +kernel
theorem block_0395 : TargetDemand.check 395 = true := by decide +kernel
theorem block_0396 : TargetDemand.check 396 = true := by decide +kernel
theorem block_0397 : TargetDemand.check 397 = true := by decide +kernel
theorem block_0398 : TargetDemand.check 398 = true := by decide +kernel
theorem block_0399 : TargetDemand.check 399 = true := by decide +kernel

end SClean.TargetDemandFacts
