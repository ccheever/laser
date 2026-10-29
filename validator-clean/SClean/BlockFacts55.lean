import SClean.Tables

namespace SClean.BlockFacts55
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0880 : Tables.check (BlockData.blocks[880]'(by decide +kernel)) = true := by decide +kernel
theorem block0881 : Tables.check (BlockData.blocks[881]'(by decide +kernel)) = true := by decide +kernel
theorem block0882 : Tables.check (BlockData.blocks[882]'(by decide +kernel)) = true := by decide +kernel
theorem block0883 : Tables.check (BlockData.blocks[883]'(by decide +kernel)) = true := by decide +kernel
theorem block0884 : Tables.check (BlockData.blocks[884]'(by decide +kernel)) = true := by decide +kernel
theorem block0885 : Tables.check (BlockData.blocks[885]'(by decide +kernel)) = true := by decide +kernel
theorem block0886 : Tables.check (BlockData.blocks[886]'(by decide +kernel)) = true := by decide +kernel
theorem block0887 : Tables.check (BlockData.blocks[887]'(by decide +kernel)) = true := by decide +kernel
theorem block0888 : Tables.check (BlockData.blocks[888]'(by decide +kernel)) = true := by decide +kernel
theorem block0889 : Tables.check (BlockData.blocks[889]'(by decide +kernel)) = true := by decide +kernel
theorem block0890 : Tables.check (BlockData.blocks[890]'(by decide +kernel)) = true := by decide +kernel
theorem block0891 : Tables.check (BlockData.blocks[891]'(by decide +kernel)) = true := by decide +kernel
theorem block0892 : Tables.check (BlockData.blocks[892]'(by decide +kernel)) = true := by decide +kernel
theorem block0893 : Tables.check (BlockData.blocks[893]'(by decide +kernel)) = true := by decide +kernel
theorem block0894 : Tables.check (BlockData.blocks[894]'(by decide +kernel)) = true := by decide +kernel
theorem block0895 : Tables.check (BlockData.blocks[895]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts55
