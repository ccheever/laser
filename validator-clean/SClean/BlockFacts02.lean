import SClean.Tables

namespace SClean.BlockFacts02
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0032 : Tables.check (BlockData.blocks[32]'(by decide +kernel)) = true := by decide +kernel
theorem block0033 : Tables.check (BlockData.blocks[33]'(by decide +kernel)) = true := by decide +kernel
theorem block0034 : Tables.check (BlockData.blocks[34]'(by decide +kernel)) = true := by decide +kernel
theorem block0035 : Tables.check (BlockData.blocks[35]'(by decide +kernel)) = true := by decide +kernel
theorem block0036 : Tables.check (BlockData.blocks[36]'(by decide +kernel)) = true := by decide +kernel
theorem block0037 : Tables.check (BlockData.blocks[37]'(by decide +kernel)) = true := by decide +kernel
theorem block0038 : Tables.check (BlockData.blocks[38]'(by decide +kernel)) = true := by decide +kernel
theorem block0039 : Tables.check (BlockData.blocks[39]'(by decide +kernel)) = true := by decide +kernel
theorem block0040 : Tables.check (BlockData.blocks[40]'(by decide +kernel)) = true := by decide +kernel
theorem block0041 : Tables.check (BlockData.blocks[41]'(by decide +kernel)) = true := by decide +kernel
theorem block0042 : Tables.check (BlockData.blocks[42]'(by decide +kernel)) = true := by decide +kernel
theorem block0043 : Tables.check (BlockData.blocks[43]'(by decide +kernel)) = true := by decide +kernel
theorem block0044 : Tables.check (BlockData.blocks[44]'(by decide +kernel)) = true := by decide +kernel
theorem block0045 : Tables.check (BlockData.blocks[45]'(by decide +kernel)) = true := by decide +kernel
theorem block0046 : Tables.check (BlockData.blocks[46]'(by decide +kernel)) = true := by decide +kernel
theorem block0047 : Tables.check (BlockData.blocks[47]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts02
