import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0896 : TargetDemand.check 896 = true := by decide +kernel
theorem block_0897 : TargetDemand.check 897 = true := by decide +kernel
theorem block_0898 : TargetDemand.check 898 = true := by decide +kernel
theorem block_0899 : TargetDemand.check 899 = true := by decide +kernel
theorem block_0900 : TargetDemand.check 900 = true := by decide +kernel

end SClean.TargetDemandFacts
