import SDscan.Split.Line.FrameChecks.G00

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_7 : frameChunk 7 = true := by decide +kernel
theorem frame_chunk_8 : frameChunk 8 = true := by decide +kernel
theorem frame_chunk_9 : frameChunk 9 = true := by decide +kernel
theorem frame_chunk_10 : frameChunk 10 = true := by decide +kernel
theorem frame_chunk_11 : frameChunk 11 = true := by decide +kernel
theorem frame_chunk_12 : frameChunk 12 = true := by decide +kernel
theorem frame_chunk_13 : frameChunk 13 = true := by decide +kernel

end SDscan.Split.Line
