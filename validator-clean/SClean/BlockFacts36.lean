import SClean.Tables

namespace SClean.BlockFacts36
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0576 : Tables.check (BlockData.blocks[576]'(by decide +kernel)) = true := by decide +kernel
theorem block0577 : Tables.check (BlockData.blocks[577]'(by decide +kernel)) = true := by decide +kernel
theorem block0578 : Tables.check (BlockData.blocks[578]'(by decide +kernel)) = true := by decide +kernel
theorem block0579 : Tables.check (BlockData.blocks[579]'(by decide +kernel)) = true := by decide +kernel
theorem block0580 : Tables.check (BlockData.blocks[580]'(by decide +kernel)) = true := by decide +kernel
theorem block0581 : Tables.check (BlockData.blocks[581]'(by decide +kernel)) = true := by decide +kernel
theorem block0582 : Tables.check (BlockData.blocks[582]'(by decide +kernel)) = true := by decide +kernel
theorem block0583 : Tables.check (BlockData.blocks[583]'(by decide +kernel)) = true := by decide +kernel
theorem block0584 : Tables.check (BlockData.blocks[584]'(by decide +kernel)) = true := by decide +kernel
theorem block0585 : Tables.check (BlockData.blocks[585]'(by decide +kernel)) = true := by decide +kernel
theorem block0586 : Tables.check (BlockData.blocks[586]'(by decide +kernel)) = true := by decide +kernel
theorem block0587 : Tables.check (BlockData.blocks[587]'(by decide +kernel)) = true := by decide +kernel
theorem block0588 : Tables.check (BlockData.blocks[588]'(by decide +kernel)) = true := by decide +kernel
theorem block0589 : Tables.check (BlockData.blocks[589]'(by decide +kernel)) = true := by decide +kernel
theorem block0590 : Tables.check (BlockData.blocks[590]'(by decide +kernel)) = true := by decide +kernel
theorem block0591 : Tables.check (BlockData.blocks[591]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts36
