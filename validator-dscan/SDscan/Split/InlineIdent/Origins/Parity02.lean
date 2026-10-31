import SDscan.Split.InlineIdent.Origins.Parity01

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_24 : frameParityChunk 24 = true := by decide +kernel
theorem frame_parity_25 : frameParityChunk 25 = true := by decide +kernel
theorem frame_parity_26 : frameParityChunk 26 = true := by decide +kernel
theorem frame_parity_27 : frameParityChunk 27 = true := by decide +kernel
theorem frame_parity_28 : frameParityChunk 28 = true := by decide +kernel
theorem frame_parity_29 : frameParityChunk 29 = true := by decide +kernel
theorem frame_parity_30 : frameParityChunk 30 = true := by decide +kernel
theorem frame_parity_31 : frameParityChunk 31 = true := by decide +kernel
theorem frame_parity_32 : frameParityChunk 32 = true := by decide +kernel
theorem frame_parity_33 : frameParityChunk 33 = true := by decide +kernel
theorem frame_parity_34 : frameParityChunk 34 = true := by decide +kernel
theorem frame_parity_35 : frameParityChunk 35 = true := by decide +kernel

end SDscan.Split.InlineIdent
