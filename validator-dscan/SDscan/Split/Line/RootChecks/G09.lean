import SDscan.Split.Line.RootChecks.G08

-- @ref LLP 0002.003#34-producers — check the proposed root exact-value propagation per bounded region.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem root_chunk_63 : rootChunk 63 = true := by decide +kernel
theorem root_chunk_64 : rootChunk 64 = true := by decide +kernel
theorem root_chunk_65 : rootChunk 65 = true := by decide +kernel
theorem root_chunk_66 : rootChunk 66 = true := by decide +kernel
theorem root_chunk_67 : rootChunk 67 = true := by decide +kernel
theorem root_chunk_68 : rootChunk 68 = true := by decide +kernel
theorem root_chunk_69 : rootChunk 69 = true := by decide +kernel

end SDscan.Split.Line
