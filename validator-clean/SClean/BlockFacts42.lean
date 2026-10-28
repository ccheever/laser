import SClean.Tables

namespace SClean.BlockFacts42
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0672 : Tables.check (BlockData.blocks[672]'(by decide +kernel)) = true := by decide +kernel
theorem block0673 : Tables.check (BlockData.blocks[673]'(by decide +kernel)) = true := by decide +kernel
theorem block0674 : Tables.check (BlockData.blocks[674]'(by decide +kernel)) = true := by decide +kernel
theorem block0675 : Tables.check (BlockData.blocks[675]'(by decide +kernel)) = true := by decide +kernel
theorem block0676 : Tables.check (BlockData.blocks[676]'(by decide +kernel)) = true := by decide +kernel
theorem block0677 : Tables.check (BlockData.blocks[677]'(by decide +kernel)) = true := by decide +kernel
theorem block0678 : Tables.check (BlockData.blocks[678]'(by decide +kernel)) = true := by decide +kernel
theorem block0679 : Tables.check (BlockData.blocks[679]'(by decide +kernel)) = true := by decide +kernel
theorem block0680 : Tables.check (BlockData.blocks[680]'(by decide +kernel)) = true := by decide +kernel
theorem block0681 : Tables.check (BlockData.blocks[681]'(by decide +kernel)) = true := by decide +kernel
theorem block0682 : Tables.check (BlockData.blocks[682]'(by decide +kernel)) = true := by decide +kernel
theorem block0683 : Tables.check (BlockData.blocks[683]'(by decide +kernel)) = true := by decide +kernel
theorem block0684 : Tables.check (BlockData.blocks[684]'(by decide +kernel)) = true := by decide +kernel
theorem block0685 : Tables.check (BlockData.blocks[685]'(by decide +kernel)) = true := by decide +kernel
theorem block0686 : Tables.check (BlockData.blocks[686]'(by decide +kernel)) = true := by decide +kernel
theorem block0687 : Tables.check (BlockData.blocks[687]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts42
