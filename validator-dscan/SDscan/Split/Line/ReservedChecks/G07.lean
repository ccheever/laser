import SDscan.Split.Line.ReservedChecks.G06

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_49 : reservedChunk 49 = true := by decide +kernel
theorem reserved_chunk_50 : reservedChunk 50 = true := by decide +kernel
theorem reserved_chunk_51 : reservedChunk 51 = true := by decide +kernel
theorem reserved_chunk_52 : reservedChunk 52 = true := by decide +kernel
theorem reserved_chunk_53 : reservedChunk 53 = true := by decide +kernel
theorem reserved_chunk_54 : reservedChunk 54 = true := by decide +kernel
theorem reserved_chunk_55 : reservedChunk 55 = true := by decide +kernel

end SDscan.Split.Line
