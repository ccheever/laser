import SDscan.Split.Line.ReservedChecks.G08

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_63 : reservedChunk 63 = true := by decide +kernel
theorem reserved_chunk_64 : reservedChunk 64 = true := by decide +kernel
theorem reserved_chunk_65 : reservedChunk 65 = true := by decide +kernel
theorem reserved_chunk_66 : reservedChunk 66 = true := by decide +kernel
theorem reserved_chunk_67 : reservedChunk 67 = true := by decide +kernel
theorem reserved_chunk_68 : reservedChunk 68 = true := by decide +kernel
theorem reserved_chunk_69 : reservedChunk 69 = true := by decide +kernel

end SDscan.Split.Line
