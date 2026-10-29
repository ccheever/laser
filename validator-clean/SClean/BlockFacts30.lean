import SClean.Tables

namespace SClean.BlockFacts30
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0480 : Tables.check (BlockData.blocks[480]'(by decide +kernel)) = true := by decide +kernel
theorem block0481 : Tables.check (BlockData.blocks[481]'(by decide +kernel)) = true := by decide +kernel
theorem block0482 : Tables.check (BlockData.blocks[482]'(by decide +kernel)) = true := by decide +kernel
theorem block0483 : Tables.check (BlockData.blocks[483]'(by decide +kernel)) = true := by decide +kernel
theorem block0484 : Tables.check (BlockData.blocks[484]'(by decide +kernel)) = true := by decide +kernel
theorem block0485 : Tables.check (BlockData.blocks[485]'(by decide +kernel)) = true := by decide +kernel
theorem block0486 : Tables.check (BlockData.blocks[486]'(by decide +kernel)) = true := by decide +kernel
theorem block0487 : Tables.check (BlockData.blocks[487]'(by decide +kernel)) = true := by decide +kernel
theorem block0488 : Tables.check (BlockData.blocks[488]'(by decide +kernel)) = true := by decide +kernel
theorem block0489 : Tables.check (BlockData.blocks[489]'(by decide +kernel)) = true := by decide +kernel
theorem block0490 : Tables.check (BlockData.blocks[490]'(by decide +kernel)) = true := by decide +kernel
theorem block0491 : Tables.check (BlockData.blocks[491]'(by decide +kernel)) = true := by decide +kernel
theorem block0492 : Tables.check (BlockData.blocks[492]'(by decide +kernel)) = true := by decide +kernel
theorem block0493 : Tables.check (BlockData.blocks[493]'(by decide +kernel)) = true := by decide +kernel
theorem block0494 : Tables.check (BlockData.blocks[494]'(by decide +kernel)) = true := by decide +kernel
theorem block0495 : Tables.check (BlockData.blocks[495]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts30
