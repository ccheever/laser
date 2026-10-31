import SDscan.Split.Line.FrameData

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_0 : frameChunk 0 = true := by decide +kernel
theorem frame_chunk_1 : frameChunk 1 = true := by decide +kernel
theorem frame_chunk_2 : frameChunk 2 = true := by decide +kernel
theorem frame_chunk_3 : frameChunk 3 = true := by decide +kernel
theorem frame_chunk_4 : frameChunk 4 = true := by decide +kernel
theorem frame_chunk_5 : frameChunk 5 = true := by decide +kernel
theorem frame_chunk_6 : frameChunk 6 = true := by decide +kernel

end SDscan.Split.Line
