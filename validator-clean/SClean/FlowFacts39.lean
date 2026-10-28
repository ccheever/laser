import SClean.Flow

namespace SClean.FlowFacts39
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0624 : Flow.check (BlockData.blocks[624]'(by decide +kernel)) = true := by decide +kernel
theorem block0625 : Flow.check (BlockData.blocks[625]'(by decide +kernel)) = true := by decide +kernel
theorem block0626 : Flow.check (BlockData.blocks[626]'(by decide +kernel)) = true := by decide +kernel
theorem block0627 : Flow.check (BlockData.blocks[627]'(by decide +kernel)) = true := by decide +kernel
theorem block0628 : Flow.check (BlockData.blocks[628]'(by decide +kernel)) = true := by decide +kernel
theorem block0629 : Flow.check (BlockData.blocks[629]'(by decide +kernel)) = true := by decide +kernel
theorem block0630 : Flow.check (BlockData.blocks[630]'(by decide +kernel)) = true := by decide +kernel
theorem block0631 : Flow.check (BlockData.blocks[631]'(by decide +kernel)) = true := by decide +kernel
theorem block0632 : Flow.check (BlockData.blocks[632]'(by decide +kernel)) = true := by decide +kernel
theorem block0633 : Flow.check (BlockData.blocks[633]'(by decide +kernel)) = true := by decide +kernel
theorem block0634 : Flow.check (BlockData.blocks[634]'(by decide +kernel)) = true := by decide +kernel
theorem block0635 : Flow.check (BlockData.blocks[635]'(by decide +kernel)) = true := by decide +kernel
theorem block0636 : Flow.check (BlockData.blocks[636]'(by decide +kernel)) = true := by decide +kernel
theorem block0637 : Flow.check (BlockData.blocks[637]'(by decide +kernel)) = true := by decide +kernel
theorem block0638 : Flow.check (BlockData.blocks[638]'(by decide +kernel)) = true := by decide +kernel
theorem block0639 : Flow.check (BlockData.blocks[639]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts39
