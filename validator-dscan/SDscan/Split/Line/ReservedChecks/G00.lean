import SDscan.Split.Line.ReservedData

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_0 : reservedChunk 0 = true := by decide +kernel
theorem reserved_chunk_1 : reservedChunk 1 = true := by decide +kernel
theorem reserved_chunk_2 : reservedChunk 2 = true := by decide +kernel
theorem reserved_chunk_3 : reservedChunk 3 = true := by decide +kernel
theorem reserved_chunk_4 : reservedChunk 4 = true := by decide +kernel
theorem reserved_chunk_5 : reservedChunk 5 = true := by decide +kernel
theorem reserved_chunk_6 : reservedChunk 6 = true := by decide +kernel

end SDscan.Split.Line
