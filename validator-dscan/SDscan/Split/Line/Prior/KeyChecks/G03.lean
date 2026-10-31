import SDscan.Split.Line.Prior.KeyChecks.G02

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_21 : keyChunk 21 = true := by decide +kernel
theorem key_chunk_22 : keyChunk 22 = true := by decide +kernel
theorem key_chunk_23 : keyChunk 23 = true := by decide +kernel
theorem key_chunk_24 : keyChunk 24 = true := by decide +kernel
theorem key_chunk_25 : keyChunk 25 = true := by decide +kernel
theorem key_chunk_26 : keyChunk 26 = true := by decide +kernel
theorem key_chunk_27 : keyChunk 27 = true := by decide +kernel
end SDscan.Split.Line.Prior
