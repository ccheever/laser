import SClean.Tables

namespace SClean.BlockFacts39
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0624 : Tables.check (BlockData.blocks[624]'(by decide +kernel)) = true := by decide +kernel
theorem block0625 : Tables.check (BlockData.blocks[625]'(by decide +kernel)) = true := by decide +kernel
theorem block0626 : Tables.check (BlockData.blocks[626]'(by decide +kernel)) = true := by decide +kernel
theorem block0627 : Tables.check (BlockData.blocks[627]'(by decide +kernel)) = true := by decide +kernel
theorem block0628 : Tables.check (BlockData.blocks[628]'(by decide +kernel)) = true := by decide +kernel
theorem block0629 : Tables.check (BlockData.blocks[629]'(by decide +kernel)) = true := by decide +kernel
theorem block0630 : Tables.check (BlockData.blocks[630]'(by decide +kernel)) = true := by decide +kernel
theorem block0631 : Tables.check (BlockData.blocks[631]'(by decide +kernel)) = true := by decide +kernel
theorem block0632 : Tables.check (BlockData.blocks[632]'(by decide +kernel)) = true := by decide +kernel
theorem block0633 : Tables.check (BlockData.blocks[633]'(by decide +kernel)) = true := by decide +kernel
theorem block0634 : Tables.check (BlockData.blocks[634]'(by decide +kernel)) = true := by decide +kernel
theorem block0635 : Tables.check (BlockData.blocks[635]'(by decide +kernel)) = true := by decide +kernel
theorem block0636 : Tables.check (BlockData.blocks[636]'(by decide +kernel)) = true := by decide +kernel
theorem block0637 : Tables.check (BlockData.blocks[637]'(by decide +kernel)) = true := by decide +kernel
theorem block0638 : Tables.check (BlockData.blocks[638]'(by decide +kernel)) = true := by decide +kernel
theorem block0639 : Tables.check (BlockData.blocks[639]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts39
