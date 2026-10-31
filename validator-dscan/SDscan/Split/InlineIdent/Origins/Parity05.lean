import SDscan.Split.InlineIdent.Origins.Parity04

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_60 : frameParityChunk 60 = true := by decide +kernel
theorem frame_parity_61 : frameParityChunk 61 = true := by decide +kernel
theorem frame_parity_62 : frameParityChunk 62 = true := by decide +kernel
theorem frame_parity_63 : frameParityChunk 63 = true := by decide +kernel
theorem frame_parity_64 : frameParityChunk 64 = true := by decide +kernel
theorem frame_parity_65 : frameParityChunk 65 = true := by decide +kernel
theorem frame_parity_66 : frameParityChunk 66 = true := by decide +kernel
theorem frame_parity_67 : frameParityChunk 67 = true := by decide +kernel
theorem frame_parity_68 : frameParityChunk 68 = true := by decide +kernel
theorem frame_parity_69 : frameParityChunk 69 = true := by decide +kernel
theorem frame_parity_70 : frameParityChunk 70 = true := by decide +kernel
theorem frame_parity_71 : frameParityChunk 71 = true := by decide +kernel

end SDscan.Split.InlineIdent
