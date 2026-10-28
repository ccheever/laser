import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0576 : TargetDemand.check 576 = true := by decide +kernel
theorem block_0577 : TargetDemand.check 577 = true := by decide +kernel
theorem block_0578 : TargetDemand.check 578 = true := by decide +kernel
theorem block_0579 : TargetDemand.check 579 = true := by decide +kernel
theorem block_0580 : TargetDemand.check 580 = true := by decide +kernel
theorem block_0581 : TargetDemand.check 581 = true := by decide +kernel
theorem block_0582 : TargetDemand.check 582 = true := by decide +kernel
theorem block_0583 : TargetDemand.check 583 = true := by decide +kernel
theorem block_0584 : TargetDemand.check 584 = true := by decide +kernel
theorem block_0585 : TargetDemand.check 585 = true := by decide +kernel
theorem block_0586 : TargetDemand.check 586 = true := by decide +kernel
theorem block_0587 : TargetDemand.check 587 = true := by decide +kernel
theorem block_0588 : TargetDemand.check 588 = true := by decide +kernel
theorem block_0589 : TargetDemand.check 589 = true := by decide +kernel
theorem block_0590 : TargetDemand.check 590 = true := by decide +kernel
theorem block_0591 : TargetDemand.check 591 = true := by decide +kernel

end SClean.TargetDemandFacts
