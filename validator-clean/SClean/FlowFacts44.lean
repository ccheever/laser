import SClean.Flow

namespace SClean.FlowFacts44
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0704 : Flow.check (BlockData.blocks[704]'(by decide +kernel)) = true := by decide +kernel
theorem block0705 : Flow.check (BlockData.blocks[705]'(by decide +kernel)) = true := by decide +kernel
theorem block0706 : Flow.check (BlockData.blocks[706]'(by decide +kernel)) = true := by decide +kernel
theorem block0707 : Flow.check (BlockData.blocks[707]'(by decide +kernel)) = true := by decide +kernel
theorem block0708 : Flow.check (BlockData.blocks[708]'(by decide +kernel)) = true := by decide +kernel
theorem block0709 : Flow.check (BlockData.blocks[709]'(by decide +kernel)) = true := by decide +kernel
theorem block0710 : Flow.check (BlockData.blocks[710]'(by decide +kernel)) = true := by decide +kernel
theorem block0711 : Flow.check (BlockData.blocks[711]'(by decide +kernel)) = true := by decide +kernel
theorem block0712 : Flow.check (BlockData.blocks[712]'(by decide +kernel)) = true := by decide +kernel
theorem block0713 : Flow.check (BlockData.blocks[713]'(by decide +kernel)) = true := by decide +kernel
theorem block0714 : Flow.check (BlockData.blocks[714]'(by decide +kernel)) = true := by decide +kernel
theorem block0715 : Flow.check (BlockData.blocks[715]'(by decide +kernel)) = true := by decide +kernel
theorem block0716 : Flow.check (BlockData.blocks[716]'(by decide +kernel)) = true := by decide +kernel
theorem block0717 : Flow.check (BlockData.blocks[717]'(by decide +kernel)) = true := by decide +kernel
theorem block0718 : Flow.check (BlockData.blocks[718]'(by decide +kernel)) = true := by decide +kernel
theorem block0719 : Flow.check (BlockData.blocks[719]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts44
