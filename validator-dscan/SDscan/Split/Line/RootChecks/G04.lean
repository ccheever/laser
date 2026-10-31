import SDscan.Split.Line.RootChecks.G03

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_28 : rootChunk 28 = true := by decide +kernel
theorem root_chunk_29 : rootChunk 29 = true := by decide +kernel
theorem root_chunk_30 : rootChunk 30 = true := by decide +kernel
theorem root_chunk_31 : rootChunk 31 = true := by decide +kernel
theorem root_chunk_32 : rootChunk 32 = true := by decide +kernel
theorem root_chunk_33 : rootChunk 33 = true := by decide +kernel
theorem root_chunk_34 : rootChunk 34 = true := by decide +kernel

end SDscan.Split.Line
