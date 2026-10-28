import SClean.Tables

namespace SClean.BlockFacts20
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0320 : Tables.check (BlockData.blocks[320]'(by decide +kernel)) = true := by decide +kernel
theorem block0321 : Tables.check (BlockData.blocks[321]'(by decide +kernel)) = true := by decide +kernel
theorem block0322 : Tables.check (BlockData.blocks[322]'(by decide +kernel)) = true := by decide +kernel
theorem block0323 : Tables.check (BlockData.blocks[323]'(by decide +kernel)) = true := by decide +kernel
theorem block0324 : Tables.check (BlockData.blocks[324]'(by decide +kernel)) = true := by decide +kernel
theorem block0325 : Tables.check (BlockData.blocks[325]'(by decide +kernel)) = true := by decide +kernel
theorem block0326 : Tables.check (BlockData.blocks[326]'(by decide +kernel)) = true := by decide +kernel
theorem block0327 : Tables.check (BlockData.blocks[327]'(by decide +kernel)) = true := by decide +kernel
theorem block0328 : Tables.check (BlockData.blocks[328]'(by decide +kernel)) = true := by decide +kernel
theorem block0329 : Tables.check (BlockData.blocks[329]'(by decide +kernel)) = true := by decide +kernel
theorem block0330 : Tables.check (BlockData.blocks[330]'(by decide +kernel)) = true := by decide +kernel
theorem block0331 : Tables.check (BlockData.blocks[331]'(by decide +kernel)) = true := by decide +kernel
theorem block0332 : Tables.check (BlockData.blocks[332]'(by decide +kernel)) = true := by decide +kernel
theorem block0333 : Tables.check (BlockData.blocks[333]'(by decide +kernel)) = true := by decide +kernel
theorem block0334 : Tables.check (BlockData.blocks[334]'(by decide +kernel)) = true := by decide +kernel
theorem block0335 : Tables.check (BlockData.blocks[335]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts20
