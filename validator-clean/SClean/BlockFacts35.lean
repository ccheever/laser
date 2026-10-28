import SClean.Tables

namespace SClean.BlockFacts35
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0560 : Tables.check (BlockData.blocks[560]'(by decide +kernel)) = true := by decide +kernel
theorem block0561 : Tables.check (BlockData.blocks[561]'(by decide +kernel)) = true := by decide +kernel
theorem block0562 : Tables.check (BlockData.blocks[562]'(by decide +kernel)) = true := by decide +kernel
theorem block0563 : Tables.check (BlockData.blocks[563]'(by decide +kernel)) = true := by decide +kernel
theorem block0564 : Tables.check (BlockData.blocks[564]'(by decide +kernel)) = true := by decide +kernel
theorem block0565 : Tables.check (BlockData.blocks[565]'(by decide +kernel)) = true := by decide +kernel
theorem block0566 : Tables.check (BlockData.blocks[566]'(by decide +kernel)) = true := by decide +kernel
theorem block0567 : Tables.check (BlockData.blocks[567]'(by decide +kernel)) = true := by decide +kernel
theorem block0568 : Tables.check (BlockData.blocks[568]'(by decide +kernel)) = true := by decide +kernel
theorem block0569 : Tables.check (BlockData.blocks[569]'(by decide +kernel)) = true := by decide +kernel
theorem block0570 : Tables.check (BlockData.blocks[570]'(by decide +kernel)) = true := by decide +kernel
theorem block0571 : Tables.check (BlockData.blocks[571]'(by decide +kernel)) = true := by decide +kernel
theorem block0572 : Tables.check (BlockData.blocks[572]'(by decide +kernel)) = true := by decide +kernel
theorem block0573 : Tables.check (BlockData.blocks[573]'(by decide +kernel)) = true := by decide +kernel
theorem block0574 : Tables.check (BlockData.blocks[574]'(by decide +kernel)) = true := by decide +kernel
theorem block0575 : Tables.check (BlockData.blocks[575]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts35
