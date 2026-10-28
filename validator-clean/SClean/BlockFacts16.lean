import SClean.Tables

namespace SClean.BlockFacts16
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0256 : Tables.check (BlockData.blocks[256]'(by decide +kernel)) = true := by decide +kernel
theorem block0257 : Tables.check (BlockData.blocks[257]'(by decide +kernel)) = true := by decide +kernel
theorem block0258 : Tables.check (BlockData.blocks[258]'(by decide +kernel)) = true := by decide +kernel
theorem block0259 : Tables.check (BlockData.blocks[259]'(by decide +kernel)) = true := by decide +kernel
theorem block0260 : Tables.check (BlockData.blocks[260]'(by decide +kernel)) = true := by decide +kernel
theorem block0261 : Tables.check (BlockData.blocks[261]'(by decide +kernel)) = true := by decide +kernel
theorem block0262 : Tables.check (BlockData.blocks[262]'(by decide +kernel)) = true := by decide +kernel
theorem block0263 : Tables.check (BlockData.blocks[263]'(by decide +kernel)) = true := by decide +kernel
theorem block0264 : Tables.check (BlockData.blocks[264]'(by decide +kernel)) = true := by decide +kernel
theorem block0265 : Tables.check (BlockData.blocks[265]'(by decide +kernel)) = true := by decide +kernel
theorem block0266 : Tables.check (BlockData.blocks[266]'(by decide +kernel)) = true := by decide +kernel
theorem block0267 : Tables.check (BlockData.blocks[267]'(by decide +kernel)) = true := by decide +kernel
theorem block0268 : Tables.check (BlockData.blocks[268]'(by decide +kernel)) = true := by decide +kernel
theorem block0269 : Tables.check (BlockData.blocks[269]'(by decide +kernel)) = true := by decide +kernel
theorem block0270 : Tables.check (BlockData.blocks[270]'(by decide +kernel)) = true := by decide +kernel
theorem block0271 : Tables.check (BlockData.blocks[271]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts16
