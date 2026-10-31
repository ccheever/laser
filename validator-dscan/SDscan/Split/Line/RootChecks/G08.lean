import SDscan.Split.Line.RootChecks.G07

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_56 : rootChunk 56 = true := by decide +kernel
theorem root_chunk_57 : rootChunk 57 = true := by decide +kernel
theorem root_chunk_58 : rootChunk 58 = true := by decide +kernel
theorem root_chunk_59 : rootChunk 59 = true := by decide +kernel
theorem root_chunk_60 : rootChunk 60 = true := by decide +kernel
theorem root_chunk_61 : rootChunk 61 = true := by decide +kernel
theorem root_chunk_62 : rootChunk 62 = true := by decide +kernel

end SDscan.Split.Line
