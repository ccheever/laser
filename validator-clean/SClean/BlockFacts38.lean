import SClean.Tables

namespace SClean.BlockFacts38
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0608 : Tables.check (BlockData.blocks[608]'(by decide +kernel)) = true := by decide +kernel
theorem block0609 : Tables.check (BlockData.blocks[609]'(by decide +kernel)) = true := by decide +kernel
theorem block0610 : Tables.check (BlockData.blocks[610]'(by decide +kernel)) = true := by decide +kernel
theorem block0611 : Tables.check (BlockData.blocks[611]'(by decide +kernel)) = true := by decide +kernel
theorem block0612 : Tables.check (BlockData.blocks[612]'(by decide +kernel)) = true := by decide +kernel
theorem block0613 : Tables.check (BlockData.blocks[613]'(by decide +kernel)) = true := by decide +kernel
theorem block0614 : Tables.check (BlockData.blocks[614]'(by decide +kernel)) = true := by decide +kernel
theorem block0615 : Tables.check (BlockData.blocks[615]'(by decide +kernel)) = true := by decide +kernel
theorem block0616 : Tables.check (BlockData.blocks[616]'(by decide +kernel)) = true := by decide +kernel
theorem block0617 : Tables.check (BlockData.blocks[617]'(by decide +kernel)) = true := by decide +kernel
theorem block0618 : Tables.check (BlockData.blocks[618]'(by decide +kernel)) = true := by decide +kernel
theorem block0619 : Tables.check (BlockData.blocks[619]'(by decide +kernel)) = true := by decide +kernel
theorem block0620 : Tables.check (BlockData.blocks[620]'(by decide +kernel)) = true := by decide +kernel
theorem block0621 : Tables.check (BlockData.blocks[621]'(by decide +kernel)) = true := by decide +kernel
theorem block0622 : Tables.check (BlockData.blocks[622]'(by decide +kernel)) = true := by decide +kernel
theorem block0623 : Tables.check (BlockData.blocks[623]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts38
