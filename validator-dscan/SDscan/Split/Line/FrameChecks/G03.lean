import SDscan.Split.Line.FrameChecks.G02

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_21 : frameChunk 21 = true := by decide +kernel
theorem frame_chunk_22 : frameChunk 22 = true := by decide +kernel
theorem frame_chunk_23 : frameChunk 23 = true := by decide +kernel
theorem frame_chunk_24 : frameChunk 24 = true := by decide +kernel
theorem frame_chunk_25 : frameChunk 25 = true := by decide +kernel
theorem frame_chunk_26 : frameChunk 26 = true := by decide +kernel
theorem frame_chunk_27 : frameChunk 27 = true := by decide +kernel

end SDscan.Split.Line
