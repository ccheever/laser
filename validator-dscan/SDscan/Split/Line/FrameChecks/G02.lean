import SDscan.Split.Line.FrameChecks.G01

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_14 : frameChunk 14 = true := by decide +kernel
theorem frame_chunk_15 : frameChunk 15 = true := by decide +kernel
theorem frame_chunk_16 : frameChunk 16 = true := by decide +kernel
theorem frame_chunk_17 : frameChunk 17 = true := by decide +kernel
theorem frame_chunk_18 : frameChunk 18 = true := by decide +kernel
theorem frame_chunk_19 : frameChunk 19 = true := by decide +kernel
theorem frame_chunk_20 : frameChunk 20 = true := by decide +kernel

end SDscan.Split.Line
