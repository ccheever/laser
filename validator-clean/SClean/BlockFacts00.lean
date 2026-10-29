import SClean.Tables

namespace SClean.BlockFacts00
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0000 : Tables.check (BlockData.blocks[0]'(by decide +kernel)) = true := by decide +kernel
theorem block0001 : Tables.check (BlockData.blocks[1]'(by decide +kernel)) = true := by decide +kernel
theorem block0002 : Tables.check (BlockData.blocks[2]'(by decide +kernel)) = true := by decide +kernel
theorem block0003 : Tables.check (BlockData.blocks[3]'(by decide +kernel)) = true := by decide +kernel
theorem block0004 : Tables.check (BlockData.blocks[4]'(by decide +kernel)) = true := by decide +kernel
theorem block0005 : Tables.check (BlockData.blocks[5]'(by decide +kernel)) = true := by decide +kernel
theorem block0006 : Tables.check (BlockData.blocks[6]'(by decide +kernel)) = true := by decide +kernel
theorem block0007 : Tables.check (BlockData.blocks[7]'(by decide +kernel)) = true := by decide +kernel
theorem block0008 : Tables.check (BlockData.blocks[8]'(by decide +kernel)) = true := by decide +kernel
theorem block0009 : Tables.check (BlockData.blocks[9]'(by decide +kernel)) = true := by decide +kernel
theorem block0010 : Tables.check (BlockData.blocks[10]'(by decide +kernel)) = true := by decide +kernel
theorem block0011 : Tables.check (BlockData.blocks[11]'(by decide +kernel)) = true := by decide +kernel
theorem block0012 : Tables.check (BlockData.blocks[12]'(by decide +kernel)) = true := by decide +kernel
theorem block0013 : Tables.check (BlockData.blocks[13]'(by decide +kernel)) = true := by decide +kernel
theorem block0014 : Tables.check (BlockData.blocks[14]'(by decide +kernel)) = true := by decide +kernel
theorem block0015 : Tables.check (BlockData.blocks[15]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts00
