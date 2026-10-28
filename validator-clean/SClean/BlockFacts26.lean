import SClean.Tables

namespace SClean.BlockFacts26
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0416 : Tables.check (BlockData.blocks[416]'(by decide +kernel)) = true := by decide +kernel
theorem block0417 : Tables.check (BlockData.blocks[417]'(by decide +kernel)) = true := by decide +kernel
theorem block0418 : Tables.check (BlockData.blocks[418]'(by decide +kernel)) = true := by decide +kernel
theorem block0419 : Tables.check (BlockData.blocks[419]'(by decide +kernel)) = true := by decide +kernel
theorem block0420 : Tables.check (BlockData.blocks[420]'(by decide +kernel)) = true := by decide +kernel
theorem block0421 : Tables.check (BlockData.blocks[421]'(by decide +kernel)) = true := by decide +kernel
theorem block0422 : Tables.check (BlockData.blocks[422]'(by decide +kernel)) = true := by decide +kernel
theorem block0423 : Tables.check (BlockData.blocks[423]'(by decide +kernel)) = true := by decide +kernel
theorem block0424 : Tables.check (BlockData.blocks[424]'(by decide +kernel)) = true := by decide +kernel
theorem block0425 : Tables.check (BlockData.blocks[425]'(by decide +kernel)) = true := by decide +kernel
theorem block0426 : Tables.check (BlockData.blocks[426]'(by decide +kernel)) = true := by decide +kernel
theorem block0427 : Tables.check (BlockData.blocks[427]'(by decide +kernel)) = true := by decide +kernel
theorem block0428 : Tables.check (BlockData.blocks[428]'(by decide +kernel)) = true := by decide +kernel
theorem block0429 : Tables.check (BlockData.blocks[429]'(by decide +kernel)) = true := by decide +kernel
theorem block0430 : Tables.check (BlockData.blocks[430]'(by decide +kernel)) = true := by decide +kernel
theorem block0431 : Tables.check (BlockData.blocks[431]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts26
