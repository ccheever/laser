import SClean.Tables

namespace SClean.BlockFacts22
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0352 : Tables.check (BlockData.blocks[352]'(by decide +kernel)) = true := by decide +kernel
theorem block0353 : Tables.check (BlockData.blocks[353]'(by decide +kernel)) = true := by decide +kernel
theorem block0354 : Tables.check (BlockData.blocks[354]'(by decide +kernel)) = true := by decide +kernel
theorem block0355 : Tables.check (BlockData.blocks[355]'(by decide +kernel)) = true := by decide +kernel
theorem block0356 : Tables.check (BlockData.blocks[356]'(by decide +kernel)) = true := by decide +kernel
theorem block0357 : Tables.check (BlockData.blocks[357]'(by decide +kernel)) = true := by decide +kernel
theorem block0358 : Tables.check (BlockData.blocks[358]'(by decide +kernel)) = true := by decide +kernel
theorem block0359 : Tables.check (BlockData.blocks[359]'(by decide +kernel)) = true := by decide +kernel
theorem block0360 : Tables.check (BlockData.blocks[360]'(by decide +kernel)) = true := by decide +kernel
theorem block0361 : Tables.check (BlockData.blocks[361]'(by decide +kernel)) = true := by decide +kernel
theorem block0362 : Tables.check (BlockData.blocks[362]'(by decide +kernel)) = true := by decide +kernel
theorem block0363 : Tables.check (BlockData.blocks[363]'(by decide +kernel)) = true := by decide +kernel
theorem block0364 : Tables.check (BlockData.blocks[364]'(by decide +kernel)) = true := by decide +kernel
theorem block0365 : Tables.check (BlockData.blocks[365]'(by decide +kernel)) = true := by decide +kernel
theorem block0366 : Tables.check (BlockData.blocks[366]'(by decide +kernel)) = true := by decide +kernel
theorem block0367 : Tables.check (BlockData.blocks[367]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts22
