import SDscan.Split.Line.FrameChecks.G05

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_42 : frameChunk 42 = true := by decide +kernel
theorem frame_chunk_43 : frameChunk 43 = true := by decide +kernel
theorem frame_chunk_44 : frameChunk 44 = true := by decide +kernel
theorem frame_chunk_45 : frameChunk 45 = true := by decide +kernel
theorem frame_chunk_46 : frameChunk 46 = true := by decide +kernel
theorem frame_chunk_47 : frameChunk 47 = true := by decide +kernel
theorem frame_chunk_48 : frameChunk 48 = true := by decide +kernel

end SDscan.Split.Line
