import SDscan.Split.Line.RootChecks.G06

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_49 : rootChunk 49 = true := by decide +kernel
theorem root_chunk_50 : rootChunk 50 = true := by decide +kernel
theorem root_chunk_51 : rootChunk 51 = true := by decide +kernel
theorem root_chunk_52 : rootChunk 52 = true := by decide +kernel
theorem root_chunk_53 : rootChunk 53 = true := by decide +kernel
theorem root_chunk_54 : rootChunk 54 = true := by decide +kernel
theorem root_chunk_55 : rootChunk 55 = true := by decide +kernel

end SDscan.Split.Line
