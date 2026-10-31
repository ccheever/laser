import SDscan.Split.Line.RootChecks.G00

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_7 : rootChunk 7 = true := by decide +kernel
theorem root_chunk_8 : rootChunk 8 = true := by decide +kernel
theorem root_chunk_9 : rootChunk 9 = true := by decide +kernel
theorem root_chunk_10 : rootChunk 10 = true := by decide +kernel
theorem root_chunk_11 : rootChunk 11 = true := by decide +kernel
theorem root_chunk_12 : rootChunk 12 = true := by decide +kernel
theorem root_chunk_13 : rootChunk 13 = true := by decide +kernel

end SDscan.Split.Line
