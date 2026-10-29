import SClean.Flow

namespace SClean.FlowFacts08
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0128 : Flow.check (BlockData.blocks[128]'(by decide +kernel)) = true := by decide +kernel
theorem block0129 : Flow.check (BlockData.blocks[129]'(by decide +kernel)) = true := by decide +kernel
theorem block0130 : Flow.check (BlockData.blocks[130]'(by decide +kernel)) = true := by decide +kernel
theorem block0131 : Flow.check (BlockData.blocks[131]'(by decide +kernel)) = true := by decide +kernel
theorem block0132 : Flow.check (BlockData.blocks[132]'(by decide +kernel)) = true := by decide +kernel
theorem block0133 : Flow.check (BlockData.blocks[133]'(by decide +kernel)) = true := by decide +kernel
theorem block0134 : Flow.check (BlockData.blocks[134]'(by decide +kernel)) = true := by decide +kernel
theorem block0135 : Flow.check (BlockData.blocks[135]'(by decide +kernel)) = true := by decide +kernel
theorem block0136 : Flow.check (BlockData.blocks[136]'(by decide +kernel)) = true := by decide +kernel
theorem block0137 : Flow.check (BlockData.blocks[137]'(by decide +kernel)) = true := by decide +kernel
theorem block0138 : Flow.check (BlockData.blocks[138]'(by decide +kernel)) = true := by decide +kernel
theorem block0139 : Flow.check (BlockData.blocks[139]'(by decide +kernel)) = true := by decide +kernel
theorem block0140 : Flow.check (BlockData.blocks[140]'(by decide +kernel)) = true := by decide +kernel
theorem block0141 : Flow.check (BlockData.blocks[141]'(by decide +kernel)) = true := by decide +kernel
theorem block0142 : Flow.check (BlockData.blocks[142]'(by decide +kernel)) = true := by decide +kernel
theorem block0143 : Flow.check (BlockData.blocks[143]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts08
