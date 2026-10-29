import SClean.Flow

namespace SClean.FlowFacts00
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem initial : Flow.initial = true := by decide +kernel
theorem block0000 : Flow.check (BlockData.blocks[0]'(by decide +kernel)) = true := by decide +kernel
theorem block0001 : Flow.check (BlockData.blocks[1]'(by decide +kernel)) = true := by decide +kernel
theorem block0002 : Flow.check (BlockData.blocks[2]'(by decide +kernel)) = true := by decide +kernel
theorem block0003 : Flow.check (BlockData.blocks[3]'(by decide +kernel)) = true := by decide +kernel
theorem block0004 : Flow.check (BlockData.blocks[4]'(by decide +kernel)) = true := by decide +kernel
theorem block0005 : Flow.check (BlockData.blocks[5]'(by decide +kernel)) = true := by decide +kernel
theorem block0006 : Flow.check (BlockData.blocks[6]'(by decide +kernel)) = true := by decide +kernel
theorem block0007 : Flow.check (BlockData.blocks[7]'(by decide +kernel)) = true := by decide +kernel
theorem block0008 : Flow.check (BlockData.blocks[8]'(by decide +kernel)) = true := by decide +kernel
theorem block0009 : Flow.check (BlockData.blocks[9]'(by decide +kernel)) = true := by decide +kernel
theorem block0010 : Flow.check (BlockData.blocks[10]'(by decide +kernel)) = true := by decide +kernel
theorem block0011 : Flow.check (BlockData.blocks[11]'(by decide +kernel)) = true := by decide +kernel
theorem block0012 : Flow.check (BlockData.blocks[12]'(by decide +kernel)) = true := by decide +kernel
theorem block0013 : Flow.check (BlockData.blocks[13]'(by decide +kernel)) = true := by decide +kernel
theorem block0014 : Flow.check (BlockData.blocks[14]'(by decide +kernel)) = true := by decide +kernel
theorem block0015 : Flow.check (BlockData.blocks[15]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts00
