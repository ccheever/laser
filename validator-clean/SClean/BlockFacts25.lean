import SClean.Tables

namespace SClean.BlockFacts25
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0400 : Tables.check (BlockData.blocks[400]'(by decide +kernel)) = true := by decide +kernel
theorem block0401 : Tables.check (BlockData.blocks[401]'(by decide +kernel)) = true := by decide +kernel
theorem block0402 : Tables.check (BlockData.blocks[402]'(by decide +kernel)) = true := by decide +kernel
theorem block0403 : Tables.check (BlockData.blocks[403]'(by decide +kernel)) = true := by decide +kernel
theorem block0404 : Tables.check (BlockData.blocks[404]'(by decide +kernel)) = true := by decide +kernel
theorem block0405 : Tables.check (BlockData.blocks[405]'(by decide +kernel)) = true := by decide +kernel
theorem block0406 : Tables.check (BlockData.blocks[406]'(by decide +kernel)) = true := by decide +kernel
theorem block0407 : Tables.check (BlockData.blocks[407]'(by decide +kernel)) = true := by decide +kernel
theorem block0408 : Tables.check (BlockData.blocks[408]'(by decide +kernel)) = true := by decide +kernel
theorem block0409 : Tables.check (BlockData.blocks[409]'(by decide +kernel)) = true := by decide +kernel
theorem block0410 : Tables.check (BlockData.blocks[410]'(by decide +kernel)) = true := by decide +kernel
theorem block0411 : Tables.check (BlockData.blocks[411]'(by decide +kernel)) = true := by decide +kernel
theorem block0412 : Tables.check (BlockData.blocks[412]'(by decide +kernel)) = true := by decide +kernel
theorem block0413 : Tables.check (BlockData.blocks[413]'(by decide +kernel)) = true := by decide +kernel
theorem block0414 : Tables.check (BlockData.blocks[414]'(by decide +kernel)) = true := by decide +kernel
theorem block0415 : Tables.check (BlockData.blocks[415]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts25
