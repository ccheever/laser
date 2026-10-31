import SDscan.Split.Line.FrameChecks.G04

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_35 : frameChunk 35 = true := by decide +kernel
theorem frame_chunk_36 : frameChunk 36 = true := by decide +kernel
theorem frame_chunk_37 : frameChunk 37 = true := by decide +kernel
theorem frame_chunk_38 : frameChunk 38 = true := by decide +kernel
theorem frame_chunk_39 : frameChunk 39 = true := by decide +kernel
theorem frame_chunk_40 : frameChunk 40 = true := by decide +kernel
theorem frame_chunk_41 : frameChunk 41 = true := by decide +kernel

end SDscan.Split.Line
