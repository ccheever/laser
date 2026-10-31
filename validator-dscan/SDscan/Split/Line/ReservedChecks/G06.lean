import SDscan.Split.Line.ReservedChecks.G05

-- @ref LLP 0002.003#34-producers — bounded source reserved-state certificates.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem reserved_chunk_42 : reservedChunk 42 = true := by decide +kernel
theorem reserved_chunk_43 : reservedChunk 43 = true := by decide +kernel
theorem reserved_chunk_44 : reservedChunk 44 = true := by decide +kernel
theorem reserved_chunk_45 : reservedChunk 45 = true := by decide +kernel
theorem reserved_chunk_46 : reservedChunk 46 = true := by decide +kernel
theorem reserved_chunk_47 : reservedChunk 47 = true := by decide +kernel
theorem reserved_chunk_48 : reservedChunk 48 = true := by decide +kernel

end SDscan.Split.Line
