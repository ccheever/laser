import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0672 : TargetDemand.check 672 = true := by decide +kernel
theorem block_0673 : TargetDemand.check 673 = true := by decide +kernel
theorem block_0674 : TargetDemand.check 674 = true := by decide +kernel
theorem block_0675 : TargetDemand.check 675 = true := by decide +kernel
theorem block_0676 : TargetDemand.check 676 = true := by decide +kernel
theorem block_0677 : TargetDemand.check 677 = true := by decide +kernel
theorem block_0678 : TargetDemand.check 678 = true := by decide +kernel
theorem block_0679 : TargetDemand.check 679 = true := by decide +kernel
theorem block_0680 : TargetDemand.check 680 = true := by decide +kernel
theorem block_0681 : TargetDemand.check 681 = true := by decide +kernel
theorem block_0682 : TargetDemand.check 682 = true := by decide +kernel
theorem block_0683 : TargetDemand.check 683 = true := by decide +kernel
theorem block_0684 : TargetDemand.check 684 = true := by decide +kernel
theorem block_0685 : TargetDemand.check 685 = true := by decide +kernel
theorem block_0686 : TargetDemand.check 686 = true := by decide +kernel
theorem block_0687 : TargetDemand.check 687 = true := by decide +kernel

end SClean.TargetDemandFacts
