import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0368 : TargetDemand.check 368 = true := by decide +kernel
theorem block_0369 : TargetDemand.check 369 = true := by decide +kernel
theorem block_0370 : TargetDemand.check 370 = true := by decide +kernel
theorem block_0371 : TargetDemand.check 371 = true := by decide +kernel
theorem block_0372 : TargetDemand.check 372 = true := by decide +kernel
theorem block_0373 : TargetDemand.check 373 = true := by decide +kernel
theorem block_0374 : TargetDemand.check 374 = true := by decide +kernel
theorem block_0375 : TargetDemand.check 375 = true := by decide +kernel
theorem block_0376 : TargetDemand.check 376 = true := by decide +kernel
theorem block_0377 : TargetDemand.check 377 = true := by decide +kernel
theorem block_0378 : TargetDemand.check 378 = true := by decide +kernel
theorem block_0379 : TargetDemand.check 379 = true := by decide +kernel
theorem block_0380 : TargetDemand.check 380 = true := by decide +kernel
theorem block_0381 : TargetDemand.check 381 = true := by decide +kernel
theorem block_0382 : TargetDemand.check 382 = true := by decide +kernel
theorem block_0383 : TargetDemand.check 383 = true := by decide +kernel

end SClean.TargetDemandFacts
