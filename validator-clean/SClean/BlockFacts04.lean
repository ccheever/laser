import SClean.Tables

namespace SClean.BlockFacts04
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0064 : Tables.check (BlockData.blocks[64]'(by decide +kernel)) = true := by decide +kernel
theorem block0065 : Tables.check (BlockData.blocks[65]'(by decide +kernel)) = true := by decide +kernel
theorem block0066 : Tables.check (BlockData.blocks[66]'(by decide +kernel)) = true := by decide +kernel
theorem block0067 : Tables.check (BlockData.blocks[67]'(by decide +kernel)) = true := by decide +kernel
theorem block0068 : Tables.check (BlockData.blocks[68]'(by decide +kernel)) = true := by decide +kernel
theorem block0069 : Tables.check (BlockData.blocks[69]'(by decide +kernel)) = true := by decide +kernel
theorem block0070 : Tables.check (BlockData.blocks[70]'(by decide +kernel)) = true := by decide +kernel
theorem block0071 : Tables.check (BlockData.blocks[71]'(by decide +kernel)) = true := by decide +kernel
theorem block0072 : Tables.check (BlockData.blocks[72]'(by decide +kernel)) = true := by decide +kernel
theorem block0073 : Tables.check (BlockData.blocks[73]'(by decide +kernel)) = true := by decide +kernel
theorem block0074 : Tables.check (BlockData.blocks[74]'(by decide +kernel)) = true := by decide +kernel
theorem block0075 : Tables.check (BlockData.blocks[75]'(by decide +kernel)) = true := by decide +kernel
theorem block0076 : Tables.check (BlockData.blocks[76]'(by decide +kernel)) = true := by decide +kernel
theorem block0077 : Tables.check (BlockData.blocks[77]'(by decide +kernel)) = true := by decide +kernel
theorem block0078 : Tables.check (BlockData.blocks[78]'(by decide +kernel)) = true := by decide +kernel
theorem block0079 : Tables.check (BlockData.blocks[79]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts04
