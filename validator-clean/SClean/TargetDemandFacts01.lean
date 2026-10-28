import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0016 : TargetDemand.check 16 = true := by decide +kernel
theorem block_0017 : TargetDemand.check 17 = true := by decide +kernel
theorem block_0018 : TargetDemand.check 18 = true := by decide +kernel
theorem block_0019 : TargetDemand.check 19 = true := by decide +kernel
theorem block_0020 : TargetDemand.check 20 = true := by decide +kernel
theorem block_0021 : TargetDemand.check 21 = true := by decide +kernel
theorem block_0022 : TargetDemand.check 22 = true := by decide +kernel
theorem block_0023 : TargetDemand.check 23 = true := by decide +kernel
theorem block_0024 : TargetDemand.check 24 = true := by decide +kernel
theorem block_0025 : TargetDemand.check 25 = true := by decide +kernel
theorem block_0026 : TargetDemand.check 26 = true := by decide +kernel
theorem block_0027 : TargetDemand.check 27 = true := by decide +kernel
theorem block_0028 : TargetDemand.check 28 = true := by decide +kernel
theorem block_0029 : TargetDemand.check 29 = true := by decide +kernel
theorem block_0030 : TargetDemand.check 30 = true := by decide +kernel
theorem block_0031 : TargetDemand.check 31 = true := by decide +kernel

end SClean.TargetDemandFacts
