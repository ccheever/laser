import SDscan.Split.InlineIdent.Origins.Parity06

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_84 : frameParityChunk 84 = true := by decide +kernel
theorem frame_parity_85 : frameParityChunk 85 = true := by decide +kernel
theorem frame_parity_86 : frameParityChunk 86 = true := by decide +kernel
theorem frame_parity_87 : frameParityChunk 87 = true := by decide +kernel
theorem frame_parity_88 : frameParityChunk 88 = true := by decide +kernel
theorem frame_parity_89 : frameParityChunk 89 = true := by decide +kernel
theorem frame_parity_90 : frameParityChunk 90 = true := by decide +kernel
theorem frame_parity_91 : frameParityChunk 91 = true := by decide +kernel
theorem frame_parity_92 : frameParityChunk 92 = true := by decide +kernel
theorem frame_parity_93 : frameParityChunk 93 = true := by decide +kernel
theorem frame_parity_94 : frameParityChunk 94 = true := by decide +kernel

end SDscan.Split.InlineIdent
