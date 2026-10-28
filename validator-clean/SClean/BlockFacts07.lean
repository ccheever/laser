import SClean.Tables

namespace SClean.BlockFacts07
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0112 : Tables.check (BlockData.blocks[112]'(by decide +kernel)) = true := by decide +kernel
theorem block0113 : Tables.check (BlockData.blocks[113]'(by decide +kernel)) = true := by decide +kernel
theorem block0114 : Tables.check (BlockData.blocks[114]'(by decide +kernel)) = true := by decide +kernel
theorem block0115 : Tables.check (BlockData.blocks[115]'(by decide +kernel)) = true := by decide +kernel
theorem block0116 : Tables.check (BlockData.blocks[116]'(by decide +kernel)) = true := by decide +kernel
theorem block0117 : Tables.check (BlockData.blocks[117]'(by decide +kernel)) = true := by decide +kernel
theorem block0118 : Tables.check (BlockData.blocks[118]'(by decide +kernel)) = true := by decide +kernel
theorem block0119 : Tables.check (BlockData.blocks[119]'(by decide +kernel)) = true := by decide +kernel
theorem block0120 : Tables.check (BlockData.blocks[120]'(by decide +kernel)) = true := by decide +kernel
theorem block0121 : Tables.check (BlockData.blocks[121]'(by decide +kernel)) = true := by decide +kernel
theorem block0122 : Tables.check (BlockData.blocks[122]'(by decide +kernel)) = true := by decide +kernel
theorem block0123 : Tables.check (BlockData.blocks[123]'(by decide +kernel)) = true := by decide +kernel
theorem block0124 : Tables.check (BlockData.blocks[124]'(by decide +kernel)) = true := by decide +kernel
theorem block0125 : Tables.check (BlockData.blocks[125]'(by decide +kernel)) = true := by decide +kernel
theorem block0126 : Tables.check (BlockData.blocks[126]'(by decide +kernel)) = true := by decide +kernel
theorem block0127 : Tables.check (BlockData.blocks[127]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts07
