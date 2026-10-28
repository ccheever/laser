import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0320 : TargetDemand.check 320 = true := by decide +kernel
theorem block_0321 : TargetDemand.check 321 = true := by decide +kernel
theorem block_0322 : TargetDemand.check 322 = true := by decide +kernel
theorem block_0323 : TargetDemand.check 323 = true := by decide +kernel
theorem block_0324 : TargetDemand.check 324 = true := by decide +kernel
theorem block_0325 : TargetDemand.check 325 = true := by decide +kernel
theorem block_0326 : TargetDemand.check 326 = true := by decide +kernel
theorem block_0327 : TargetDemand.check 327 = true := by decide +kernel
theorem block_0328 : TargetDemand.check 328 = true := by decide +kernel
theorem block_0329 : TargetDemand.check 329 = true := by decide +kernel
theorem block_0330 : TargetDemand.check 330 = true := by decide +kernel
theorem block_0331 : TargetDemand.check 331 = true := by decide +kernel
theorem block_0332 : TargetDemand.check 332 = true := by decide +kernel
theorem block_0333 : TargetDemand.check 333 = true := by decide +kernel
theorem block_0334 : TargetDemand.check 334 = true := by decide +kernel
theorem block_0335 : TargetDemand.check 335 = true := by decide +kernel

end SClean.TargetDemandFacts
