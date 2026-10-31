import SDscan.Split.Line.FrameChecks.G07

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_56 : frameChunk 56 = true := by decide +kernel
theorem frame_chunk_57 : frameChunk 57 = true := by decide +kernel
theorem frame_chunk_58 : frameChunk 58 = true := by decide +kernel
theorem frame_chunk_59 : frameChunk 59 = true := by decide +kernel
theorem frame_chunk_60 : frameChunk 60 = true := by decide +kernel
theorem frame_chunk_61 : frameChunk 61 = true := by decide +kernel
theorem frame_chunk_62 : frameChunk 62 = true := by decide +kernel

end SDscan.Split.Line
