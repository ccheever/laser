import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0000 : TargetDemand.check 0 = true := by decide +kernel
theorem block_0001 : TargetDemand.check 1 = true := by decide +kernel
theorem block_0002 : TargetDemand.check 2 = true := by decide +kernel
theorem block_0003 : TargetDemand.check 3 = true := by decide +kernel
theorem block_0004 : TargetDemand.check 4 = true := by decide +kernel
theorem block_0005 : TargetDemand.check 5 = true := by decide +kernel
theorem block_0006 : TargetDemand.check 6 = true := by decide +kernel
theorem block_0007 : TargetDemand.check 7 = true := by decide +kernel
theorem block_0008 : TargetDemand.check 8 = true := by decide +kernel
theorem block_0009 : TargetDemand.check 9 = true := by decide +kernel
theorem block_0010 : TargetDemand.check 10 = true := by decide +kernel
theorem block_0011 : TargetDemand.check 11 = true := by decide +kernel
theorem block_0012 : TargetDemand.check 12 = true := by decide +kernel
theorem block_0013 : TargetDemand.check 13 = true := by decide +kernel
theorem block_0014 : TargetDemand.check 14 = true := by decide +kernel
theorem block_0015 : TargetDemand.check 15 = true := by decide +kernel

end SClean.TargetDemandFacts
