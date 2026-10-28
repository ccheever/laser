import SClean.Tables

namespace SClean.BlockFacts44
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0704 : Tables.check (BlockData.blocks[704]'(by decide +kernel)) = true := by decide +kernel
theorem block0705 : Tables.check (BlockData.blocks[705]'(by decide +kernel)) = true := by decide +kernel
theorem block0706 : Tables.check (BlockData.blocks[706]'(by decide +kernel)) = true := by decide +kernel
theorem block0707 : Tables.check (BlockData.blocks[707]'(by decide +kernel)) = true := by decide +kernel
theorem block0708 : Tables.check (BlockData.blocks[708]'(by decide +kernel)) = true := by decide +kernel
theorem block0709 : Tables.check (BlockData.blocks[709]'(by decide +kernel)) = true := by decide +kernel
theorem block0710 : Tables.check (BlockData.blocks[710]'(by decide +kernel)) = true := by decide +kernel
theorem block0711 : Tables.check (BlockData.blocks[711]'(by decide +kernel)) = true := by decide +kernel
theorem block0712 : Tables.check (BlockData.blocks[712]'(by decide +kernel)) = true := by decide +kernel
theorem block0713 : Tables.check (BlockData.blocks[713]'(by decide +kernel)) = true := by decide +kernel
theorem block0714 : Tables.check (BlockData.blocks[714]'(by decide +kernel)) = true := by decide +kernel
theorem block0715 : Tables.check (BlockData.blocks[715]'(by decide +kernel)) = true := by decide +kernel
theorem block0716 : Tables.check (BlockData.blocks[716]'(by decide +kernel)) = true := by decide +kernel
theorem block0717 : Tables.check (BlockData.blocks[717]'(by decide +kernel)) = true := by decide +kernel
theorem block0718 : Tables.check (BlockData.blocks[718]'(by decide +kernel)) = true := by decide +kernel
theorem block0719 : Tables.check (BlockData.blocks[719]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts44
