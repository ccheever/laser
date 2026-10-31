import SDscan.Split.Line.Prior.KeyData

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_0 : keyChunk 0 = true := by decide +kernel
theorem key_chunk_1 : keyChunk 1 = true := by decide +kernel
theorem key_chunk_2 : keyChunk 2 = true := by decide +kernel
theorem key_chunk_3 : keyChunk 3 = true := by decide +kernel
theorem key_chunk_4 : keyChunk 4 = true := by decide +kernel
theorem key_chunk_5 : keyChunk 5 = true := by decide +kernel
theorem key_chunk_6 : keyChunk 6 = true := by decide +kernel
end SDscan.Split.Line.Prior
