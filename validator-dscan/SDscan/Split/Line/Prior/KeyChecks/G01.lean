import SDscan.Split.Line.Prior.KeyChecks.G00

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_7 : keyChunk 7 = true := by decide +kernel
theorem key_chunk_8 : keyChunk 8 = true := by decide +kernel
theorem key_chunk_9 : keyChunk 9 = true := by decide +kernel
theorem key_chunk_10 : keyChunk 10 = true := by decide +kernel
theorem key_chunk_11 : keyChunk 11 = true := by decide +kernel
theorem key_chunk_12 : keyChunk 12 = true := by decide +kernel
theorem key_chunk_13 : keyChunk 13 = true := by decide +kernel
end SDscan.Split.Line.Prior
