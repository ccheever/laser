import SClean.Flow

namespace SClean.FlowFacts01
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0016 : Flow.check (BlockData.blocks[16]'(by decide +kernel)) = true := by decide +kernel
theorem block0017 : Flow.check (BlockData.blocks[17]'(by decide +kernel)) = true := by decide +kernel
theorem block0018 : Flow.check (BlockData.blocks[18]'(by decide +kernel)) = true := by decide +kernel
theorem block0019 : Flow.check (BlockData.blocks[19]'(by decide +kernel)) = true := by decide +kernel
theorem block0020 : Flow.check (BlockData.blocks[20]'(by decide +kernel)) = true := by decide +kernel
theorem block0021 : Flow.check (BlockData.blocks[21]'(by decide +kernel)) = true := by decide +kernel
theorem block0022 : Flow.check (BlockData.blocks[22]'(by decide +kernel)) = true := by decide +kernel
theorem block0023 : Flow.check (BlockData.blocks[23]'(by decide +kernel)) = true := by decide +kernel
theorem block0024 : Flow.check (BlockData.blocks[24]'(by decide +kernel)) = true := by decide +kernel
theorem block0025 : Flow.check (BlockData.blocks[25]'(by decide +kernel)) = true := by decide +kernel
theorem block0026 : Flow.check (BlockData.blocks[26]'(by decide +kernel)) = true := by decide +kernel
theorem block0027 : Flow.check (BlockData.blocks[27]'(by decide +kernel)) = true := by decide +kernel
theorem block0028 : Flow.check (BlockData.blocks[28]'(by decide +kernel)) = true := by decide +kernel
theorem block0029 : Flow.check (BlockData.blocks[29]'(by decide +kernel)) = true := by decide +kernel
theorem block0030 : Flow.check (BlockData.blocks[30]'(by decide +kernel)) = true := by decide +kernel
theorem block0031 : Flow.check (BlockData.blocks[31]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts01
