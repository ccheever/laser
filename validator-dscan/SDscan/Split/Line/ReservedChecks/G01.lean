import SDscan.Split.Line.ReservedChecks.G00

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_7 : reservedChunk 7 = true := by decide +kernel
theorem reserved_chunk_8 : reservedChunk 8 = true := by decide +kernel
theorem reserved_chunk_9 : reservedChunk 9 = true := by decide +kernel
theorem reserved_chunk_10 : reservedChunk 10 = true := by decide +kernel
theorem reserved_chunk_11 : reservedChunk 11 = true := by decide +kernel
theorem reserved_chunk_12 : reservedChunk 12 = true := by decide +kernel
theorem reserved_chunk_13 : reservedChunk 13 = true := by decide +kernel

end SDscan.Split.Line
