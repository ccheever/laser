import SDscan.Split.Line.Prior.KeyChecks.G01

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_14 : keyChunk 14 = true := by decide +kernel
theorem key_chunk_15 : keyChunk 15 = true := by decide +kernel
theorem key_chunk_16 : keyChunk 16 = true := by decide +kernel
theorem key_chunk_17 : keyChunk 17 = true := by decide +kernel
theorem key_chunk_18 : keyChunk 18 = true := by decide +kernel
theorem key_chunk_19 : keyChunk 19 = true := by decide +kernel
theorem key_chunk_20 : keyChunk 20 = true := by decide +kernel
end SDscan.Split.Line.Prior
