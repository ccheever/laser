import SClean.Flow

namespace SClean.FlowFacts19
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0304 : Flow.check (BlockData.blocks[304]'(by decide +kernel)) = true := by decide +kernel
theorem block0305 : Flow.check (BlockData.blocks[305]'(by decide +kernel)) = true := by decide +kernel
theorem block0306 : Flow.check (BlockData.blocks[306]'(by decide +kernel)) = true := by decide +kernel
theorem block0307 : Flow.check (BlockData.blocks[307]'(by decide +kernel)) = true := by decide +kernel
theorem block0308 : Flow.check (BlockData.blocks[308]'(by decide +kernel)) = true := by decide +kernel
theorem block0309 : Flow.check (BlockData.blocks[309]'(by decide +kernel)) = true := by decide +kernel
theorem block0310 : Flow.check (BlockData.blocks[310]'(by decide +kernel)) = true := by decide +kernel
theorem block0311 : Flow.check (BlockData.blocks[311]'(by decide +kernel)) = true := by decide +kernel
theorem block0312 : Flow.check (BlockData.blocks[312]'(by decide +kernel)) = true := by decide +kernel
theorem block0313 : Flow.check (BlockData.blocks[313]'(by decide +kernel)) = true := by decide +kernel
theorem block0314 : Flow.check (BlockData.blocks[314]'(by decide +kernel)) = true := by decide +kernel
theorem block0315 : Flow.check (BlockData.blocks[315]'(by decide +kernel)) = true := by decide +kernel
theorem block0316 : Flow.check (BlockData.blocks[316]'(by decide +kernel)) = true := by decide +kernel
theorem block0317 : Flow.check (BlockData.blocks[317]'(by decide +kernel)) = true := by decide +kernel
theorem block0318 : Flow.check (BlockData.blocks[318]'(by decide +kernel)) = true := by decide +kernel
theorem block0319 : Flow.check (BlockData.blocks[319]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts19
