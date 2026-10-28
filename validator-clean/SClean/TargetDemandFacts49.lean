import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0784 : TargetDemand.check 784 = true := by decide +kernel
theorem block_0785 : TargetDemand.check 785 = true := by decide +kernel
theorem block_0786 : TargetDemand.check 786 = true := by decide +kernel
theorem block_0787 : TargetDemand.check 787 = true := by decide +kernel
theorem block_0788 : TargetDemand.check 788 = true := by decide +kernel
theorem block_0789 : TargetDemand.check 789 = true := by decide +kernel
theorem block_0790 : TargetDemand.check 790 = true := by decide +kernel
theorem block_0791 : TargetDemand.check 791 = true := by decide +kernel
theorem block_0792 : TargetDemand.check 792 = true := by decide +kernel
theorem block_0793 : TargetDemand.check 793 = true := by decide +kernel
theorem block_0794 : TargetDemand.check 794 = true := by decide +kernel
theorem block_0795 : TargetDemand.check 795 = true := by decide +kernel
theorem block_0796 : TargetDemand.check 796 = true := by decide +kernel
theorem block_0797 : TargetDemand.check 797 = true := by decide +kernel
theorem block_0798 : TargetDemand.check 798 = true := by decide +kernel
theorem block_0799 : TargetDemand.check 799 = true := by decide +kernel

end SClean.TargetDemandFacts
