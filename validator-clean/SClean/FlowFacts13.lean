import SClean.Flow

namespace SClean.FlowFacts13
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0208 : Flow.check (BlockData.blocks[208]'(by decide +kernel)) = true := by decide +kernel
theorem block0209 : Flow.check (BlockData.blocks[209]'(by decide +kernel)) = true := by decide +kernel
theorem block0210 : Flow.check (BlockData.blocks[210]'(by decide +kernel)) = true := by decide +kernel
theorem block0211 : Flow.check (BlockData.blocks[211]'(by decide +kernel)) = true := by decide +kernel
theorem block0212 : Flow.check (BlockData.blocks[212]'(by decide +kernel)) = true := by decide +kernel
theorem block0213 : Flow.check (BlockData.blocks[213]'(by decide +kernel)) = true := by decide +kernel
theorem block0214 : Flow.check (BlockData.blocks[214]'(by decide +kernel)) = true := by decide +kernel
theorem block0215 : Flow.check (BlockData.blocks[215]'(by decide +kernel)) = true := by decide +kernel
theorem block0216 : Flow.check (BlockData.blocks[216]'(by decide +kernel)) = true := by decide +kernel
theorem block0217 : Flow.check (BlockData.blocks[217]'(by decide +kernel)) = true := by decide +kernel
theorem block0218 : Flow.check (BlockData.blocks[218]'(by decide +kernel)) = true := by decide +kernel
theorem block0219 : Flow.check (BlockData.blocks[219]'(by decide +kernel)) = true := by decide +kernel
theorem block0220 : Flow.check (BlockData.blocks[220]'(by decide +kernel)) = true := by decide +kernel
theorem block0221 : Flow.check (BlockData.blocks[221]'(by decide +kernel)) = true := by decide +kernel
theorem block0222 : Flow.check (BlockData.blocks[222]'(by decide +kernel)) = true := by decide +kernel
theorem block0223 : Flow.check (BlockData.blocks[223]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts13
