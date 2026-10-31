import SDscan.Split.InlineIdent.Origins.Parity05

-- [observed] Bounded kernel checks of frame-base parity.
-- @ref LLP 0002.003#34-producers — verify small literal regions separately.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_parity_72 : frameParityChunk 72 = true := by decide +kernel
theorem frame_parity_73 : frameParityChunk 73 = true := by decide +kernel
theorem frame_parity_74 : frameParityChunk 74 = true := by decide +kernel
theorem frame_parity_75 : frameParityChunk 75 = true := by decide +kernel
theorem frame_parity_76 : frameParityChunk 76 = true := by decide +kernel
theorem frame_parity_77 : frameParityChunk 77 = true := by decide +kernel
theorem frame_parity_78 : frameParityChunk 78 = true := by decide +kernel
theorem frame_parity_79 : frameParityChunk 79 = true := by decide +kernel
theorem frame_parity_80 : frameParityChunk 80 = true := by decide +kernel
theorem frame_parity_81 : frameParityChunk 81 = true := by decide +kernel
theorem frame_parity_82 : frameParityChunk 82 = true := by decide +kernel
theorem frame_parity_83 : frameParityChunk 83 = true := by decide +kernel

end SDscan.Split.InlineIdent
