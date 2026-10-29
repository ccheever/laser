import SClean.Flow

namespace SClean.FlowFacts09
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0144 : Flow.check (BlockData.blocks[144]'(by decide +kernel)) = true := by decide +kernel
theorem block0145 : Flow.check (BlockData.blocks[145]'(by decide +kernel)) = true := by decide +kernel
theorem block0146 : Flow.check (BlockData.blocks[146]'(by decide +kernel)) = true := by decide +kernel
theorem block0147 : Flow.check (BlockData.blocks[147]'(by decide +kernel)) = true := by decide +kernel
theorem block0148 : Flow.check (BlockData.blocks[148]'(by decide +kernel)) = true := by decide +kernel
theorem block0149 : Flow.check (BlockData.blocks[149]'(by decide +kernel)) = true := by decide +kernel
theorem block0150 : Flow.check (BlockData.blocks[150]'(by decide +kernel)) = true := by decide +kernel
theorem block0151 : Flow.check (BlockData.blocks[151]'(by decide +kernel)) = true := by decide +kernel
theorem block0152 : Flow.check (BlockData.blocks[152]'(by decide +kernel)) = true := by decide +kernel
theorem block0153 : Flow.check (BlockData.blocks[153]'(by decide +kernel)) = true := by decide +kernel
theorem block0154 : Flow.check (BlockData.blocks[154]'(by decide +kernel)) = true := by decide +kernel
theorem block0155 : Flow.check (BlockData.blocks[155]'(by decide +kernel)) = true := by decide +kernel
theorem block0156 : Flow.check (BlockData.blocks[156]'(by decide +kernel)) = true := by decide +kernel
theorem block0157 : Flow.check (BlockData.blocks[157]'(by decide +kernel)) = true := by decide +kernel
theorem block0158 : Flow.check (BlockData.blocks[158]'(by decide +kernel)) = true := by decide +kernel
theorem block0159 : Flow.check (BlockData.blocks[159]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts09
