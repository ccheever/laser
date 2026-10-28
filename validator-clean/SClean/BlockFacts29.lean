import SClean.Tables

namespace SClean.BlockFacts29
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0464 : Tables.check (BlockData.blocks[464]'(by decide +kernel)) = true := by decide +kernel
theorem block0465 : Tables.check (BlockData.blocks[465]'(by decide +kernel)) = true := by decide +kernel
theorem block0466 : Tables.check (BlockData.blocks[466]'(by decide +kernel)) = true := by decide +kernel
theorem block0467 : Tables.check (BlockData.blocks[467]'(by decide +kernel)) = true := by decide +kernel
theorem block0468 : Tables.check (BlockData.blocks[468]'(by decide +kernel)) = true := by decide +kernel
theorem block0469 : Tables.check (BlockData.blocks[469]'(by decide +kernel)) = true := by decide +kernel
theorem block0470 : Tables.check (BlockData.blocks[470]'(by decide +kernel)) = true := by decide +kernel
theorem block0471 : Tables.check (BlockData.blocks[471]'(by decide +kernel)) = true := by decide +kernel
theorem block0472 : Tables.check (BlockData.blocks[472]'(by decide +kernel)) = true := by decide +kernel
theorem block0473 : Tables.check (BlockData.blocks[473]'(by decide +kernel)) = true := by decide +kernel
theorem block0474 : Tables.check (BlockData.blocks[474]'(by decide +kernel)) = true := by decide +kernel
theorem block0475 : Tables.check (BlockData.blocks[475]'(by decide +kernel)) = true := by decide +kernel
theorem block0476 : Tables.check (BlockData.blocks[476]'(by decide +kernel)) = true := by decide +kernel
theorem block0477 : Tables.check (BlockData.blocks[477]'(by decide +kernel)) = true := by decide +kernel
theorem block0478 : Tables.check (BlockData.blocks[478]'(by decide +kernel)) = true := by decide +kernel
theorem block0479 : Tables.check (BlockData.blocks[479]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts29
