import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0688 : TargetDemand.check 688 = true := by decide +kernel
theorem block_0689 : TargetDemand.check 689 = true := by decide +kernel
theorem block_0690 : TargetDemand.check 690 = true := by decide +kernel
theorem block_0691 : TargetDemand.check 691 = true := by decide +kernel
theorem block_0692 : TargetDemand.check 692 = true := by decide +kernel
theorem block_0693 : TargetDemand.check 693 = true := by decide +kernel
theorem block_0694 : TargetDemand.check 694 = true := by decide +kernel
theorem block_0695 : TargetDemand.check 695 = true := by decide +kernel
theorem block_0696 : TargetDemand.check 696 = true := by decide +kernel
theorem block_0697 : TargetDemand.check 697 = true := by decide +kernel
theorem block_0698 : TargetDemand.check 698 = true := by decide +kernel
theorem block_0699 : TargetDemand.check 699 = true := by decide +kernel
theorem block_0700 : TargetDemand.check 700 = true := by decide +kernel
theorem block_0701 : TargetDemand.check 701 = true := by decide +kernel
theorem block_0702 : TargetDemand.check 702 = true := by decide +kernel
theorem block_0703 : TargetDemand.check 703 = true := by decide +kernel

end SClean.TargetDemandFacts
