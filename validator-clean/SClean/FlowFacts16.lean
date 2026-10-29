import SClean.Flow

namespace SClean.FlowFacts16
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0256 : Flow.check (BlockData.blocks[256]'(by decide +kernel)) = true := by decide +kernel
theorem block0257 : Flow.check (BlockData.blocks[257]'(by decide +kernel)) = true := by decide +kernel
theorem block0258 : Flow.check (BlockData.blocks[258]'(by decide +kernel)) = true := by decide +kernel
theorem block0259 : Flow.check (BlockData.blocks[259]'(by decide +kernel)) = true := by decide +kernel
theorem block0260 : Flow.check (BlockData.blocks[260]'(by decide +kernel)) = true := by decide +kernel
theorem block0261 : Flow.check (BlockData.blocks[261]'(by decide +kernel)) = true := by decide +kernel
theorem block0262 : Flow.check (BlockData.blocks[262]'(by decide +kernel)) = true := by decide +kernel
theorem block0263 : Flow.check (BlockData.blocks[263]'(by decide +kernel)) = true := by decide +kernel
theorem block0264 : Flow.check (BlockData.blocks[264]'(by decide +kernel)) = true := by decide +kernel
theorem block0265 : Flow.check (BlockData.blocks[265]'(by decide +kernel)) = true := by decide +kernel
theorem block0266 : Flow.check (BlockData.blocks[266]'(by decide +kernel)) = true := by decide +kernel
theorem block0267 : Flow.check (BlockData.blocks[267]'(by decide +kernel)) = true := by decide +kernel
theorem block0268 : Flow.check (BlockData.blocks[268]'(by decide +kernel)) = true := by decide +kernel
theorem block0269 : Flow.check (BlockData.blocks[269]'(by decide +kernel)) = true := by decide +kernel
theorem block0270 : Flow.check (BlockData.blocks[270]'(by decide +kernel)) = true := by decide +kernel
theorem block0271 : Flow.check (BlockData.blocks[271]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts16
