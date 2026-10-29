import SClean.Tables

namespace SClean.BlockFacts21
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0336 : Tables.check (BlockData.blocks[336]'(by decide +kernel)) = true := by decide +kernel
theorem block0337 : Tables.check (BlockData.blocks[337]'(by decide +kernel)) = true := by decide +kernel
theorem block0338 : Tables.check (BlockData.blocks[338]'(by decide +kernel)) = true := by decide +kernel
theorem block0339 : Tables.check (BlockData.blocks[339]'(by decide +kernel)) = true := by decide +kernel
theorem block0340 : Tables.check (BlockData.blocks[340]'(by decide +kernel)) = true := by decide +kernel
theorem block0341 : Tables.check (BlockData.blocks[341]'(by decide +kernel)) = true := by decide +kernel
theorem block0342 : Tables.check (BlockData.blocks[342]'(by decide +kernel)) = true := by decide +kernel
theorem block0343 : Tables.check (BlockData.blocks[343]'(by decide +kernel)) = true := by decide +kernel
theorem block0344 : Tables.check (BlockData.blocks[344]'(by decide +kernel)) = true := by decide +kernel
theorem block0345 : Tables.check (BlockData.blocks[345]'(by decide +kernel)) = true := by decide +kernel
theorem block0346 : Tables.check (BlockData.blocks[346]'(by decide +kernel)) = true := by decide +kernel
theorem block0347 : Tables.check (BlockData.blocks[347]'(by decide +kernel)) = true := by decide +kernel
theorem block0348 : Tables.check (BlockData.blocks[348]'(by decide +kernel)) = true := by decide +kernel
theorem block0349 : Tables.check (BlockData.blocks[349]'(by decide +kernel)) = true := by decide +kernel
theorem block0350 : Tables.check (BlockData.blocks[350]'(by decide +kernel)) = true := by decide +kernel
theorem block0351 : Tables.check (BlockData.blocks[351]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts21
