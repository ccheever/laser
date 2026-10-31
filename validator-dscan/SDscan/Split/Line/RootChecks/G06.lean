import SDscan.Split.Line.RootChecks.G05

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_42 : rootChunk 42 = true := by decide +kernel
theorem root_chunk_43 : rootChunk 43 = true := by decide +kernel
theorem root_chunk_44 : rootChunk 44 = true := by decide +kernel
theorem root_chunk_45 : rootChunk 45 = true := by decide +kernel
theorem root_chunk_46 : rootChunk 46 = true := by decide +kernel
theorem root_chunk_47 : rootChunk 47 = true := by decide +kernel
theorem root_chunk_48 : rootChunk 48 = true := by decide +kernel

end SDscan.Split.Line
