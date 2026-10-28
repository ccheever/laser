import SClean.Tables

namespace SClean.BlockFacts46
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0736 : Tables.check (BlockData.blocks[736]'(by decide +kernel)) = true := by decide +kernel
theorem block0737 : Tables.check (BlockData.blocks[737]'(by decide +kernel)) = true := by decide +kernel
theorem block0738 : Tables.check (BlockData.blocks[738]'(by decide +kernel)) = true := by decide +kernel
theorem block0739 : Tables.check (BlockData.blocks[739]'(by decide +kernel)) = true := by decide +kernel
theorem block0740 : Tables.check (BlockData.blocks[740]'(by decide +kernel)) = true := by decide +kernel
theorem block0741 : Tables.check (BlockData.blocks[741]'(by decide +kernel)) = true := by decide +kernel
theorem block0742 : Tables.check (BlockData.blocks[742]'(by decide +kernel)) = true := by decide +kernel
theorem block0743 : Tables.check (BlockData.blocks[743]'(by decide +kernel)) = true := by decide +kernel
theorem block0744 : Tables.check (BlockData.blocks[744]'(by decide +kernel)) = true := by decide +kernel
theorem block0745 : Tables.check (BlockData.blocks[745]'(by decide +kernel)) = true := by decide +kernel
theorem block0746 : Tables.check (BlockData.blocks[746]'(by decide +kernel)) = true := by decide +kernel
theorem block0747 : Tables.check (BlockData.blocks[747]'(by decide +kernel)) = true := by decide +kernel
theorem block0748 : Tables.check (BlockData.blocks[748]'(by decide +kernel)) = true := by decide +kernel
theorem block0749 : Tables.check (BlockData.blocks[749]'(by decide +kernel)) = true := by decide +kernel
theorem block0750 : Tables.check (BlockData.blocks[750]'(by decide +kernel)) = true := by decide +kernel
theorem block0751 : Tables.check (BlockData.blocks[751]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts46
