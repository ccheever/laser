import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0464 : TargetDemand.check 464 = true := by decide +kernel
theorem block_0465 : TargetDemand.check 465 = true := by decide +kernel
theorem block_0466 : TargetDemand.check 466 = true := by decide +kernel
theorem block_0467 : TargetDemand.check 467 = true := by decide +kernel
theorem block_0468 : TargetDemand.check 468 = true := by decide +kernel
theorem block_0469 : TargetDemand.check 469 = true := by decide +kernel
theorem block_0470 : TargetDemand.check 470 = true := by decide +kernel
theorem block_0471 : TargetDemand.check 471 = true := by decide +kernel
theorem block_0472 : TargetDemand.check 472 = true := by decide +kernel
theorem block_0473 : TargetDemand.check 473 = true := by decide +kernel
theorem block_0474 : TargetDemand.check 474 = true := by decide +kernel
theorem block_0475 : TargetDemand.check 475 = true := by decide +kernel
theorem block_0476 : TargetDemand.check 476 = true := by decide +kernel
theorem block_0477 : TargetDemand.check 477 = true := by decide +kernel
theorem block_0478 : TargetDemand.check 478 = true := by decide +kernel
theorem block_0479 : TargetDemand.check 479 = true := by decide +kernel

end SClean.TargetDemandFacts
