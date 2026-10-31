import SDscan.Split.Line.ContextChecks.G01

-- @ref LLP 0002.003#34-producers — certify semantic replay forms for bounded source regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem context_chunk_14 : contextChunk 14 = true := by decide +kernel
theorem context_chunk_15 : contextChunk 15 = true := by decide +kernel
theorem context_chunk_16 : contextChunk 16 = true := by decide +kernel
theorem context_chunk_17 : contextChunk 17 = true := by decide +kernel
theorem context_chunk_18 : contextChunk 18 = true := by decide +kernel
theorem context_chunk_19 : contextChunk 19 = true := by decide +kernel
theorem context_chunk_20 : contextChunk 20 = true := by decide +kernel

end SDscan.Split.Line
