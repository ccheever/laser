import SDscan.Split.Line.RootData

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_0 : rootChunk 0 = true := by decide +kernel
theorem root_chunk_1 : rootChunk 1 = true := by decide +kernel
theorem root_chunk_2 : rootChunk 2 = true := by decide +kernel
theorem root_chunk_3 : rootChunk 3 = true := by decide +kernel
theorem root_chunk_4 : rootChunk 4 = true := by decide +kernel
theorem root_chunk_5 : rootChunk 5 = true := by decide +kernel
theorem root_chunk_6 : rootChunk 6 = true := by decide +kernel

end SDscan.Split.Line
