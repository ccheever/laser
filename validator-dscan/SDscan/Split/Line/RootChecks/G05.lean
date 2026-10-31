import SDscan.Split.Line.RootChecks.G04

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_35 : rootChunk 35 = true := by decide +kernel
theorem root_chunk_36 : rootChunk 36 = true := by decide +kernel
theorem root_chunk_37 : rootChunk 37 = true := by decide +kernel
theorem root_chunk_38 : rootChunk 38 = true := by decide +kernel
theorem root_chunk_39 : rootChunk 39 = true := by decide +kernel
theorem root_chunk_40 : rootChunk 40 = true := by decide +kernel
theorem root_chunk_41 : rootChunk 41 = true := by decide +kernel

end SDscan.Split.Line
