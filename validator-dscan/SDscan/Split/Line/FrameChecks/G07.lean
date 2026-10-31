import SDscan.Split.Line.FrameChecks.G06

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_49 : frameChunk 49 = true := by decide +kernel
theorem frame_chunk_50 : frameChunk 50 = true := by decide +kernel
theorem frame_chunk_51 : frameChunk 51 = true := by decide +kernel
theorem frame_chunk_52 : frameChunk 52 = true := by decide +kernel
theorem frame_chunk_53 : frameChunk 53 = true := by decide +kernel
theorem frame_chunk_54 : frameChunk 54 = true := by decide +kernel
theorem frame_chunk_55 : frameChunk 55 = true := by decide +kernel

end SDscan.Split.Line
