import SClean.Tables

namespace SClean.BlockFacts45
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0720 : Tables.check (BlockData.blocks[720]'(by decide +kernel)) = true := by decide +kernel
theorem block0721 : Tables.check (BlockData.blocks[721]'(by decide +kernel)) = true := by decide +kernel
theorem block0722 : Tables.check (BlockData.blocks[722]'(by decide +kernel)) = true := by decide +kernel
theorem block0723 : Tables.check (BlockData.blocks[723]'(by decide +kernel)) = true := by decide +kernel
theorem block0724 : Tables.check (BlockData.blocks[724]'(by decide +kernel)) = true := by decide +kernel
theorem block0725 : Tables.check (BlockData.blocks[725]'(by decide +kernel)) = true := by decide +kernel
theorem block0726 : Tables.check (BlockData.blocks[726]'(by decide +kernel)) = true := by decide +kernel
theorem block0727 : Tables.check (BlockData.blocks[727]'(by decide +kernel)) = true := by decide +kernel
theorem block0728 : Tables.check (BlockData.blocks[728]'(by decide +kernel)) = true := by decide +kernel
theorem block0729 : Tables.check (BlockData.blocks[729]'(by decide +kernel)) = true := by decide +kernel
theorem block0730 : Tables.check (BlockData.blocks[730]'(by decide +kernel)) = true := by decide +kernel
theorem block0731 : Tables.check (BlockData.blocks[731]'(by decide +kernel)) = true := by decide +kernel
theorem block0732 : Tables.check (BlockData.blocks[732]'(by decide +kernel)) = true := by decide +kernel
theorem block0733 : Tables.check (BlockData.blocks[733]'(by decide +kernel)) = true := by decide +kernel
theorem block0734 : Tables.check (BlockData.blocks[734]'(by decide +kernel)) = true := by decide +kernel
theorem block0735 : Tables.check (BlockData.blocks[735]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts45
