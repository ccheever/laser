import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0624 : TargetDemand.check 624 = true := by decide +kernel
theorem block_0625 : TargetDemand.check 625 = true := by decide +kernel
theorem block_0626 : TargetDemand.check 626 = true := by decide +kernel
theorem block_0627 : TargetDemand.check 627 = true := by decide +kernel
theorem block_0628 : TargetDemand.check 628 = true := by decide +kernel
theorem block_0629 : TargetDemand.check 629 = true := by decide +kernel
theorem block_0630 : TargetDemand.check 630 = true := by decide +kernel
theorem block_0631 : TargetDemand.check 631 = true := by decide +kernel
theorem block_0632 : TargetDemand.check 632 = true := by decide +kernel
theorem block_0633 : TargetDemand.check 633 = true := by decide +kernel
theorem block_0634 : TargetDemand.check 634 = true := by decide +kernel
theorem block_0635 : TargetDemand.check 635 = true := by decide +kernel
theorem block_0636 : TargetDemand.check 636 = true := by decide +kernel
theorem block_0637 : TargetDemand.check 637 = true := by decide +kernel
theorem block_0638 : TargetDemand.check 638 = true := by decide +kernel
theorem block_0639 : TargetDemand.check 639 = true := by decide +kernel

end SClean.TargetDemandFacts
