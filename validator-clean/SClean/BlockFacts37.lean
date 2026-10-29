import SClean.Tables

namespace SClean.BlockFacts37
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0592 : Tables.check (BlockData.blocks[592]'(by decide +kernel)) = true := by decide +kernel
theorem block0593 : Tables.check (BlockData.blocks[593]'(by decide +kernel)) = true := by decide +kernel
theorem block0594 : Tables.check (BlockData.blocks[594]'(by decide +kernel)) = true := by decide +kernel
theorem block0595 : Tables.check (BlockData.blocks[595]'(by decide +kernel)) = true := by decide +kernel
theorem block0596 : Tables.check (BlockData.blocks[596]'(by decide +kernel)) = true := by decide +kernel
theorem block0597 : Tables.check (BlockData.blocks[597]'(by decide +kernel)) = true := by decide +kernel
theorem block0598 : Tables.check (BlockData.blocks[598]'(by decide +kernel)) = true := by decide +kernel
theorem block0599 : Tables.check (BlockData.blocks[599]'(by decide +kernel)) = true := by decide +kernel
theorem block0600 : Tables.check (BlockData.blocks[600]'(by decide +kernel)) = true := by decide +kernel
theorem block0601 : Tables.check (BlockData.blocks[601]'(by decide +kernel)) = true := by decide +kernel
theorem block0602 : Tables.check (BlockData.blocks[602]'(by decide +kernel)) = true := by decide +kernel
theorem block0603 : Tables.check (BlockData.blocks[603]'(by decide +kernel)) = true := by decide +kernel
theorem block0604 : Tables.check (BlockData.blocks[604]'(by decide +kernel)) = true := by decide +kernel
theorem block0605 : Tables.check (BlockData.blocks[605]'(by decide +kernel)) = true := by decide +kernel
theorem block0606 : Tables.check (BlockData.blocks[606]'(by decide +kernel)) = true := by decide +kernel
theorem block0607 : Tables.check (BlockData.blocks[607]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts37
