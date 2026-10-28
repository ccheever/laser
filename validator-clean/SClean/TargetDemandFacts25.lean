import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0400 : TargetDemand.check 400 = true := by decide +kernel
theorem block_0401 : TargetDemand.check 401 = true := by decide +kernel
theorem block_0402 : TargetDemand.check 402 = true := by decide +kernel
theorem block_0403 : TargetDemand.check 403 = true := by decide +kernel
theorem block_0404 : TargetDemand.check 404 = true := by decide +kernel
theorem block_0405 : TargetDemand.check 405 = true := by decide +kernel
theorem block_0406 : TargetDemand.check 406 = true := by decide +kernel
theorem block_0407 : TargetDemand.check 407 = true := by decide +kernel
theorem block_0408 : TargetDemand.check 408 = true := by decide +kernel
theorem block_0409 : TargetDemand.check 409 = true := by decide +kernel
theorem block_0410 : TargetDemand.check 410 = true := by decide +kernel
theorem block_0411 : TargetDemand.check 411 = true := by decide +kernel
theorem block_0412 : TargetDemand.check 412 = true := by decide +kernel
theorem block_0413 : TargetDemand.check 413 = true := by decide +kernel
theorem block_0414 : TargetDemand.check 414 = true := by decide +kernel
theorem block_0415 : TargetDemand.check 415 = true := by decide +kernel

end SClean.TargetDemandFacts
