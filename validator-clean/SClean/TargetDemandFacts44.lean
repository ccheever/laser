import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0704 : TargetDemand.check 704 = true := by decide +kernel
theorem block_0705 : TargetDemand.check 705 = true := by decide +kernel
theorem block_0706 : TargetDemand.check 706 = true := by decide +kernel
theorem block_0707 : TargetDemand.check 707 = true := by decide +kernel
theorem block_0708 : TargetDemand.check 708 = true := by decide +kernel
theorem block_0709 : TargetDemand.check 709 = true := by decide +kernel
theorem block_0710 : TargetDemand.check 710 = true := by decide +kernel
theorem block_0711 : TargetDemand.check 711 = true := by decide +kernel
theorem block_0712 : TargetDemand.check 712 = true := by decide +kernel
theorem block_0713 : TargetDemand.check 713 = true := by decide +kernel
theorem block_0714 : TargetDemand.check 714 = true := by decide +kernel
theorem block_0715 : TargetDemand.check 715 = true := by decide +kernel
theorem block_0716 : TargetDemand.check 716 = true := by decide +kernel
theorem block_0717 : TargetDemand.check 717 = true := by decide +kernel
theorem block_0718 : TargetDemand.check 718 = true := by decide +kernel
theorem block_0719 : TargetDemand.check 719 = true := by decide +kernel

end SClean.TargetDemandFacts
