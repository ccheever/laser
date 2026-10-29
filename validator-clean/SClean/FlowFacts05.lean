import SClean.Flow

namespace SClean.FlowFacts05
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0080 : Flow.check (BlockData.blocks[80]'(by decide +kernel)) = true := by decide +kernel
theorem block0081 : Flow.check (BlockData.blocks[81]'(by decide +kernel)) = true := by decide +kernel
theorem block0082 : Flow.check (BlockData.blocks[82]'(by decide +kernel)) = true := by decide +kernel
theorem block0083 : Flow.check (BlockData.blocks[83]'(by decide +kernel)) = true := by decide +kernel
theorem block0084 : Flow.check (BlockData.blocks[84]'(by decide +kernel)) = true := by decide +kernel
theorem block0085 : Flow.check (BlockData.blocks[85]'(by decide +kernel)) = true := by decide +kernel
theorem block0086 : Flow.check (BlockData.blocks[86]'(by decide +kernel)) = true := by decide +kernel
theorem block0087 : Flow.check (BlockData.blocks[87]'(by decide +kernel)) = true := by decide +kernel
theorem block0088 : Flow.check (BlockData.blocks[88]'(by decide +kernel)) = true := by decide +kernel
theorem block0089 : Flow.check (BlockData.blocks[89]'(by decide +kernel)) = true := by decide +kernel
theorem block0090 : Flow.check (BlockData.blocks[90]'(by decide +kernel)) = true := by decide +kernel
theorem block0091 : Flow.check (BlockData.blocks[91]'(by decide +kernel)) = true := by decide +kernel
theorem block0092 : Flow.check (BlockData.blocks[92]'(by decide +kernel)) = true := by decide +kernel
theorem block0093 : Flow.check (BlockData.blocks[93]'(by decide +kernel)) = true := by decide +kernel
theorem block0094 : Flow.check (BlockData.blocks[94]'(by decide +kernel)) = true := by decide +kernel
theorem block0095 : Flow.check (BlockData.blocks[95]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts05
