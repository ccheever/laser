import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0448 : TargetDemand.check 448 = true := by decide +kernel
theorem block_0449 : TargetDemand.check 449 = true := by decide +kernel
theorem block_0450 : TargetDemand.check 450 = true := by decide +kernel
theorem block_0451 : TargetDemand.check 451 = true := by decide +kernel
theorem block_0452 : TargetDemand.check 452 = true := by decide +kernel
theorem block_0453 : TargetDemand.check 453 = true := by decide +kernel
theorem block_0454 : TargetDemand.check 454 = true := by decide +kernel
theorem block_0455 : TargetDemand.check 455 = true := by decide +kernel
theorem block_0456 : TargetDemand.check 456 = true := by decide +kernel
theorem block_0457 : TargetDemand.check 457 = true := by decide +kernel
theorem block_0458 : TargetDemand.check 458 = true := by decide +kernel
theorem block_0459 : TargetDemand.check 459 = true := by decide +kernel
theorem block_0460 : TargetDemand.check 460 = true := by decide +kernel
theorem block_0461 : TargetDemand.check 461 = true := by decide +kernel
theorem block_0462 : TargetDemand.check 462 = true := by decide +kernel
theorem block_0463 : TargetDemand.check 463 = true := by decide +kernel

end SClean.TargetDemandFacts
