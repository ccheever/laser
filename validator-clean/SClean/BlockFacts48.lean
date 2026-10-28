import SClean.Tables

namespace SClean.BlockFacts48
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0768 : Tables.check (BlockData.blocks[768]'(by decide +kernel)) = true := by decide +kernel
theorem block0769 : Tables.check (BlockData.blocks[769]'(by decide +kernel)) = true := by decide +kernel
theorem block0770 : Tables.check (BlockData.blocks[770]'(by decide +kernel)) = true := by decide +kernel
theorem block0771 : Tables.check (BlockData.blocks[771]'(by decide +kernel)) = true := by decide +kernel
theorem block0772 : Tables.check (BlockData.blocks[772]'(by decide +kernel)) = true := by decide +kernel
theorem block0773 : Tables.check (BlockData.blocks[773]'(by decide +kernel)) = true := by decide +kernel
theorem block0774 : Tables.check (BlockData.blocks[774]'(by decide +kernel)) = true := by decide +kernel
theorem block0775 : Tables.check (BlockData.blocks[775]'(by decide +kernel)) = true := by decide +kernel
theorem block0776 : Tables.check (BlockData.blocks[776]'(by decide +kernel)) = true := by decide +kernel
theorem block0777 : Tables.check (BlockData.blocks[777]'(by decide +kernel)) = true := by decide +kernel
theorem block0778 : Tables.check (BlockData.blocks[778]'(by decide +kernel)) = true := by decide +kernel
theorem block0779 : Tables.check (BlockData.blocks[779]'(by decide +kernel)) = true := by decide +kernel
theorem block0780 : Tables.check (BlockData.blocks[780]'(by decide +kernel)) = true := by decide +kernel
theorem block0781 : Tables.check (BlockData.blocks[781]'(by decide +kernel)) = true := by decide +kernel
theorem block0782 : Tables.check (BlockData.blocks[782]'(by decide +kernel)) = true := by decide +kernel
theorem block0783 : Tables.check (BlockData.blocks[783]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts48
