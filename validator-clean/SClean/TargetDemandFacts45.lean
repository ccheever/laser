import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0720 : TargetDemand.check 720 = true := by decide +kernel
theorem block_0721 : TargetDemand.check 721 = true := by decide +kernel
theorem block_0722 : TargetDemand.check 722 = true := by decide +kernel
theorem block_0723 : TargetDemand.check 723 = true := by decide +kernel
theorem block_0724 : TargetDemand.check 724 = true := by decide +kernel
theorem block_0725 : TargetDemand.check 725 = true := by decide +kernel
theorem block_0726 : TargetDemand.check 726 = true := by decide +kernel
theorem block_0727 : TargetDemand.check 727 = true := by decide +kernel
theorem block_0728 : TargetDemand.check 728 = true := by decide +kernel
theorem block_0729 : TargetDemand.check 729 = true := by decide +kernel
theorem block_0730 : TargetDemand.check 730 = true := by decide +kernel
theorem block_0731 : TargetDemand.check 731 = true := by decide +kernel
theorem block_0732 : TargetDemand.check 732 = true := by decide +kernel
theorem block_0733 : TargetDemand.check 733 = true := by decide +kernel
theorem block_0734 : TargetDemand.check 734 = true := by decide +kernel
theorem block_0735 : TargetDemand.check 735 = true := by decide +kernel

end SClean.TargetDemandFacts
