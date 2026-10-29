import SClean.Flow

namespace SClean.FlowFacts35
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0560 : Flow.check (BlockData.blocks[560]'(by decide +kernel)) = true := by decide +kernel
theorem block0561 : Flow.check (BlockData.blocks[561]'(by decide +kernel)) = true := by decide +kernel
theorem block0562 : Flow.check (BlockData.blocks[562]'(by decide +kernel)) = true := by decide +kernel
theorem block0563 : Flow.check (BlockData.blocks[563]'(by decide +kernel)) = true := by decide +kernel
theorem block0564 : Flow.check (BlockData.blocks[564]'(by decide +kernel)) = true := by decide +kernel
theorem block0565 : Flow.check (BlockData.blocks[565]'(by decide +kernel)) = true := by decide +kernel
theorem block0566 : Flow.check (BlockData.blocks[566]'(by decide +kernel)) = true := by decide +kernel
theorem block0567 : Flow.check (BlockData.blocks[567]'(by decide +kernel)) = true := by decide +kernel
theorem block0568 : Flow.check (BlockData.blocks[568]'(by decide +kernel)) = true := by decide +kernel
theorem block0569 : Flow.check (BlockData.blocks[569]'(by decide +kernel)) = true := by decide +kernel
theorem block0570 : Flow.check (BlockData.blocks[570]'(by decide +kernel)) = true := by decide +kernel
theorem block0571 : Flow.check (BlockData.blocks[571]'(by decide +kernel)) = true := by decide +kernel
theorem block0572 : Flow.check (BlockData.blocks[572]'(by decide +kernel)) = true := by decide +kernel
theorem block0573 : Flow.check (BlockData.blocks[573]'(by decide +kernel)) = true := by decide +kernel
theorem block0574 : Flow.check (BlockData.blocks[574]'(by decide +kernel)) = true := by decide +kernel
theorem block0575 : Flow.check (BlockData.blocks[575]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts35
