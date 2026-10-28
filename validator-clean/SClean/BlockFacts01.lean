import SClean.Tables

namespace SClean.BlockFacts01
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0016 : Tables.check (BlockData.blocks[16]'(by decide +kernel)) = true := by decide +kernel
theorem block0017 : Tables.check (BlockData.blocks[17]'(by decide +kernel)) = true := by decide +kernel
theorem block0018 : Tables.check (BlockData.blocks[18]'(by decide +kernel)) = true := by decide +kernel
theorem block0019 : Tables.check (BlockData.blocks[19]'(by decide +kernel)) = true := by decide +kernel
theorem block0020 : Tables.check (BlockData.blocks[20]'(by decide +kernel)) = true := by decide +kernel
theorem block0021 : Tables.check (BlockData.blocks[21]'(by decide +kernel)) = true := by decide +kernel
theorem block0022 : Tables.check (BlockData.blocks[22]'(by decide +kernel)) = true := by decide +kernel
theorem block0023 : Tables.check (BlockData.blocks[23]'(by decide +kernel)) = true := by decide +kernel
theorem block0024 : Tables.check (BlockData.blocks[24]'(by decide +kernel)) = true := by decide +kernel
theorem block0025 : Tables.check (BlockData.blocks[25]'(by decide +kernel)) = true := by decide +kernel
theorem block0026 : Tables.check (BlockData.blocks[26]'(by decide +kernel)) = true := by decide +kernel
theorem block0027 : Tables.check (BlockData.blocks[27]'(by decide +kernel)) = true := by decide +kernel
theorem block0028 : Tables.check (BlockData.blocks[28]'(by decide +kernel)) = true := by decide +kernel
theorem block0029 : Tables.check (BlockData.blocks[29]'(by decide +kernel)) = true := by decide +kernel
theorem block0030 : Tables.check (BlockData.blocks[30]'(by decide +kernel)) = true := by decide +kernel
theorem block0031 : Tables.check (BlockData.blocks[31]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts01
