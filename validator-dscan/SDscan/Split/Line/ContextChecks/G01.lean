import SDscan.Split.Line.ContextChecks.G00

-- @ref LLP 0002.003#34-producers — certify semantic replay forms for bounded source regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem context_chunk_7 : contextChunk 7 = true := by decide +kernel
theorem context_chunk_8 : contextChunk 8 = true := by decide +kernel
theorem context_chunk_9 : contextChunk 9 = true := by decide +kernel
theorem context_chunk_10 : contextChunk 10 = true := by decide +kernel
theorem context_chunk_11 : contextChunk 11 = true := by decide +kernel
theorem context_chunk_12 : contextChunk 12 = true := by decide +kernel
theorem context_chunk_13 : contextChunk 13 = true := by decide +kernel

end SDscan.Split.Line
