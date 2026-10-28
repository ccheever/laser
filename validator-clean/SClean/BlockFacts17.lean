import SClean.Tables

namespace SClean.BlockFacts17
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0272 : Tables.check (BlockData.blocks[272]'(by decide +kernel)) = true := by decide +kernel
theorem block0273 : Tables.check (BlockData.blocks[273]'(by decide +kernel)) = true := by decide +kernel
theorem block0274 : Tables.check (BlockData.blocks[274]'(by decide +kernel)) = true := by decide +kernel
theorem block0275 : Tables.check (BlockData.blocks[275]'(by decide +kernel)) = true := by decide +kernel
theorem block0276 : Tables.check (BlockData.blocks[276]'(by decide +kernel)) = true := by decide +kernel
theorem block0277 : Tables.check (BlockData.blocks[277]'(by decide +kernel)) = true := by decide +kernel
theorem block0278 : Tables.check (BlockData.blocks[278]'(by decide +kernel)) = true := by decide +kernel
theorem block0279 : Tables.check (BlockData.blocks[279]'(by decide +kernel)) = true := by decide +kernel
theorem block0280 : Tables.check (BlockData.blocks[280]'(by decide +kernel)) = true := by decide +kernel
theorem block0281 : Tables.check (BlockData.blocks[281]'(by decide +kernel)) = true := by decide +kernel
theorem block0282 : Tables.check (BlockData.blocks[282]'(by decide +kernel)) = true := by decide +kernel
theorem block0283 : Tables.check (BlockData.blocks[283]'(by decide +kernel)) = true := by decide +kernel
theorem block0284 : Tables.check (BlockData.blocks[284]'(by decide +kernel)) = true := by decide +kernel
theorem block0285 : Tables.check (BlockData.blocks[285]'(by decide +kernel)) = true := by decide +kernel
theorem block0286 : Tables.check (BlockData.blocks[286]'(by decide +kernel)) = true := by decide +kernel
theorem block0287 : Tables.check (BlockData.blocks[287]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts17
