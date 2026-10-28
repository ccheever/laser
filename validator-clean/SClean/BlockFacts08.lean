import SClean.Tables

namespace SClean.BlockFacts08
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0128 : Tables.check (BlockData.blocks[128]'(by decide +kernel)) = true := by decide +kernel
theorem block0129 : Tables.check (BlockData.blocks[129]'(by decide +kernel)) = true := by decide +kernel
theorem block0130 : Tables.check (BlockData.blocks[130]'(by decide +kernel)) = true := by decide +kernel
theorem block0131 : Tables.check (BlockData.blocks[131]'(by decide +kernel)) = true := by decide +kernel
theorem block0132 : Tables.check (BlockData.blocks[132]'(by decide +kernel)) = true := by decide +kernel
theorem block0133 : Tables.check (BlockData.blocks[133]'(by decide +kernel)) = true := by decide +kernel
theorem block0134 : Tables.check (BlockData.blocks[134]'(by decide +kernel)) = true := by decide +kernel
theorem block0135 : Tables.check (BlockData.blocks[135]'(by decide +kernel)) = true := by decide +kernel
theorem block0136 : Tables.check (BlockData.blocks[136]'(by decide +kernel)) = true := by decide +kernel
theorem block0137 : Tables.check (BlockData.blocks[137]'(by decide +kernel)) = true := by decide +kernel
theorem block0138 : Tables.check (BlockData.blocks[138]'(by decide +kernel)) = true := by decide +kernel
theorem block0139 : Tables.check (BlockData.blocks[139]'(by decide +kernel)) = true := by decide +kernel
theorem block0140 : Tables.check (BlockData.blocks[140]'(by decide +kernel)) = true := by decide +kernel
theorem block0141 : Tables.check (BlockData.blocks[141]'(by decide +kernel)) = true := by decide +kernel
theorem block0142 : Tables.check (BlockData.blocks[142]'(by decide +kernel)) = true := by decide +kernel
theorem block0143 : Tables.check (BlockData.blocks[143]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts08
