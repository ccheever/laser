import SClean.Flow

namespace SClean.FlowFacts10
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0160 : Flow.check (BlockData.blocks[160]'(by decide +kernel)) = true := by decide +kernel
theorem block0161 : Flow.check (BlockData.blocks[161]'(by decide +kernel)) = true := by decide +kernel
theorem block0162 : Flow.check (BlockData.blocks[162]'(by decide +kernel)) = true := by decide +kernel
theorem block0163 : Flow.check (BlockData.blocks[163]'(by decide +kernel)) = true := by decide +kernel
theorem block0164 : Flow.check (BlockData.blocks[164]'(by decide +kernel)) = true := by decide +kernel
theorem block0165 : Flow.check (BlockData.blocks[165]'(by decide +kernel)) = true := by decide +kernel
theorem block0166 : Flow.check (BlockData.blocks[166]'(by decide +kernel)) = true := by decide +kernel
theorem block0167 : Flow.check (BlockData.blocks[167]'(by decide +kernel)) = true := by decide +kernel
theorem block0168 : Flow.check (BlockData.blocks[168]'(by decide +kernel)) = true := by decide +kernel
theorem block0169 : Flow.check (BlockData.blocks[169]'(by decide +kernel)) = true := by decide +kernel
theorem block0170 : Flow.check (BlockData.blocks[170]'(by decide +kernel)) = true := by decide +kernel
theorem block0171 : Flow.check (BlockData.blocks[171]'(by decide +kernel)) = true := by decide +kernel
theorem block0172 : Flow.check (BlockData.blocks[172]'(by decide +kernel)) = true := by decide +kernel
theorem block0173 : Flow.check (BlockData.blocks[173]'(by decide +kernel)) = true := by decide +kernel
theorem block0174 : Flow.check (BlockData.blocks[174]'(by decide +kernel)) = true := by decide +kernel
theorem block0175 : Flow.check (BlockData.blocks[175]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts10
