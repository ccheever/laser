import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0272 : TargetDemand.check 272 = true := by decide +kernel
theorem block_0273 : TargetDemand.check 273 = true := by decide +kernel
theorem block_0274 : TargetDemand.check 274 = true := by decide +kernel
theorem block_0275 : TargetDemand.check 275 = true := by decide +kernel
theorem block_0276 : TargetDemand.check 276 = true := by decide +kernel
theorem block_0277 : TargetDemand.check 277 = true := by decide +kernel
theorem block_0278 : TargetDemand.check 278 = true := by decide +kernel
theorem block_0279 : TargetDemand.check 279 = true := by decide +kernel
theorem block_0280 : TargetDemand.check 280 = true := by decide +kernel
theorem block_0281 : TargetDemand.check 281 = true := by decide +kernel
theorem block_0282 : TargetDemand.check 282 = true := by decide +kernel
theorem block_0283 : TargetDemand.check 283 = true := by decide +kernel
theorem block_0284 : TargetDemand.check 284 = true := by decide +kernel
theorem block_0285 : TargetDemand.check 285 = true := by decide +kernel
theorem block_0286 : TargetDemand.check 286 = true := by decide +kernel
theorem block_0287 : TargetDemand.check 287 = true := by decide +kernel

end SClean.TargetDemandFacts
