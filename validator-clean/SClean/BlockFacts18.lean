import SClean.Tables

namespace SClean.BlockFacts18
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0288 : Tables.check (BlockData.blocks[288]'(by decide +kernel)) = true := by decide +kernel
theorem block0289 : Tables.check (BlockData.blocks[289]'(by decide +kernel)) = true := by decide +kernel
theorem block0290 : Tables.check (BlockData.blocks[290]'(by decide +kernel)) = true := by decide +kernel
theorem block0291 : Tables.check (BlockData.blocks[291]'(by decide +kernel)) = true := by decide +kernel
theorem block0292 : Tables.check (BlockData.blocks[292]'(by decide +kernel)) = true := by decide +kernel
theorem block0293 : Tables.check (BlockData.blocks[293]'(by decide +kernel)) = true := by decide +kernel
theorem block0294 : Tables.check (BlockData.blocks[294]'(by decide +kernel)) = true := by decide +kernel
theorem block0295 : Tables.check (BlockData.blocks[295]'(by decide +kernel)) = true := by decide +kernel
theorem block0296 : Tables.check (BlockData.blocks[296]'(by decide +kernel)) = true := by decide +kernel
theorem block0297 : Tables.check (BlockData.blocks[297]'(by decide +kernel)) = true := by decide +kernel
theorem block0298 : Tables.check (BlockData.blocks[298]'(by decide +kernel)) = true := by decide +kernel
theorem block0299 : Tables.check (BlockData.blocks[299]'(by decide +kernel)) = true := by decide +kernel
theorem block0300 : Tables.check (BlockData.blocks[300]'(by decide +kernel)) = true := by decide +kernel
theorem block0301 : Tables.check (BlockData.blocks[301]'(by decide +kernel)) = true := by decide +kernel
theorem block0302 : Tables.check (BlockData.blocks[302]'(by decide +kernel)) = true := by decide +kernel
theorem block0303 : Tables.check (BlockData.blocks[303]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts18
