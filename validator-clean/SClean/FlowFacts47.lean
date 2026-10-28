import SClean.Flow

namespace SClean.FlowFacts47
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0752 : Flow.check (BlockData.blocks[752]'(by decide +kernel)) = true := by decide +kernel
theorem block0753 : Flow.check (BlockData.blocks[753]'(by decide +kernel)) = true := by decide +kernel
theorem block0754 : Flow.check (BlockData.blocks[754]'(by decide +kernel)) = true := by decide +kernel
theorem block0755 : Flow.check (BlockData.blocks[755]'(by decide +kernel)) = true := by decide +kernel
theorem block0756 : Flow.check (BlockData.blocks[756]'(by decide +kernel)) = true := by decide +kernel
theorem block0757 : Flow.check (BlockData.blocks[757]'(by decide +kernel)) = true := by decide +kernel
theorem block0758 : Flow.check (BlockData.blocks[758]'(by decide +kernel)) = true := by decide +kernel
theorem block0759 : Flow.check (BlockData.blocks[759]'(by decide +kernel)) = true := by decide +kernel
theorem block0760 : Flow.check (BlockData.blocks[760]'(by decide +kernel)) = true := by decide +kernel
theorem block0761 : Flow.check (BlockData.blocks[761]'(by decide +kernel)) = true := by decide +kernel
theorem block0762 : Flow.check (BlockData.blocks[762]'(by decide +kernel)) = true := by decide +kernel
theorem block0763 : Flow.check (BlockData.blocks[763]'(by decide +kernel)) = true := by decide +kernel
theorem block0764 : Flow.check (BlockData.blocks[764]'(by decide +kernel)) = true := by decide +kernel
theorem block0765 : Flow.check (BlockData.blocks[765]'(by decide +kernel)) = true := by decide +kernel
theorem block0766 : Flow.check (BlockData.blocks[766]'(by decide +kernel)) = true := by decide +kernel
theorem block0767 : Flow.check (BlockData.blocks[767]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts47
