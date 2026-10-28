import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0544 : TargetDemand.check 544 = true := by decide +kernel
theorem block_0545 : TargetDemand.check 545 = true := by decide +kernel
theorem block_0546 : TargetDemand.check 546 = true := by decide +kernel
theorem block_0547 : TargetDemand.check 547 = true := by decide +kernel
theorem block_0548 : TargetDemand.check 548 = true := by decide +kernel
theorem block_0549 : TargetDemand.check 549 = true := by decide +kernel
theorem block_0550 : TargetDemand.check 550 = true := by decide +kernel
theorem block_0551 : TargetDemand.check 551 = true := by decide +kernel
theorem block_0552 : TargetDemand.check 552 = true := by decide +kernel
theorem block_0553 : TargetDemand.check 553 = true := by decide +kernel
theorem block_0554 : TargetDemand.check 554 = true := by decide +kernel
theorem block_0555 : TargetDemand.check 555 = true := by decide +kernel
theorem block_0556 : TargetDemand.check 556 = true := by decide +kernel
theorem block_0557 : TargetDemand.check 557 = true := by decide +kernel
theorem block_0558 : TargetDemand.check 558 = true := by decide +kernel
theorem block_0559 : TargetDemand.check 559 = true := by decide +kernel

end SClean.TargetDemandFacts
