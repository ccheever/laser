import SClean.Tables

namespace SClean.BlockFacts43
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0688 : Tables.check (BlockData.blocks[688]'(by decide +kernel)) = true := by decide +kernel
theorem block0689 : Tables.check (BlockData.blocks[689]'(by decide +kernel)) = true := by decide +kernel
theorem block0690 : Tables.check (BlockData.blocks[690]'(by decide +kernel)) = true := by decide +kernel
theorem block0691 : Tables.check (BlockData.blocks[691]'(by decide +kernel)) = true := by decide +kernel
theorem block0692 : Tables.check (BlockData.blocks[692]'(by decide +kernel)) = true := by decide +kernel
theorem block0693 : Tables.check (BlockData.blocks[693]'(by decide +kernel)) = true := by decide +kernel
theorem block0694 : Tables.check (BlockData.blocks[694]'(by decide +kernel)) = true := by decide +kernel
theorem block0695 : Tables.check (BlockData.blocks[695]'(by decide +kernel)) = true := by decide +kernel
theorem block0696 : Tables.check (BlockData.blocks[696]'(by decide +kernel)) = true := by decide +kernel
theorem block0697 : Tables.check (BlockData.blocks[697]'(by decide +kernel)) = true := by decide +kernel
theorem block0698 : Tables.check (BlockData.blocks[698]'(by decide +kernel)) = true := by decide +kernel
theorem block0699 : Tables.check (BlockData.blocks[699]'(by decide +kernel)) = true := by decide +kernel
theorem block0700 : Tables.check (BlockData.blocks[700]'(by decide +kernel)) = true := by decide +kernel
theorem block0701 : Tables.check (BlockData.blocks[701]'(by decide +kernel)) = true := by decide +kernel
theorem block0702 : Tables.check (BlockData.blocks[702]'(by decide +kernel)) = true := by decide +kernel
theorem block0703 : Tables.check (BlockData.blocks[703]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts43
