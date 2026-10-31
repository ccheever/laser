import SDscan.Split.Line.ReservedChecks.G03

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_28 : reservedChunk 28 = true := by decide +kernel
theorem reserved_chunk_29 : reservedChunk 29 = true := by decide +kernel
theorem reserved_chunk_30 : reservedChunk 30 = true := by decide +kernel
theorem reserved_chunk_31 : reservedChunk 31 = true := by decide +kernel
theorem reserved_chunk_32 : reservedChunk 32 = true := by decide +kernel
theorem reserved_chunk_33 : reservedChunk 33 = true := by decide +kernel
theorem reserved_chunk_34 : reservedChunk 34 = true := by decide +kernel

end SDscan.Split.Line
