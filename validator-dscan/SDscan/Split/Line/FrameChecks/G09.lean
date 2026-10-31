import SDscan.Split.Line.FrameChecks.G08

-- @ref LLP 0002.003#34-producers — check direct frame accesses and ordinary-store protected-slot exclusions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem frame_chunk_63 : frameChunk 63 = true := by decide +kernel
theorem frame_chunk_64 : frameChunk 64 = true := by decide +kernel
theorem frame_chunk_65 : frameChunk 65 = true := by decide +kernel
theorem frame_chunk_66 : frameChunk 66 = true := by decide +kernel
theorem frame_chunk_67 : frameChunk 67 = true := by decide +kernel
theorem frame_chunk_68 : frameChunk 68 = true := by decide +kernel
theorem frame_chunk_69 : frameChunk 69 = true := by decide +kernel

end SDscan.Split.Line
