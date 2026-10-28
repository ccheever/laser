import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0608 : TargetDemand.check 608 = true := by decide +kernel
theorem block_0609 : TargetDemand.check 609 = true := by decide +kernel
theorem block_0610 : TargetDemand.check 610 = true := by decide +kernel
theorem block_0611 : TargetDemand.check 611 = true := by decide +kernel
theorem block_0612 : TargetDemand.check 612 = true := by decide +kernel
theorem block_0613 : TargetDemand.check 613 = true := by decide +kernel
theorem block_0614 : TargetDemand.check 614 = true := by decide +kernel
theorem block_0615 : TargetDemand.check 615 = true := by decide +kernel
theorem block_0616 : TargetDemand.check 616 = true := by decide +kernel
theorem block_0617 : TargetDemand.check 617 = true := by decide +kernel
theorem block_0618 : TargetDemand.check 618 = true := by decide +kernel
theorem block_0619 : TargetDemand.check 619 = true := by decide +kernel
theorem block_0620 : TargetDemand.check 620 = true := by decide +kernel
theorem block_0621 : TargetDemand.check 621 = true := by decide +kernel
theorem block_0622 : TargetDemand.check 622 = true := by decide +kernel
theorem block_0623 : TargetDemand.check 623 = true := by decide +kernel

end SClean.TargetDemandFacts
