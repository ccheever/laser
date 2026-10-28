import SClean.Flow

namespace SClean.FlowFacts04
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0064 : Flow.check (BlockData.blocks[64]'(by decide +kernel)) = true := by decide +kernel
theorem block0065 : Flow.check (BlockData.blocks[65]'(by decide +kernel)) = true := by decide +kernel
theorem block0066 : Flow.check (BlockData.blocks[66]'(by decide +kernel)) = true := by decide +kernel
theorem block0067 : Flow.check (BlockData.blocks[67]'(by decide +kernel)) = true := by decide +kernel
theorem block0068 : Flow.check (BlockData.blocks[68]'(by decide +kernel)) = true := by decide +kernel
theorem block0069 : Flow.check (BlockData.blocks[69]'(by decide +kernel)) = true := by decide +kernel
theorem block0070 : Flow.check (BlockData.blocks[70]'(by decide +kernel)) = true := by decide +kernel
theorem block0071 : Flow.check (BlockData.blocks[71]'(by decide +kernel)) = true := by decide +kernel
theorem block0072 : Flow.check (BlockData.blocks[72]'(by decide +kernel)) = true := by decide +kernel
theorem block0073 : Flow.check (BlockData.blocks[73]'(by decide +kernel)) = true := by decide +kernel
theorem block0074 : Flow.check (BlockData.blocks[74]'(by decide +kernel)) = true := by decide +kernel
theorem block0075 : Flow.check (BlockData.blocks[75]'(by decide +kernel)) = true := by decide +kernel
theorem block0076 : Flow.check (BlockData.blocks[76]'(by decide +kernel)) = true := by decide +kernel
theorem block0077 : Flow.check (BlockData.blocks[77]'(by decide +kernel)) = true := by decide +kernel
theorem block0078 : Flow.check (BlockData.blocks[78]'(by decide +kernel)) = true := by decide +kernel
theorem block0079 : Flow.check (BlockData.blocks[79]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts04
