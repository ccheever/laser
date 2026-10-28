import SClean.Flow

namespace SClean.FlowFacts37
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0592 : Flow.check (BlockData.blocks[592]'(by decide +kernel)) = true := by decide +kernel
theorem block0593 : Flow.check (BlockData.blocks[593]'(by decide +kernel)) = true := by decide +kernel
theorem block0594 : Flow.check (BlockData.blocks[594]'(by decide +kernel)) = true := by decide +kernel
theorem block0595 : Flow.check (BlockData.blocks[595]'(by decide +kernel)) = true := by decide +kernel
theorem block0596 : Flow.check (BlockData.blocks[596]'(by decide +kernel)) = true := by decide +kernel
theorem block0597 : Flow.check (BlockData.blocks[597]'(by decide +kernel)) = true := by decide +kernel
theorem block0598 : Flow.check (BlockData.blocks[598]'(by decide +kernel)) = true := by decide +kernel
theorem block0599 : Flow.check (BlockData.blocks[599]'(by decide +kernel)) = true := by decide +kernel
theorem block0600 : Flow.check (BlockData.blocks[600]'(by decide +kernel)) = true := by decide +kernel
theorem block0601 : Flow.check (BlockData.blocks[601]'(by decide +kernel)) = true := by decide +kernel
theorem block0602 : Flow.check (BlockData.blocks[602]'(by decide +kernel)) = true := by decide +kernel
theorem block0603 : Flow.check (BlockData.blocks[603]'(by decide +kernel)) = true := by decide +kernel
theorem block0604 : Flow.check (BlockData.blocks[604]'(by decide +kernel)) = true := by decide +kernel
theorem block0605 : Flow.check (BlockData.blocks[605]'(by decide +kernel)) = true := by decide +kernel
theorem block0606 : Flow.check (BlockData.blocks[606]'(by decide +kernel)) = true := by decide +kernel
theorem block0607 : Flow.check (BlockData.blocks[607]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts37
