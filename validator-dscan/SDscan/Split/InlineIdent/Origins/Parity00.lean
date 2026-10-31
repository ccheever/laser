import SDscan.Split.InlineIdent.Origins.ParityDefs

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_00 : frameParityChunk 0 = true := by decide +kernel
theorem frame_parity_01 : frameParityChunk 1 = true := by decide +kernel
theorem frame_parity_02 : frameParityChunk 2 = true := by decide +kernel
theorem frame_parity_03 : frameParityChunk 3 = true := by decide +kernel
theorem frame_parity_04 : frameParityChunk 4 = true := by decide +kernel
theorem frame_parity_05 : frameParityChunk 5 = true := by decide +kernel
theorem frame_parity_06 : frameParityChunk 6 = true := by decide +kernel
theorem frame_parity_07 : frameParityChunk 7 = true := by decide +kernel
theorem frame_parity_08 : frameParityChunk 8 = true := by decide +kernel
theorem frame_parity_09 : frameParityChunk 9 = true := by decide +kernel
theorem frame_parity_10 : frameParityChunk 10 = true := by decide +kernel
theorem frame_parity_11 : frameParityChunk 11 = true := by decide +kernel

end SDscan.Split.InlineIdent
