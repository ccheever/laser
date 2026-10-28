import SClean.Flow

namespace SClean.FlowFacts40
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0640 : Flow.check (BlockData.blocks[640]'(by decide +kernel)) = true := by decide +kernel
theorem block0641 : Flow.check (BlockData.blocks[641]'(by decide +kernel)) = true := by decide +kernel
theorem block0642 : Flow.check (BlockData.blocks[642]'(by decide +kernel)) = true := by decide +kernel
theorem block0643 : Flow.check (BlockData.blocks[643]'(by decide +kernel)) = true := by decide +kernel
theorem block0644 : Flow.check (BlockData.blocks[644]'(by decide +kernel)) = true := by decide +kernel
theorem block0645 : Flow.check (BlockData.blocks[645]'(by decide +kernel)) = true := by decide +kernel
theorem block0646 : Flow.check (BlockData.blocks[646]'(by decide +kernel)) = true := by decide +kernel
theorem block0647 : Flow.check (BlockData.blocks[647]'(by decide +kernel)) = true := by decide +kernel
theorem block0648 : Flow.check (BlockData.blocks[648]'(by decide +kernel)) = true := by decide +kernel
theorem block0649 : Flow.check (BlockData.blocks[649]'(by decide +kernel)) = true := by decide +kernel
theorem block0650 : Flow.check (BlockData.blocks[650]'(by decide +kernel)) = true := by decide +kernel
theorem block0651 : Flow.check (BlockData.blocks[651]'(by decide +kernel)) = true := by decide +kernel
theorem block0652 : Flow.check (BlockData.blocks[652]'(by decide +kernel)) = true := by decide +kernel
theorem block0653 : Flow.check (BlockData.blocks[653]'(by decide +kernel)) = true := by decide +kernel
theorem block0654 : Flow.check (BlockData.blocks[654]'(by decide +kernel)) = true := by decide +kernel
theorem block0655 : Flow.check (BlockData.blocks[655]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts40
