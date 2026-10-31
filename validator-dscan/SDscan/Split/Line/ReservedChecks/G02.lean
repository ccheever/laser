import SDscan.Split.Line.ReservedChecks.G01

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_14 : reservedChunk 14 = true := by decide +kernel
theorem reserved_chunk_15 : reservedChunk 15 = true := by decide +kernel
theorem reserved_chunk_16 : reservedChunk 16 = true := by decide +kernel
theorem reserved_chunk_17 : reservedChunk 17 = true := by decide +kernel
theorem reserved_chunk_18 : reservedChunk 18 = true := by decide +kernel
theorem reserved_chunk_19 : reservedChunk 19 = true := by decide +kernel
theorem reserved_chunk_20 : reservedChunk 20 = true := by decide +kernel

end SDscan.Split.Line
