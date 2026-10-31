import SDscan.Split.Line.RootChecks.G02

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_21 : rootChunk 21 = true := by decide +kernel
theorem root_chunk_22 : rootChunk 22 = true := by decide +kernel
theorem root_chunk_23 : rootChunk 23 = true := by decide +kernel
theorem root_chunk_24 : rootChunk 24 = true := by decide +kernel
theorem root_chunk_25 : rootChunk 25 = true := by decide +kernel
theorem root_chunk_26 : rootChunk 26 = true := by decide +kernel
theorem root_chunk_27 : rootChunk 27 = true := by decide +kernel

end SDscan.Split.Line
