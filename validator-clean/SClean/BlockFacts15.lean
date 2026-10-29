import SClean.Tables

namespace SClean.BlockFacts15
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0240 : Tables.check (BlockData.blocks[240]'(by decide +kernel)) = true := by decide +kernel
theorem block0241 : Tables.check (BlockData.blocks[241]'(by decide +kernel)) = true := by decide +kernel
theorem block0242 : Tables.check (BlockData.blocks[242]'(by decide +kernel)) = true := by decide +kernel
theorem block0243 : Tables.check (BlockData.blocks[243]'(by decide +kernel)) = true := by decide +kernel
theorem block0244 : Tables.check (BlockData.blocks[244]'(by decide +kernel)) = true := by decide +kernel
theorem block0245 : Tables.check (BlockData.blocks[245]'(by decide +kernel)) = true := by decide +kernel
theorem block0246 : Tables.check (BlockData.blocks[246]'(by decide +kernel)) = true := by decide +kernel
theorem block0247 : Tables.check (BlockData.blocks[247]'(by decide +kernel)) = true := by decide +kernel
theorem block0248 : Tables.check (BlockData.blocks[248]'(by decide +kernel)) = true := by decide +kernel
theorem block0249 : Tables.check (BlockData.blocks[249]'(by decide +kernel)) = true := by decide +kernel
theorem block0250 : Tables.check (BlockData.blocks[250]'(by decide +kernel)) = true := by decide +kernel
theorem block0251 : Tables.check (BlockData.blocks[251]'(by decide +kernel)) = true := by decide +kernel
theorem block0252 : Tables.check (BlockData.blocks[252]'(by decide +kernel)) = true := by decide +kernel
theorem block0253 : Tables.check (BlockData.blocks[253]'(by decide +kernel)) = true := by decide +kernel
theorem block0254 : Tables.check (BlockData.blocks[254]'(by decide +kernel)) = true := by decide +kernel
theorem block0255 : Tables.check (BlockData.blocks[255]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts15
