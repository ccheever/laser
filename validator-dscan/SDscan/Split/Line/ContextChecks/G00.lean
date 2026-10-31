import SDscan.Split.Line.ContextData

-- @ref LLP 0002.003#34-producers — certify semantic replay forms for bounded source regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem context_chunk_0 : contextChunk 0 = true := by decide +kernel
theorem context_chunk_1 : contextChunk 1 = true := by decide +kernel
theorem context_chunk_2 : contextChunk 2 = true := by decide +kernel
theorem context_chunk_3 : contextChunk 3 = true := by decide +kernel
theorem context_chunk_4 : contextChunk 4 = true := by decide +kernel
theorem context_chunk_5 : contextChunk 5 = true := by decide +kernel
theorem context_chunk_6 : contextChunk 6 = true := by decide +kernel

end SDscan.Split.Line
