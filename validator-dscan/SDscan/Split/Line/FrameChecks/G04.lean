import SDscan.Split.Line.FrameChecks.G03

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_28 : frameChunk 28 = true := by decide +kernel
theorem frame_chunk_29 : frameChunk 29 = true := by decide +kernel
theorem frame_chunk_30 : frameChunk 30 = true := by decide +kernel
theorem frame_chunk_31 : frameChunk 31 = true := by decide +kernel
theorem frame_chunk_32 : frameChunk 32 = true := by decide +kernel
theorem frame_chunk_33 : frameChunk 33 = true := by decide +kernel
theorem frame_chunk_34 : frameChunk 34 = true := by decide +kernel

end SDscan.Split.Line
