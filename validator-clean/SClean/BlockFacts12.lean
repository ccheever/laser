import SClean.Tables

namespace SClean.BlockFacts12
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0192 : Tables.check (BlockData.blocks[192]'(by decide +kernel)) = true := by decide +kernel
theorem block0193 : Tables.check (BlockData.blocks[193]'(by decide +kernel)) = true := by decide +kernel
theorem block0194 : Tables.check (BlockData.blocks[194]'(by decide +kernel)) = true := by decide +kernel
theorem block0195 : Tables.check (BlockData.blocks[195]'(by decide +kernel)) = true := by decide +kernel
theorem block0196 : Tables.check (BlockData.blocks[196]'(by decide +kernel)) = true := by decide +kernel
theorem block0197 : Tables.check (BlockData.blocks[197]'(by decide +kernel)) = true := by decide +kernel
theorem block0198 : Tables.check (BlockData.blocks[198]'(by decide +kernel)) = true := by decide +kernel
theorem block0199 : Tables.check (BlockData.blocks[199]'(by decide +kernel)) = true := by decide +kernel
theorem block0200 : Tables.check (BlockData.blocks[200]'(by decide +kernel)) = true := by decide +kernel
theorem block0201 : Tables.check (BlockData.blocks[201]'(by decide +kernel)) = true := by decide +kernel
theorem block0202 : Tables.check (BlockData.blocks[202]'(by decide +kernel)) = true := by decide +kernel
theorem block0203 : Tables.check (BlockData.blocks[203]'(by decide +kernel)) = true := by decide +kernel
theorem block0204 : Tables.check (BlockData.blocks[204]'(by decide +kernel)) = true := by decide +kernel
theorem block0205 : Tables.check (BlockData.blocks[205]'(by decide +kernel)) = true := by decide +kernel
theorem block0206 : Tables.check (BlockData.blocks[206]'(by decide +kernel)) = true := by decide +kernel
theorem block0207 : Tables.check (BlockData.blocks[207]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts12
