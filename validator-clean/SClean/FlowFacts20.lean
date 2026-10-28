import SClean.Flow

namespace SClean.FlowFacts20
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0320 : Flow.check (BlockData.blocks[320]'(by decide +kernel)) = true := by decide +kernel
theorem block0321 : Flow.check (BlockData.blocks[321]'(by decide +kernel)) = true := by decide +kernel
theorem block0322 : Flow.check (BlockData.blocks[322]'(by decide +kernel)) = true := by decide +kernel
theorem block0323 : Flow.check (BlockData.blocks[323]'(by decide +kernel)) = true := by decide +kernel
theorem block0324 : Flow.check (BlockData.blocks[324]'(by decide +kernel)) = true := by decide +kernel
theorem block0325 : Flow.check (BlockData.blocks[325]'(by decide +kernel)) = true := by decide +kernel
theorem block0326 : Flow.check (BlockData.blocks[326]'(by decide +kernel)) = true := by decide +kernel
theorem block0327 : Flow.check (BlockData.blocks[327]'(by decide +kernel)) = true := by decide +kernel
theorem block0328 : Flow.check (BlockData.blocks[328]'(by decide +kernel)) = true := by decide +kernel
theorem block0329 : Flow.check (BlockData.blocks[329]'(by decide +kernel)) = true := by decide +kernel
theorem block0330 : Flow.check (BlockData.blocks[330]'(by decide +kernel)) = true := by decide +kernel
theorem block0331 : Flow.check (BlockData.blocks[331]'(by decide +kernel)) = true := by decide +kernel
theorem block0332 : Flow.check (BlockData.blocks[332]'(by decide +kernel)) = true := by decide +kernel
theorem block0333 : Flow.check (BlockData.blocks[333]'(by decide +kernel)) = true := by decide +kernel
theorem block0334 : Flow.check (BlockData.blocks[334]'(by decide +kernel)) = true := by decide +kernel
theorem block0335 : Flow.check (BlockData.blocks[335]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts20
