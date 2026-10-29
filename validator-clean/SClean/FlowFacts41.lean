import SClean.Flow

namespace SClean.FlowFacts41
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0656 : Flow.check (BlockData.blocks[656]'(by decide +kernel)) = true := by decide +kernel
theorem block0657 : Flow.check (BlockData.blocks[657]'(by decide +kernel)) = true := by decide +kernel
theorem block0658 : Flow.check (BlockData.blocks[658]'(by decide +kernel)) = true := by decide +kernel
theorem block0659 : Flow.check (BlockData.blocks[659]'(by decide +kernel)) = true := by decide +kernel
theorem block0660 : Flow.check (BlockData.blocks[660]'(by decide +kernel)) = true := by decide +kernel
theorem block0661 : Flow.check (BlockData.blocks[661]'(by decide +kernel)) = true := by decide +kernel
theorem block0662 : Flow.check (BlockData.blocks[662]'(by decide +kernel)) = true := by decide +kernel
theorem block0663 : Flow.check (BlockData.blocks[663]'(by decide +kernel)) = true := by decide +kernel
theorem block0664 : Flow.check (BlockData.blocks[664]'(by decide +kernel)) = true := by decide +kernel
theorem block0665 : Flow.check (BlockData.blocks[665]'(by decide +kernel)) = true := by decide +kernel
theorem block0666 : Flow.check (BlockData.blocks[666]'(by decide +kernel)) = true := by decide +kernel
theorem block0667 : Flow.check (BlockData.blocks[667]'(by decide +kernel)) = true := by decide +kernel
theorem block0668 : Flow.check (BlockData.blocks[668]'(by decide +kernel)) = true := by decide +kernel
theorem block0669 : Flow.check (BlockData.blocks[669]'(by decide +kernel)) = true := by decide +kernel
theorem block0670 : Flow.check (BlockData.blocks[670]'(by decide +kernel)) = true := by decide +kernel
theorem block0671 : Flow.check (BlockData.blocks[671]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts41
