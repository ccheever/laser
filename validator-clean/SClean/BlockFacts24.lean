import SClean.Tables

namespace SClean.BlockFacts24
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0384 : Tables.check (BlockData.blocks[384]'(by decide +kernel)) = true := by decide +kernel
theorem block0385 : Tables.check (BlockData.blocks[385]'(by decide +kernel)) = true := by decide +kernel
theorem block0386 : Tables.check (BlockData.blocks[386]'(by decide +kernel)) = true := by decide +kernel
theorem block0387 : Tables.check (BlockData.blocks[387]'(by decide +kernel)) = true := by decide +kernel
theorem block0388 : Tables.check (BlockData.blocks[388]'(by decide +kernel)) = true := by decide +kernel
theorem block0389 : Tables.check (BlockData.blocks[389]'(by decide +kernel)) = true := by decide +kernel
theorem block0390 : Tables.check (BlockData.blocks[390]'(by decide +kernel)) = true := by decide +kernel
theorem block0391 : Tables.check (BlockData.blocks[391]'(by decide +kernel)) = true := by decide +kernel
theorem block0392 : Tables.check (BlockData.blocks[392]'(by decide +kernel)) = true := by decide +kernel
theorem block0393 : Tables.check (BlockData.blocks[393]'(by decide +kernel)) = true := by decide +kernel
theorem block0394 : Tables.check (BlockData.blocks[394]'(by decide +kernel)) = true := by decide +kernel
theorem block0395 : Tables.check (BlockData.blocks[395]'(by decide +kernel)) = true := by decide +kernel
theorem block0396 : Tables.check (BlockData.blocks[396]'(by decide +kernel)) = true := by decide +kernel
theorem block0397 : Tables.check (BlockData.blocks[397]'(by decide +kernel)) = true := by decide +kernel
theorem block0398 : Tables.check (BlockData.blocks[398]'(by decide +kernel)) = true := by decide +kernel
theorem block0399 : Tables.check (BlockData.blocks[399]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts24
