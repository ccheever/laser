import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0432 : TargetDemand.check 432 = true := by decide +kernel
theorem block_0433 : TargetDemand.check 433 = true := by decide +kernel
theorem block_0434 : TargetDemand.check 434 = true := by decide +kernel
theorem block_0435 : TargetDemand.check 435 = true := by decide +kernel
theorem block_0436 : TargetDemand.check 436 = true := by decide +kernel
theorem block_0437 : TargetDemand.check 437 = true := by decide +kernel
theorem block_0438 : TargetDemand.check 438 = true := by decide +kernel
theorem block_0439 : TargetDemand.check 439 = true := by decide +kernel
theorem block_0440 : TargetDemand.check 440 = true := by decide +kernel
theorem block_0441 : TargetDemand.check 441 = true := by decide +kernel
theorem block_0442 : TargetDemand.check 442 = true := by decide +kernel
theorem block_0443 : TargetDemand.check 443 = true := by decide +kernel
theorem block_0444 : TargetDemand.check 444 = true := by decide +kernel
theorem block_0445 : TargetDemand.check 445 = true := by decide +kernel
theorem block_0446 : TargetDemand.check 446 = true := by decide +kernel
theorem block_0447 : TargetDemand.check 447 = true := by decide +kernel

end SClean.TargetDemandFacts
