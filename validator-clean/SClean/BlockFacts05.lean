import SClean.Tables

namespace SClean.BlockFacts05
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0080 : Tables.check (BlockData.blocks[80]'(by decide +kernel)) = true := by decide +kernel
theorem block0081 : Tables.check (BlockData.blocks[81]'(by decide +kernel)) = true := by decide +kernel
theorem block0082 : Tables.check (BlockData.blocks[82]'(by decide +kernel)) = true := by decide +kernel
theorem block0083 : Tables.check (BlockData.blocks[83]'(by decide +kernel)) = true := by decide +kernel
theorem block0084 : Tables.check (BlockData.blocks[84]'(by decide +kernel)) = true := by decide +kernel
theorem block0085 : Tables.check (BlockData.blocks[85]'(by decide +kernel)) = true := by decide +kernel
theorem block0086 : Tables.check (BlockData.blocks[86]'(by decide +kernel)) = true := by decide +kernel
theorem block0087 : Tables.check (BlockData.blocks[87]'(by decide +kernel)) = true := by decide +kernel
theorem block0088 : Tables.check (BlockData.blocks[88]'(by decide +kernel)) = true := by decide +kernel
theorem block0089 : Tables.check (BlockData.blocks[89]'(by decide +kernel)) = true := by decide +kernel
theorem block0090 : Tables.check (BlockData.blocks[90]'(by decide +kernel)) = true := by decide +kernel
theorem block0091 : Tables.check (BlockData.blocks[91]'(by decide +kernel)) = true := by decide +kernel
theorem block0092 : Tables.check (BlockData.blocks[92]'(by decide +kernel)) = true := by decide +kernel
theorem block0093 : Tables.check (BlockData.blocks[93]'(by decide +kernel)) = true := by decide +kernel
theorem block0094 : Tables.check (BlockData.blocks[94]'(by decide +kernel)) = true := by decide +kernel
theorem block0095 : Tables.check (BlockData.blocks[95]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts05
