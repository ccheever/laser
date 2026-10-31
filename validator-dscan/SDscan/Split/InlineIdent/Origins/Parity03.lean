import SDscan.Split.InlineIdent.Origins.Parity02

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_36 : frameParityChunk 36 = true := by decide +kernel
theorem frame_parity_37 : frameParityChunk 37 = true := by decide +kernel
theorem frame_parity_38 : frameParityChunk 38 = true := by decide +kernel
theorem frame_parity_39 : frameParityChunk 39 = true := by decide +kernel
theorem frame_parity_40 : frameParityChunk 40 = true := by decide +kernel
theorem frame_parity_41 : frameParityChunk 41 = true := by decide +kernel
theorem frame_parity_42 : frameParityChunk 42 = true := by decide +kernel
theorem frame_parity_43 : frameParityChunk 43 = true := by decide +kernel
theorem frame_parity_44 : frameParityChunk 44 = true := by decide +kernel
theorem frame_parity_45 : frameParityChunk 45 = true := by decide +kernel
theorem frame_parity_46 : frameParityChunk 46 = true := by decide +kernel
theorem frame_parity_47 : frameParityChunk 47 = true := by decide +kernel

end SDscan.Split.InlineIdent
