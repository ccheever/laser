import SClean.Tables

namespace SClean.BlockFacts23
-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0368 : Tables.check (BlockData.blocks[368]'(by decide +kernel)) = true := by decide +kernel
theorem block0369 : Tables.check (BlockData.blocks[369]'(by decide +kernel)) = true := by decide +kernel
theorem block0370 : Tables.check (BlockData.blocks[370]'(by decide +kernel)) = true := by decide +kernel
theorem block0371 : Tables.check (BlockData.blocks[371]'(by decide +kernel)) = true := by decide +kernel
theorem block0372 : Tables.check (BlockData.blocks[372]'(by decide +kernel)) = true := by decide +kernel
theorem block0373 : Tables.check (BlockData.blocks[373]'(by decide +kernel)) = true := by decide +kernel
theorem block0374 : Tables.check (BlockData.blocks[374]'(by decide +kernel)) = true := by decide +kernel
theorem block0375 : Tables.check (BlockData.blocks[375]'(by decide +kernel)) = true := by decide +kernel
theorem block0376 : Tables.check (BlockData.blocks[376]'(by decide +kernel)) = true := by decide +kernel
theorem block0377 : Tables.check (BlockData.blocks[377]'(by decide +kernel)) = true := by decide +kernel
theorem block0378 : Tables.check (BlockData.blocks[378]'(by decide +kernel)) = true := by decide +kernel
theorem block0379 : Tables.check (BlockData.blocks[379]'(by decide +kernel)) = true := by decide +kernel
theorem block0380 : Tables.check (BlockData.blocks[380]'(by decide +kernel)) = true := by decide +kernel
theorem block0381 : Tables.check (BlockData.blocks[381]'(by decide +kernel)) = true := by decide +kernel
theorem block0382 : Tables.check (BlockData.blocks[382]'(by decide +kernel)) = true := by decide +kernel
theorem block0383 : Tables.check (BlockData.blocks[383]'(by decide +kernel)) = true := by decide +kernel

end SClean.BlockFacts23
