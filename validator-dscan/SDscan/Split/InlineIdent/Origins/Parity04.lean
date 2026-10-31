import SDscan.Split.InlineIdent.Origins.Parity03

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_48 : frameParityChunk 48 = true := by decide +kernel
theorem frame_parity_49 : frameParityChunk 49 = true := by decide +kernel
theorem frame_parity_50 : frameParityChunk 50 = true := by decide +kernel
theorem frame_parity_51 : frameParityChunk 51 = true := by decide +kernel
theorem frame_parity_52 : frameParityChunk 52 = true := by decide +kernel
theorem frame_parity_53 : frameParityChunk 53 = true := by decide +kernel
theorem frame_parity_54 : frameParityChunk 54 = true := by decide +kernel
theorem frame_parity_55 : frameParityChunk 55 = true := by decide +kernel
theorem frame_parity_56 : frameParityChunk 56 = true := by decide +kernel
theorem frame_parity_57 : frameParityChunk 57 = true := by decide +kernel
theorem frame_parity_58 : frameParityChunk 58 = true := by decide +kernel
theorem frame_parity_59 : frameParityChunk 59 = true := by decide +kernel

end SDscan.Split.InlineIdent
