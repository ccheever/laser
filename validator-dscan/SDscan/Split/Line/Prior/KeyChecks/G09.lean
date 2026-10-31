import SDscan.Split.Line.Prior.KeyChecks.G08

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_63 : keyChunk 63 = true := by decide +kernel
theorem key_chunk_64 : keyChunk 64 = true := by decide +kernel
theorem key_chunk_65 : keyChunk 65 = true := by decide +kernel
theorem key_chunk_66 : keyChunk 66 = true := by decide +kernel
theorem key_chunk_67 : keyChunk 67 = true := by decide +kernel
theorem key_chunk_68 : keyChunk 68 = true := by decide +kernel
theorem key_chunk_69 : keyChunk 69 = true := by decide +kernel
end SDscan.Split.Line.Prior
