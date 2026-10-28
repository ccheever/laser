import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0528 : TargetDemand.check 528 = true := by decide +kernel
theorem block_0529 : TargetDemand.check 529 = true := by decide +kernel
theorem block_0530 : TargetDemand.check 530 = true := by decide +kernel
theorem block_0531 : TargetDemand.check 531 = true := by decide +kernel
theorem block_0532 : TargetDemand.check 532 = true := by decide +kernel
theorem block_0533 : TargetDemand.check 533 = true := by decide +kernel
theorem block_0534 : TargetDemand.check 534 = true := by decide +kernel
theorem block_0535 : TargetDemand.check 535 = true := by decide +kernel
theorem block_0536 : TargetDemand.check 536 = true := by decide +kernel
theorem block_0537 : TargetDemand.check 537 = true := by decide +kernel
theorem block_0538 : TargetDemand.check 538 = true := by decide +kernel
theorem block_0539 : TargetDemand.check 539 = true := by decide +kernel
theorem block_0540 : TargetDemand.check 540 = true := by decide +kernel
theorem block_0541 : TargetDemand.check 541 = true := by decide +kernel
theorem block_0542 : TargetDemand.check 542 = true := by decide +kernel
theorem block_0543 : TargetDemand.check 543 = true := by decide +kernel

end SClean.TargetDemandFacts
