import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0288 : TargetDemand.check 288 = true := by decide +kernel
theorem block_0289 : TargetDemand.check 289 = true := by decide +kernel
theorem block_0290 : TargetDemand.check 290 = true := by decide +kernel
theorem block_0291 : TargetDemand.check 291 = true := by decide +kernel
theorem block_0292 : TargetDemand.check 292 = true := by decide +kernel
theorem block_0293 : TargetDemand.check 293 = true := by decide +kernel
theorem block_0294 : TargetDemand.check 294 = true := by decide +kernel
theorem block_0295 : TargetDemand.check 295 = true := by decide +kernel
theorem block_0296 : TargetDemand.check 296 = true := by decide +kernel
theorem block_0297 : TargetDemand.check 297 = true := by decide +kernel
theorem block_0298 : TargetDemand.check 298 = true := by decide +kernel
theorem block_0299 : TargetDemand.check 299 = true := by decide +kernel
theorem block_0300 : TargetDemand.check 300 = true := by decide +kernel
theorem block_0301 : TargetDemand.check 301 = true := by decide +kernel
theorem block_0302 : TargetDemand.check 302 = true := by decide +kernel
theorem block_0303 : TargetDemand.check 303 = true := by decide +kernel

end SClean.TargetDemandFacts
