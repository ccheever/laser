import SDscan.Split.Line.RootChecks.G01

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_14 : rootChunk 14 = true := by decide +kernel
theorem root_chunk_15 : rootChunk 15 = true := by decide +kernel
theorem root_chunk_16 : rootChunk 16 = true := by decide +kernel
theorem root_chunk_17 : rootChunk 17 = true := by decide +kernel
theorem root_chunk_18 : rootChunk 18 = true := by decide +kernel
theorem root_chunk_19 : rootChunk 19 = true := by decide +kernel
theorem root_chunk_20 : rootChunk 20 = true := by decide +kernel

end SDscan.Split.Line
