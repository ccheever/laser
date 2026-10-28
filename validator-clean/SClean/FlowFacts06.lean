import SClean.Flow

namespace SClean.FlowFacts06
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0096 : Flow.check (BlockData.blocks[96]'(by decide +kernel)) = true := by decide +kernel
theorem block0097 : Flow.check (BlockData.blocks[97]'(by decide +kernel)) = true := by decide +kernel
theorem block0098 : Flow.check (BlockData.blocks[98]'(by decide +kernel)) = true := by decide +kernel
theorem block0099 : Flow.check (BlockData.blocks[99]'(by decide +kernel)) = true := by decide +kernel
theorem block0100 : Flow.check (BlockData.blocks[100]'(by decide +kernel)) = true := by decide +kernel
theorem block0101 : Flow.check (BlockData.blocks[101]'(by decide +kernel)) = true := by decide +kernel
theorem block0102 : Flow.check (BlockData.blocks[102]'(by decide +kernel)) = true := by decide +kernel
theorem block0103 : Flow.check (BlockData.blocks[103]'(by decide +kernel)) = true := by decide +kernel
theorem block0104 : Flow.check (BlockData.blocks[104]'(by decide +kernel)) = true := by decide +kernel
theorem block0105 : Flow.check (BlockData.blocks[105]'(by decide +kernel)) = true := by decide +kernel
theorem block0106 : Flow.check (BlockData.blocks[106]'(by decide +kernel)) = true := by decide +kernel
theorem block0107 : Flow.check (BlockData.blocks[107]'(by decide +kernel)) = true := by decide +kernel
theorem block0108 : Flow.check (BlockData.blocks[108]'(by decide +kernel)) = true := by decide +kernel
theorem block0109 : Flow.check (BlockData.blocks[109]'(by decide +kernel)) = true := by decide +kernel
theorem block0110 : Flow.check (BlockData.blocks[110]'(by decide +kernel)) = true := by decide +kernel
theorem block0111 : Flow.check (BlockData.blocks[111]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts06
