import SClean.Tables

namespace SClean.BlockFacts50
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0800 : Tables.check (BlockData.blocks[800]'(by decide +kernel)) = true := by decide +kernel
theorem block0801 : Tables.check (BlockData.blocks[801]'(by decide +kernel)) = true := by decide +kernel
theorem block0802 : Tables.check (BlockData.blocks[802]'(by decide +kernel)) = true := by decide +kernel
theorem block0803 : Tables.check (BlockData.blocks[803]'(by decide +kernel)) = true := by decide +kernel
theorem block0804 : Tables.check (BlockData.blocks[804]'(by decide +kernel)) = true := by decide +kernel
theorem block0805 : Tables.check (BlockData.blocks[805]'(by decide +kernel)) = true := by decide +kernel
theorem block0806 : Tables.check (BlockData.blocks[806]'(by decide +kernel)) = true := by decide +kernel
theorem block0807 : Tables.check (BlockData.blocks[807]'(by decide +kernel)) = true := by decide +kernel
theorem block0808 : Tables.check (BlockData.blocks[808]'(by decide +kernel)) = true := by decide +kernel
theorem block0809 : Tables.check (BlockData.blocks[809]'(by decide +kernel)) = true := by decide +kernel
theorem block0810 : Tables.check (BlockData.blocks[810]'(by decide +kernel)) = true := by decide +kernel
theorem block0811 : Tables.check (BlockData.blocks[811]'(by decide +kernel)) = true := by decide +kernel
theorem block0812 : Tables.check (BlockData.blocks[812]'(by decide +kernel)) = true := by decide +kernel
theorem block0813 : Tables.check (BlockData.blocks[813]'(by decide +kernel)) = true := by decide +kernel
theorem block0814 : Tables.check (BlockData.blocks[814]'(by decide +kernel)) = true := by decide +kernel
theorem block0815 : Tables.check (BlockData.blocks[815]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts50
