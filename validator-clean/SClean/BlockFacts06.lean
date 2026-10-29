import SClean.Tables

namespace SClean.BlockFacts06
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0096 : Tables.check (BlockData.blocks[96]'(by decide +kernel)) = true := by decide +kernel
theorem block0097 : Tables.check (BlockData.blocks[97]'(by decide +kernel)) = true := by decide +kernel
theorem block0098 : Tables.check (BlockData.blocks[98]'(by decide +kernel)) = true := by decide +kernel
theorem block0099 : Tables.check (BlockData.blocks[99]'(by decide +kernel)) = true := by decide +kernel
theorem block0100 : Tables.check (BlockData.blocks[100]'(by decide +kernel)) = true := by decide +kernel
theorem block0101 : Tables.check (BlockData.blocks[101]'(by decide +kernel)) = true := by decide +kernel
theorem block0102 : Tables.check (BlockData.blocks[102]'(by decide +kernel)) = true := by decide +kernel
theorem block0103 : Tables.check (BlockData.blocks[103]'(by decide +kernel)) = true := by decide +kernel
theorem block0104 : Tables.check (BlockData.blocks[104]'(by decide +kernel)) = true := by decide +kernel
theorem block0105 : Tables.check (BlockData.blocks[105]'(by decide +kernel)) = true := by decide +kernel
theorem block0106 : Tables.check (BlockData.blocks[106]'(by decide +kernel)) = true := by decide +kernel
theorem block0107 : Tables.check (BlockData.blocks[107]'(by decide +kernel)) = true := by decide +kernel
theorem block0108 : Tables.check (BlockData.blocks[108]'(by decide +kernel)) = true := by decide +kernel
theorem block0109 : Tables.check (BlockData.blocks[109]'(by decide +kernel)) = true := by decide +kernel
theorem block0110 : Tables.check (BlockData.blocks[110]'(by decide +kernel)) = true := by decide +kernel
theorem block0111 : Tables.check (BlockData.blocks[111]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts06
