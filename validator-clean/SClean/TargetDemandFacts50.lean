import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0800 : TargetDemand.check 800 = true := by decide +kernel
theorem block_0801 : TargetDemand.check 801 = true := by decide +kernel
theorem block_0802 : TargetDemand.check 802 = true := by decide +kernel
theorem block_0803 : TargetDemand.check 803 = true := by decide +kernel
theorem block_0804 : TargetDemand.check 804 = true := by decide +kernel
theorem block_0805 : TargetDemand.check 805 = true := by decide +kernel
theorem block_0806 : TargetDemand.check 806 = true := by decide +kernel
theorem block_0807 : TargetDemand.check 807 = true := by decide +kernel
theorem block_0808 : TargetDemand.check 808 = true := by decide +kernel
theorem block_0809 : TargetDemand.check 809 = true := by decide +kernel
theorem block_0810 : TargetDemand.check 810 = true := by decide +kernel
theorem block_0811 : TargetDemand.check 811 = true := by decide +kernel
theorem block_0812 : TargetDemand.check 812 = true := by decide +kernel
theorem block_0813 : TargetDemand.check 813 = true := by decide +kernel
theorem block_0814 : TargetDemand.check 814 = true := by decide +kernel
theorem block_0815 : TargetDemand.check 815 = true := by decide +kernel

end SClean.TargetDemandFacts
