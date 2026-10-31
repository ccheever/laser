import SDscan.Split.Line.ContextChecks.G02

-- @ref LLP 0002.003#34-producers — certify semantic replay forms for bounded source regions.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem context_chunk_21 : contextChunk 21 = true := by decide +kernel
theorem context_chunk_22 : contextChunk 22 = true := by decide +kernel
theorem context_chunk_23 : contextChunk 23 = true := by decide +kernel
theorem context_chunk_24 : contextChunk 24 = true := by decide +kernel
theorem context_chunk_25 : contextChunk 25 = true := by decide +kernel
theorem context_chunk_26 : contextChunk 26 = true := by decide +kernel
theorem context_chunk_27 : contextChunk 27 = true := by decide +kernel

end SDscan.Split.Line
