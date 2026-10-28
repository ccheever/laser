import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0416 : TargetDemand.check 416 = true := by decide +kernel
theorem block_0417 : TargetDemand.check 417 = true := by decide +kernel
theorem block_0418 : TargetDemand.check 418 = true := by decide +kernel
theorem block_0419 : TargetDemand.check 419 = true := by decide +kernel
theorem block_0420 : TargetDemand.check 420 = true := by decide +kernel
theorem block_0421 : TargetDemand.check 421 = true := by decide +kernel
theorem block_0422 : TargetDemand.check 422 = true := by decide +kernel
theorem block_0423 : TargetDemand.check 423 = true := by decide +kernel
theorem block_0424 : TargetDemand.check 424 = true := by decide +kernel
theorem block_0425 : TargetDemand.check 425 = true := by decide +kernel
theorem block_0426 : TargetDemand.check 426 = true := by decide +kernel
theorem block_0427 : TargetDemand.check 427 = true := by decide +kernel
theorem block_0428 : TargetDemand.check 428 = true := by decide +kernel
theorem block_0429 : TargetDemand.check 429 = true := by decide +kernel
theorem block_0430 : TargetDemand.check 430 = true := by decide +kernel
theorem block_0431 : TargetDemand.check 431 = true := by decide +kernel

end SClean.TargetDemandFacts
