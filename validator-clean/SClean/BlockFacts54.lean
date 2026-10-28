import SClean.Tables

namespace SClean.BlockFacts54
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0864 : Tables.check (BlockData.blocks[864]'(by decide +kernel)) = true := by decide +kernel
theorem block0865 : Tables.check (BlockData.blocks[865]'(by decide +kernel)) = true := by decide +kernel
theorem block0866 : Tables.check (BlockData.blocks[866]'(by decide +kernel)) = true := by decide +kernel
theorem block0867 : Tables.check (BlockData.blocks[867]'(by decide +kernel)) = true := by decide +kernel
theorem block0868 : Tables.check (BlockData.blocks[868]'(by decide +kernel)) = true := by decide +kernel
theorem block0869 : Tables.check (BlockData.blocks[869]'(by decide +kernel)) = true := by decide +kernel
theorem block0870 : Tables.check (BlockData.blocks[870]'(by decide +kernel)) = true := by decide +kernel
theorem block0871 : Tables.check (BlockData.blocks[871]'(by decide +kernel)) = true := by decide +kernel
theorem block0872 : Tables.check (BlockData.blocks[872]'(by decide +kernel)) = true := by decide +kernel
theorem block0873 : Tables.check (BlockData.blocks[873]'(by decide +kernel)) = true := by decide +kernel
theorem block0874 : Tables.check (BlockData.blocks[874]'(by decide +kernel)) = true := by decide +kernel
theorem block0875 : Tables.check (BlockData.blocks[875]'(by decide +kernel)) = true := by decide +kernel
theorem block0876 : Tables.check (BlockData.blocks[876]'(by decide +kernel)) = true := by decide +kernel
theorem block0877 : Tables.check (BlockData.blocks[877]'(by decide +kernel)) = true := by decide +kernel
theorem block0878 : Tables.check (BlockData.blocks[878]'(by decide +kernel)) = true := by decide +kernel
theorem block0879 : Tables.check (BlockData.blocks[879]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts54
