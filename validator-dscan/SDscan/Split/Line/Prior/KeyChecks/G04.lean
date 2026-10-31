import SDscan.Split.Line.Prior.KeyChecks.G03

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_28 : keyChunk 28 = true := by decide +kernel
theorem key_chunk_29 : keyChunk 29 = true := by decide +kernel
theorem key_chunk_30 : keyChunk 30 = true := by decide +kernel
theorem key_chunk_31 : keyChunk 31 = true := by decide +kernel
theorem key_chunk_32 : keyChunk 32 = true := by decide +kernel
theorem key_chunk_33 : keyChunk 33 = true := by decide +kernel
theorem key_chunk_34 : keyChunk 34 = true := by decide +kernel
end SDscan.Split.Line.Prior
