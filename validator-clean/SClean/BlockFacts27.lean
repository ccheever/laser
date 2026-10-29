import SClean.Tables

namespace SClean.BlockFacts27
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0432 : Tables.check (BlockData.blocks[432]'(by decide +kernel)) = true := by decide +kernel
theorem block0433 : Tables.check (BlockData.blocks[433]'(by decide +kernel)) = true := by decide +kernel
theorem block0434 : Tables.check (BlockData.blocks[434]'(by decide +kernel)) = true := by decide +kernel
theorem block0435 : Tables.check (BlockData.blocks[435]'(by decide +kernel)) = true := by decide +kernel
theorem block0436 : Tables.check (BlockData.blocks[436]'(by decide +kernel)) = true := by decide +kernel
theorem block0437 : Tables.check (BlockData.blocks[437]'(by decide +kernel)) = true := by decide +kernel
theorem block0438 : Tables.check (BlockData.blocks[438]'(by decide +kernel)) = true := by decide +kernel
theorem block0439 : Tables.check (BlockData.blocks[439]'(by decide +kernel)) = true := by decide +kernel
theorem block0440 : Tables.check (BlockData.blocks[440]'(by decide +kernel)) = true := by decide +kernel
theorem block0441 : Tables.check (BlockData.blocks[441]'(by decide +kernel)) = true := by decide +kernel
theorem block0442 : Tables.check (BlockData.blocks[442]'(by decide +kernel)) = true := by decide +kernel
theorem block0443 : Tables.check (BlockData.blocks[443]'(by decide +kernel)) = true := by decide +kernel
theorem block0444 : Tables.check (BlockData.blocks[444]'(by decide +kernel)) = true := by decide +kernel
theorem block0445 : Tables.check (BlockData.blocks[445]'(by decide +kernel)) = true := by decide +kernel
theorem block0446 : Tables.check (BlockData.blocks[446]'(by decide +kernel)) = true := by decide +kernel
theorem block0447 : Tables.check (BlockData.blocks[447]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts27
