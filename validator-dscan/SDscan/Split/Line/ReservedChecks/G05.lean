import SDscan.Split.Line.ReservedChecks.G04

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_35 : reservedChunk 35 = true := by decide +kernel
theorem reserved_chunk_36 : reservedChunk 36 = true := by decide +kernel
theorem reserved_chunk_37 : reservedChunk 37 = true := by decide +kernel
theorem reserved_chunk_38 : reservedChunk 38 = true := by decide +kernel
theorem reserved_chunk_39 : reservedChunk 39 = true := by decide +kernel
theorem reserved_chunk_40 : reservedChunk 40 = true := by decide +kernel
theorem reserved_chunk_41 : reservedChunk 41 = true := by decide +kernel

end SDscan.Split.Line
