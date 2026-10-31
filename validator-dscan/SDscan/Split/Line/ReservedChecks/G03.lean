import SDscan.Split.Line.ReservedChecks.G02

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_21 : reservedChunk 21 = true := by decide +kernel
theorem reserved_chunk_22 : reservedChunk 22 = true := by decide +kernel
theorem reserved_chunk_23 : reservedChunk 23 = true := by decide +kernel
theorem reserved_chunk_24 : reservedChunk 24 = true := by decide +kernel
theorem reserved_chunk_25 : reservedChunk 25 = true := by decide +kernel
theorem reserved_chunk_26 : reservedChunk 26 = true := by decide +kernel
theorem reserved_chunk_27 : reservedChunk 27 = true := by decide +kernel

end SDscan.Split.Line
