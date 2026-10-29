import SClean.Tables

namespace SClean.BlockFacts56
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0896 : Tables.check (BlockData.blocks[896]'(by decide +kernel)) = true := by decide +kernel
theorem block0897 : Tables.check (BlockData.blocks[897]'(by decide +kernel)) = true := by decide +kernel
theorem block0898 : Tables.check (BlockData.blocks[898]'(by decide +kernel)) = true := by decide +kernel
theorem block0899 : Tables.check (BlockData.blocks[899]'(by decide +kernel)) = true := by decide +kernel
theorem block0900 : Tables.check (BlockData.blocks[900]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts56
