import SClean.Tables

namespace SClean.BlockFacts14
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0224 : Tables.check (BlockData.blocks[224]'(by decide +kernel)) = true := by decide +kernel
theorem block0225 : Tables.check (BlockData.blocks[225]'(by decide +kernel)) = true := by decide +kernel
theorem block0226 : Tables.check (BlockData.blocks[226]'(by decide +kernel)) = true := by decide +kernel
theorem block0227 : Tables.check (BlockData.blocks[227]'(by decide +kernel)) = true := by decide +kernel
theorem block0228 : Tables.check (BlockData.blocks[228]'(by decide +kernel)) = true := by decide +kernel
theorem block0229 : Tables.check (BlockData.blocks[229]'(by decide +kernel)) = true := by decide +kernel
theorem block0230 : Tables.check (BlockData.blocks[230]'(by decide +kernel)) = true := by decide +kernel
theorem block0231 : Tables.check (BlockData.blocks[231]'(by decide +kernel)) = true := by decide +kernel
theorem block0232 : Tables.check (BlockData.blocks[232]'(by decide +kernel)) = true := by decide +kernel
theorem block0233 : Tables.check (BlockData.blocks[233]'(by decide +kernel)) = true := by decide +kernel
theorem block0234 : Tables.check (BlockData.blocks[234]'(by decide +kernel)) = true := by decide +kernel
theorem block0235 : Tables.check (BlockData.blocks[235]'(by decide +kernel)) = true := by decide +kernel
theorem block0236 : Tables.check (BlockData.blocks[236]'(by decide +kernel)) = true := by decide +kernel
theorem block0237 : Tables.check (BlockData.blocks[237]'(by decide +kernel)) = true := by decide +kernel
theorem block0238 : Tables.check (BlockData.blocks[238]'(by decide +kernel)) = true := by decide +kernel
theorem block0239 : Tables.check (BlockData.blocks[239]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts14
