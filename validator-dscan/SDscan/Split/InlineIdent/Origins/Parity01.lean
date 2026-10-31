import SDscan.Split.InlineIdent.Origins.Parity00

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_12 : frameParityChunk 12 = true := by decide +kernel
theorem frame_parity_13 : frameParityChunk 13 = true := by decide +kernel
theorem frame_parity_14 : frameParityChunk 14 = true := by decide +kernel
theorem frame_parity_15 : frameParityChunk 15 = true := by decide +kernel
theorem frame_parity_16 : frameParityChunk 16 = true := by decide +kernel
theorem frame_parity_17 : frameParityChunk 17 = true := by decide +kernel
theorem frame_parity_18 : frameParityChunk 18 = true := by decide +kernel
theorem frame_parity_19 : frameParityChunk 19 = true := by decide +kernel
theorem frame_parity_20 : frameParityChunk 20 = true := by decide +kernel
theorem frame_parity_21 : frameParityChunk 21 = true := by decide +kernel
theorem frame_parity_22 : frameParityChunk 22 = true := by decide +kernel
theorem frame_parity_23 : frameParityChunk 23 = true := by decide +kernel

end SDscan.Split.InlineIdent
