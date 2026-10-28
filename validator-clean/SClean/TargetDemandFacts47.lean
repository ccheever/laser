import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0752 : TargetDemand.check 752 = true := by decide +kernel
theorem block_0753 : TargetDemand.check 753 = true := by decide +kernel
theorem block_0754 : TargetDemand.check 754 = true := by decide +kernel
theorem block_0755 : TargetDemand.check 755 = true := by decide +kernel
theorem block_0756 : TargetDemand.check 756 = true := by decide +kernel
theorem block_0757 : TargetDemand.check 757 = true := by decide +kernel
theorem block_0758 : TargetDemand.check 758 = true := by decide +kernel
theorem block_0759 : TargetDemand.check 759 = true := by decide +kernel
theorem block_0760 : TargetDemand.check 760 = true := by decide +kernel
theorem block_0761 : TargetDemand.check 761 = true := by decide +kernel
theorem block_0762 : TargetDemand.check 762 = true := by decide +kernel
theorem block_0763 : TargetDemand.check 763 = true := by decide +kernel
theorem block_0764 : TargetDemand.check 764 = true := by decide +kernel
theorem block_0765 : TargetDemand.check 765 = true := by decide +kernel
theorem block_0766 : TargetDemand.check 766 = true := by decide +kernel
theorem block_0767 : TargetDemand.check 767 = true := by decide +kernel

end SClean.TargetDemandFacts
