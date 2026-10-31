import SDscan.Split.Line.ReservedChecks.G07

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_56 : reservedChunk 56 = true := by decide +kernel
theorem reserved_chunk_57 : reservedChunk 57 = true := by decide +kernel
theorem reserved_chunk_58 : reservedChunk 58 = true := by decide +kernel
theorem reserved_chunk_59 : reservedChunk 59 = true := by decide +kernel
theorem reserved_chunk_60 : reservedChunk 60 = true := by decide +kernel
theorem reserved_chunk_61 : reservedChunk 61 = true := by decide +kernel
theorem reserved_chunk_62 : reservedChunk 62 = true := by decide +kernel

end SDscan.Split.Line
